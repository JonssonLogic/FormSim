//! A forming run from start to end: the solver, the output schedule, the progress callback
//! and the summary.

use std::fmt;

use formsim_core::id::ElemId;
use formsim_results::ResultsWriter;

use crate::output::{self, HistoryRows};
use crate::{Energies, ExplicitError, FormingSetup, Solver};

/// Besides the rows at the states, the histories get a row at the first step at or after
/// each of `HISTORY_ROWS` equal parts of the end time.
const HISTORY_ROWS: u32 = 1000;

/// The progress callback runs every max(1, `PROGRESS_WORK` / elements) steps: about once
/// per 10⁵ element steps, so that its rate does not depend on the mesh.
const PROGRESS_WORK: usize = 100_000;

/// What the progress callback tells the run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    /// Go on.
    Continue,
    /// End the run after the current step, with the outcome [`Outcome::Cancelled`].
    Cancel,
}

/// What the progress callback receives: where the run is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Progress {
    /// The steps taken.
    pub step: u64,
    /// The time, in s.
    pub time: f64,
    /// The end time, in s.
    pub end_time: f64,
    /// The step that ended at `time`, in s; at t = 0 the first step.
    pub time_step: f64,
    /// The energies at `time`.
    pub energies: Energies,
    /// The balance error at `time`.
    pub balance_error: f64,
}

/// How a run ended without an error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// It reached the end time. That does not certify the result: a run that diverges can
    /// reach a modest end time before a failure check fires, because its Δt grows with its
    /// elements. [`RunSummary::largest_balance_error`] tells.
    Completed,
    /// The progress callback cancelled it.
    Cancelled,
}

/// A warning of a run: something the user should know that did not stop it.
///
/// Not `#[non_exhaustive]`, for the same reason as [`ExplicitError`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Warning {
    /// An integration point's ε̄p lay past the last point of a hardening table, where M1
    /// continues the table's last segment (material.md, "Hardening"). One per run, at the
    /// first step where it happened, however many points and steps follow.
    BeyondTable {
        /// The first such step, counted from 1.
        step: u64,
        /// Its time, in s.
        time: f64,
        /// The lowest such element in that step.
        element: ElemId,
    },
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BeyondTable {
                step,
                time,
                element,
            } => write!(
                f,
                "from step {step} (t = {time:e} s) on, the equivalent plastic strain at an \
                 integration point of element {} lies past the last point of the hardening \
                 table, where FormSim continues the table's last segment (this warning is \
                 given once per run): extend the table to larger strains",
                element.0
            ),
        }
    }
}

/// The summary of a run that ended without an error.
#[derive(Clone, Debug, PartialEq)]
pub struct RunSummary {
    /// Whether it reached the end time or was cancelled.
    pub outcome: Outcome,
    /// The steps taken.
    pub steps: u64,
    /// The time at the last step, in s.
    pub time: f64,
    /// The first step Δt1/2, in s.
    pub first_time_step: f64,
    /// The states handed to the writer.
    pub states: u64,
    /// The energies at the last step.
    pub energies: Energies,
    /// The balance error at the last step.
    pub balance_error: f64,
    /// The largest balance error of all steps.
    pub largest_balance_error: f64,
    /// The warnings: at most one beyond-table warning.
    pub warnings: Vec<Warning>,
}

/// Runs `setup` to its end time, or until `progress` cancels it, and writes the results
/// through `writer` (explicit.md, "Output"; docs/formats/results.md):
///
/// - first, after [`Solver::new`] has checked the setup and made the start, the forming
///   OPERATION with the tools' meshes and the MESH at t = 0;
/// - the states at t = 0, at the first step at or after each output time (one state per
///   step), and at the end: at the first step whose time reaches the end time;
/// - history rows at t = 0, at each state, and at the first step at or after each
///   thousandth of the end time, written as HISTORY records before each state and at the
///   end.
///
/// `progress` runs on the calling thread at t = 0, every max(1, 10⁵/elements) steps and at
/// the last step. Returning [`Control::Cancel`] ends the run after the current step, with
/// the state of that step written and the outcome [`Outcome::Cancelled`]; at the last step
/// its answer does not matter.
///
/// The writer is borrowed: the caller finishes it after `run` returns, whatever the outcome,
/// and every state handed to it stays readable once it is finished (R-EXP-03).
///
/// # Errors
///
/// - [`ExplicitError::Setup`] or [`ExplicitError::InitialPenetration`] before anything is
///   written ([`Solver::new`]);
/// - a failed step ([`Solver::step`]): the run hands the writer the history rows of the
///   steps before it, but no state of the failed step;
/// - [`ExplicitError::Results`] if the writer refuses a record or has failed.
pub fn run(
    setup: &FormingSetup,
    writer: &mut ResultsWriter,
    progress: impl FnMut(&Progress) -> Control,
) -> Result<RunSummary, ExplicitError> {
    let solver = Solver::new(setup)?;
    drive(solver, setup, writer, progress)
}

/// The run after the start: `solver` is at t = 0 and was made from `setup`.
pub(crate) fn drive(
    mut solver: Solver,
    setup: &FormingSetup,
    writer: &mut ResultsWriter,
    mut progress: impl FnMut(&Progress) -> Control,
) -> Result<RunSummary, ExplicitError> {
    let end_time = setup.end_time;
    let mut schedule = Schedule::new(&setup.output_times, end_time);
    let mut rows = HistoryRows::default();
    let mut states = 0;
    let interval = (PROGRESS_WORK / setup.mesh.elements.len()).max(1) as u64;

    writer
        .write_operation(output::operation(setup))
        .map_err(ExplicitError::Results)?;
    writer
        .write_mesh(output::mesh(setup))
        .map_err(ExplicitError::Results)?;
    schedule.state_due(0.0);
    schedule.row_due(0.0);
    rows.push(&solver);
    write_state(&solver, &mut rows, writer, &mut states)?;
    if progress(&report(&solver, end_time)) == Control::Cancel {
        rows.flush(writer).map_err(ExplicitError::Results)?;
        return Ok(summary(&solver, Outcome::Cancelled, states));
    }

    loop {
        if let Err(error) = solver.step() {
            // Keep the rows of the steps before; the run's error is the step's.
            let _ = rows.flush(writer);
            return Err(error);
        }
        let time = solver.time();
        let end = time >= end_time;
        let state_due = schedule.state_due(time) || end;
        let row_due = schedule.row_due(time) || state_due;
        if row_due {
            rows.push(&solver);
        }
        if state_due {
            write_state(&solver, &mut rows, writer, &mut states)?;
        }
        if end {
            progress(&report(&solver, end_time));
            break;
        }
        if solver.steps().is_multiple_of(interval)
            && progress(&report(&solver, end_time)) == Control::Cancel
        {
            if !state_due {
                if !row_due {
                    rows.push(&solver);
                }
                write_state(&solver, &mut rows, writer, &mut states)?;
            }
            rows.flush(writer).map_err(ExplicitError::Results)?;
            return Ok(summary(&solver, Outcome::Cancelled, states));
        }
    }
    rows.flush(writer).map_err(ExplicitError::Results)?;
    Ok(summary(&solver, Outcome::Completed, states))
}

/// Writes the pending history rows and the solver's current state.
fn write_state(
    solver: &Solver,
    rows: &mut HistoryRows,
    writer: &mut ResultsWriter,
    states: &mut u64,
) -> Result<(), ExplicitError> {
    rows.flush(writer).map_err(ExplicitError::Results)?;
    writer
        .write_state(output::state(solver))
        .map_err(ExplicitError::Results)?;
    *states += 1;
    Ok(())
}

/// The progress report at the solver's current time.
fn report(solver: &Solver, end_time: f64) -> Progress {
    Progress {
        step: solver.steps(),
        time: solver.time(),
        end_time,
        time_step: solver.time_step(),
        energies: *solver.energies(),
        balance_error: solver.balance_error(),
    }
}

/// The summary at the solver's current time.
fn summary(solver: &Solver, outcome: Outcome, states: u64) -> RunSummary {
    RunSummary {
        outcome,
        steps: solver.steps(),
        time: solver.time(),
        first_time_step: solver.first_time_step(),
        states,
        energies: *solver.energies(),
        balance_error: solver.balance_error(),
        largest_balance_error: solver.largest_balance_error(),
        warnings: solver.warnings().to_vec(),
    }
}

/// When states and history rows are due.
struct Schedule {
    /// The output times, ascending, each once.
    output_times: Vec<f64>,
    /// The first output time not yet passed.
    next_output: usize,
    end_time: f64,
    /// The first history time end_time·k/HISTORY_ROWS not yet passed.
    next_row: u32,
}

impl Schedule {
    fn new(output_times: &[f64], end_time: f64) -> Self {
        let mut sorted = output_times.to_vec();
        sorted.sort_by(f64::total_cmp);
        sorted.dedup();
        Self {
            output_times: sorted,
            next_output: 0,
            end_time,
            next_row: 0,
        }
    }

    /// Whether a state is due at `time`: an output time not yet passed is at or before it.
    /// Passes every output time at or before `time`.
    fn state_due(&mut self, time: f64) -> bool {
        let start = self.next_output;
        while self
            .output_times
            .get(self.next_output)
            .is_some_and(|&t| t <= time)
        {
            self.next_output += 1;
        }
        self.next_output > start
    }

    /// Whether a history row is due at `time`, and passes every history time at or before it.
    fn row_due(&mut self, time: f64) -> bool {
        let start = self.next_row;
        while self.next_row <= HISTORY_ROWS && self.row_time(self.next_row) <= time {
            self.next_row += 1;
        }
        self.next_row > start
    }

    fn row_time(&self, k: u32) -> f64 {
        self.end_time * (f64::from(k) / f64::from(HISTORY_ROWS))
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use formsim_core::id::NodeId;
    use formsim_core::math::{Vec2, Vec3};
    use formsim_element::ShellParams;
    use formsim_material::{Elastic, Hardening, HardeningTable, VonMises};
    use formsim_mesh::Rectangle;
    use formsim_results::{FileEnd, Header, Results};

    use super::*;
    use crate::NodeVelocity;
    use crate::solver::{Fault, FaultInto};

    /// A new path in the system's temporary folder (unit tests have no Cargo temporary
    /// folder); the test removes the file.
    fn temp_path(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "formsim-explicit-unit-{}-{name}.fsres",
            std::process::id()
        ))
    }

    /// A free elastic 10 × 10 mm plate of 4 × 4 elements, started with a transverse velocity,
    /// with a state due every 2·10⁻⁶ s.
    fn moving_plate() -> FormingSetup {
        let mesh = Rectangle {
            corner: Vec2::zeros(),
            width: 10.0,
            height: 10.0,
        }
        .mesh(0.0, 2.5)
        .expect("a valid rectangle");
        let start = mesh
            .nodes
            .iter()
            .map(|x| NodeVelocity::translation(Vec3::new(0.0, 0.0, 100.0 * (x.x / 10.0))))
            .collect();
        FormingSetup {
            mesh,
            thickness: 1.0,
            density: 7.85e-9,
            material: VonMises {
                elastic: Elastic::new(207_000.0, 0.28).expect("valid constants"),
                hardening: Hardening::Table(
                    HardeningTable::new(vec![(0.0, 1e6), (1.0, 1e6)]).expect("a valid table"),
                ),
            },
            shell: ShellParams::new(3, 0.05, 0.05, 0.05).expect("valid parameters"),
            clamps: Vec::new(),
            tools: Vec::new(),
            end_time: 1e-4,
            time_step_factor: 0.9,
            output_times: (1..=50).map(|k| 2e-6 * f64::from(k)).collect(),
            initial_velocities: Some(start),
        }
    }

    /// A NaN in step 30, into node `node`'s acceleration or angular acceleration.
    fn nan_at(node: usize, into: FaultInto) -> Fault {
        Fault {
            step: 30,
            node,
            into,
        }
    }

    /// Runs the moving plate with `faults` injected, finishes the writer, checks that the
    /// results file holds the states before the failed step and none of it, and returns the
    /// run's error, which must be a non-finite acceleration in step 30.
    ///
    /// The check of step 8 is the backstop for the forces and moments, which the element pass
    /// does not check for finite values (FS-262). No test input is known that reaches it
    /// before an earlier check fails, so the faults put the NaN in just before the check.
    fn fail_with(name: &str, faults: &[Fault]) -> ExplicitError {
        let setup = moving_plate();
        let mut solver = Solver::new(&setup).expect("a valid setup");
        for &fault in faults {
            solver.inject(fault);
        }
        let path = temp_path(name);
        let _ = std::fs::remove_file(&path);
        let mut writer = ResultsWriter::create(&path, Header::RESULTS).expect("a new file");
        let error = drive(solver, &setup, &mut writer, |_: &Progress| {
            Control::Continue
        })
        .expect_err("the run stops");
        let written = writer.finish().expect("the writer finishes");
        let ExplicitError::Acceleration { step, time, node } = error else {
            panic!("not a non-finite acceleration: {error}");
        };
        assert_eq!(step, 30);
        assert!(
            error.to_string().starts_with(&format!(
                "in step 30 (t = {time:e} s), node {} got an acceleration that is not a finite \
                 number",
                node.0
            )),
            "{error}"
        );

        let results = Results::open(&path).expect("the results open");
        assert_eq!(*results.end(), FileEnd::Closed);
        assert_eq!(results.n_states() as u64, written.states);
        assert!(written.states >= 3, "{} states", written.states);
        let last = results.state(results.n_states() - 1).expect("a state");
        assert!(last.time < time, "no state of the failed step");
        assert!(results.history().n_rows() >= results.n_states());
        drop(results);
        let _ = std::fs::remove_file(&path);
        error
    }

    /// The node that a non-finite acceleration names.
    fn node_of(error: &ExplicitError) -> NodeId {
        match error {
            ExplicitError::Acceleration { node, .. } => *node,
            other => panic!("not a non-finite acceleration: {other}"),
        }
    }

    #[test]
    fn a_non_finite_acceleration_stops_the_run_and_keeps_the_states_before() {
        let error = fail_with("nan-acceleration", &[nan_at(7, FaultInto::Acceleration)]);
        assert_eq!(node_of(&error), NodeId::new(7));
    }

    #[test]
    fn a_non_finite_angular_acceleration_stops_the_run_too() {
        let error = fail_with(
            "nan-angular-acceleration",
            &[nan_at(12, FaultInto::AngularAcceleration)],
        );
        assert_eq!(node_of(&error), NodeId::new(12));
    }

    #[test]
    fn the_lowest_node_with_a_non_finite_acceleration_is_named() {
        // Whichever of the two accelerations holds it.
        for (a, alpha) in [(9, 4), (3, 8)] {
            let error = fail_with(
                &format!("nan-lowest-{a}-{alpha}"),
                &[
                    nan_at(a, FaultInto::Acceleration),
                    nan_at(alpha, FaultInto::AngularAcceleration),
                ],
            );
            assert_eq!(
                node_of(&error),
                NodeId::new(a.min(alpha) as u32),
                "a at {a}, ω̇ at {alpha}"
            );
        }
    }

    #[test]
    fn a_state_is_due_once_per_step_at_or_after_its_time() {
        let mut s = Schedule::new(&[3.0, 1.0, 1.0, 0.0], 10.0);
        assert!(s.state_due(0.0), "the output time 0");
        assert!(!s.state_due(0.5));
        assert!(s.state_due(1.0), "at its time");
        assert!(!s.state_due(2.0));
        assert!(s.state_due(3.5), "after its time");
        assert!(!s.state_due(10.0));
    }

    #[test]
    fn several_output_times_in_one_step_give_one_state() {
        let mut s = Schedule::new(&[1.0, 1.5, 1.9], 10.0);
        assert!(s.state_due(2.0));
        assert!(!s.state_due(3.0));
    }

    #[test]
    fn history_rows_come_at_each_thousandth_of_the_end_time() {
        let mut s = Schedule::new(&[], 1.0);
        assert!(s.row_due(0.0));
        assert!(!s.row_due(0.0005));
        assert!(s.row_due(0.001));
        assert!(s.row_due(0.0035), "past 0.002 and 0.003: one row");
        assert!(!s.row_due(0.0039));
        assert!(s.row_due(1.0));
        assert!(!s.row_due(2.0), "none after the end time");
    }

    #[test]
    fn the_warning_names_the_step_the_element_and_the_fix() {
        let warning = Warning::BeyondTable {
            step: 12,
            time: 2.5e-4,
            element: ElemId::new(7),
        };
        assert_eq!(
            warning.to_string(),
            "from step 12 (t = 2.5e-4 s) on, the equivalent plastic strain at an integration \
             point of element 7 lies past the last point of the hardening table, where FormSim \
             continues the table's last segment (this warning is given once per run): extend \
             the table to larger strains"
        );
    }
}
