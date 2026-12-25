//! Runs: the project mapped to FS-106's setup, a run folder, and the forming run in its own
//! thread pool, with progress and cancel.

use std::fs;
use std::io;
use std::num::NonZeroUsize;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use formsim_core::math::Vec3;
use formsim_explicit::{self as explicit, Energies, Fixed, FormingSetup, Solver, Stroke};
use formsim_material::{HardeningTable, Swift, VonMises};
use formsim_mesh::{QuadMesh, QualityReport};
use formsim_model::{self as model, Clamp, YieldFunction};
use formsim_results::{Header, ResultsWriter};

use crate::diagnostic::Diagnostic;
use crate::map;
use crate::project::Project;
use crate::strings::{Num, api};

/// The name of the forming results in a run folder (ARCHITECTURE.md, "The project folder").
const FORMING_RESULTS: &str = "forming.fsres";

/// The folder of the runs in a project folder.
const RUNS: &str = "runs";

/// How to run a project.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct RunOptions {
    /// The number of threads of the run's own pool, at least 1. The results do not depend on
    /// it (R-EXP-02).
    pub threads: usize,
}

impl RunOptions {
    /// The options with `threads` threads.
    pub fn with_threads(threads: usize) -> Self {
        Self { threads }
    }
}

impl Default for RunOptions {
    /// As many threads as the machine runs at once, or 1 if that is unknown.
    fn default() -> Self {
        Self::with_threads(std::thread::available_parallelism().map_or(1, NonZeroUsize::get))
    }
}

/// Where a run is, for the progress callback.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Progress {
    /// The steps taken.
    pub step: u64,
    /// The time, in s.
    pub time: f64,
    /// The end time, in s.
    pub end_time: f64,
    /// The step that ended at `time`, in s; at t = 0 the first step.
    pub time_step: f64,
    /// The energies at `time`, in N·mm.
    pub energies: Energies,
    /// The balance error at `time` (explicit.md, "Energies").
    pub balance_error: f64,
}

/// What the progress callback tells the run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    /// Go on.
    Continue,
    /// End the run after the current step, which is written as the last state.
    Cancel,
}

/// How a run ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// It reached the end time. That does not certify the result: a run that diverges can
    /// reach a modest end time before a failure check fires; the largest balance error of
    /// its [`Summary`] tells.
    Completed,
    /// The progress callback cancelled it.
    Cancelled,
    /// It failed: the run's diagnostics say why. The states written before the failure stay
    /// readable. If the results file could not be created, the run folder has no file.
    Failed,
}

/// The figures of a run that ended without a failure.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Summary {
    /// The steps taken.
    pub steps: u64,
    /// The time at the end, in s.
    pub time: f64,
    /// The first time step, in s.
    pub first_time_step: f64,
    /// The states written.
    pub states: u64,
    /// The energies at the end, in N·mm.
    pub energies: Energies,
    /// The balance error at the end.
    pub balance_error: f64,
    /// The largest balance error of the run.
    pub largest_balance_error: f64,
}

/// A run that is ready to start: its setup checked, its thread pool built and its folder
/// made. The caller can install a log subscriber that writes into [`folder`](Self::folder),
/// and show the project's [`warnings`](Self::warnings), before it calls [`run`](Self::run).
///
/// A prepared run that is dropped without `run` leaves its folder, empty.
#[derive(Debug)]
pub struct PreparedRun {
    folder: PathBuf,
    threads: usize,
    pool: rayon::ThreadPool,
    setup: FormingSetup,
    /// The tools' names, for the diagnostics.
    tools: Vec<String>,
    /// The project's warnings, which the run gives first among its diagnostics.
    warnings: Vec<Diagnostic>,
}

/// A finished run: its folder, how it ended, and what the user should know.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    folder: PathBuf,
    forming_results: PathBuf,
    outcome: Outcome,
    summary: Option<Summary>,
    diagnostics: Vec<Diagnostic>,
}

impl Run {
    /// The run folder, `runs/<timestamp>/` in the project folder.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// The forming results, `forming.fsres` in the run folder. The file does not exist if the
    /// run failed because it could not be created.
    pub fn forming_results(&self) -> &Path {
        &self.forming_results
    }

    /// How the run ended.
    pub fn outcome(&self) -> Outcome {
        self.outcome
    }

    /// The figures of the run, if it ended without a failure.
    pub fn summary(&self) -> Option<&Summary> {
        self.summary.as_ref()
    }

    /// The run's diagnostics: first the project's warnings, those of [`Project::validate`]
    /// (also in [`PreparedRun::warnings`]); then the run's own warnings, such as a strain past
    /// the hardening table's end; and last the failure of a failed run. A run that fails in
    /// the solver has no warnings of its own here, because formsim-explicit's error does not
    /// carry them (ADR-0011).
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }
}

impl Project {
    /// Prepares a run: checks the project, maps it to FS-106's setup, builds the run's thread
    /// pool of `options.threads` threads, checks the setup's start (formsim-explicit's
    /// `Solver::new`) in it, and makes the run folder `runs/<timestamp>/` in the project
    /// folder. The timestamp is the UTC time in ISO 8601's basic format, such as
    /// `20261225T101530Z`; a folder that exists already is never reused: the next run of the
    /// same second gets `-2`, then `-3`.
    ///
    /// The warnings of [`validate`](Self::validate) do not stop a run: the prepared run keeps
    /// them, and the run gives them first among its diagnostics.
    ///
    /// # Errors
    ///
    /// Every error of [`validate`](Self::validate); the blank's mesh error; a setup that the
    /// solver refuses, such as nodes that start inside a tool; 0 threads, a pool that cannot
    /// be built, or a run folder that cannot be made. Nothing is written then.
    pub fn prepare_run(&self, options: &RunOptions) -> Result<PreparedRun, Vec<Diagnostic>> {
        self.prepare(self.validate(), options)
    }

    /// Prepares a run of the project whose diagnostics are `diagnostics`: their errors stop
    /// it, and their warnings go with it.
    fn prepare(
        &self,
        diagnostics: Vec<Diagnostic>,
        options: &RunOptions,
    ) -> Result<PreparedRun, Vec<Diagnostic>> {
        if options.threads == 0 {
            return Err(vec![Diagnostic::error(api::RUN_NO_THREADS, &[])]);
        }
        let (errors, warnings): (Vec<Diagnostic>, Vec<Diagnostic>) =
            diagnostics.into_iter().partition(Diagnostic::is_error);
        if !errors.is_empty() {
            return Err(errors);
        }
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(options.threads)
            .build()
            .map_err(|error| vec![thread_pool_error(options.threads, &error)])?;
        let tools: Vec<String> = self
            .model
            .tools
            .iter()
            .map(|tool| tool.name.clone())
            .collect();
        let setup = pool.install(|| self.checked_setup(&tools))?;
        let folder = create_run_folder(&self.folder.join(RUNS), &timestamp(SystemTime::now()))
            .map_err(|error| vec![error])?;
        Ok(PreparedRun {
            folder,
            threads: options.threads,
            pool,
            setup,
            tools,
            warnings,
        })
    }

    /// Prepares the run and runs it: [`prepare_run`](Self::prepare_run), then
    /// [`PreparedRun::run`].
    ///
    /// # Errors
    ///
    /// Those of [`prepare_run`](Self::prepare_run). A run that starts and then fails is not
    /// an error: its [`Run`] has the outcome [`Outcome::Failed`] and says why.
    pub fn run(
        &self,
        options: &RunOptions,
        progress: impl FnMut(&Progress) -> Control + Send,
    ) -> Result<Run, Vec<Diagnostic>> {
        Ok(self.prepare_run(options)?.run(progress))
    }

    /// The setup of the forming run, checked by the solver's start; inside the run's pool.
    fn checked_setup(&self, tools: &[String]) -> Result<FormingSetup, Vec<Diagnostic>> {
        let mesh = self.blank_mesh().map_err(|error| vec![error])?;
        let report = self.quality(&mesh).map_err(|error| vec![error])?;
        // formsim-explicit does not check the elements' orientation (FS-272); the mesher
        // makes them counterclockwise, which this checks.
        if report.invalid_elements > 0 {
            return Err(vec![invalid_elements(&report).in_file(&self.file)]);
        }
        let setup = self.forming_setup(mesh, tools)?;
        Solver::new(&setup)
            .map_err(|error| vec![map::explicit_error(&error, tools, None).in_file(&self.file)])?;
        Ok(setup)
    }

    /// The project in FS-106's terms: the blank, its material and shell, the clamp of the
    /// boundary nodes, the tools and the times.
    fn forming_setup(
        &self,
        mesh: QuadMesh,
        tools: &[String],
    ) -> Result<FormingSetup, Vec<Diagnostic>> {
        let one = |error: Diagnostic| vec![error.in_file(&self.file)];
        let project = &self.model;
        let material = &project.material;
        let elastic = self.elastic().map_err(|error| vec![error])?;
        let hardening = match &material.hardening {
            model::Hardening::Table { points } => {
                HardeningTable::new(points.clone()).map(formsim_material::Hardening::Table)
            }
            model::Hardening::Swift { k, eps0, n } => {
                Swift::new(*k, *eps0, *n).map(formsim_material::Hardening::Swift)
            }
        }
        .map_err(|error| one(map::material_error(&error)))?;
        let material_law = match material.yield_function {
            YieldFunction::VonMises => VonMises { elastic, hardening },
        };
        let forming = &project.forming;
        let shell = formsim_element::ShellParams::new(
            forming.thickness_integration_points as usize,
            forming.hourglass.membrane,
            forming.hourglass.bending,
            forming.hourglass.transverse,
        )
        .map_err(|error| one(map::element_error(&error)))?;
        let fixed = match project.boundary.clamp {
            Clamp::None => None,
            Clamp::Translations => Some(Fixed::Translations),
            Clamp::All => Some(Fixed::All),
        };
        let clamps = match fixed {
            Some(fixed) => mesh
                .boundary_nodes()
                .into_iter()
                .map(|node| explicit::Clamp { node, fixed })
                .collect(),
            None => Vec::new(),
        };
        let mut setup_tools = Vec::with_capacity(project.tools.len());
        for (index, (tool, surface)) in project.tools.iter().zip(&self.tools).enumerate() {
            let at = |error: Diagnostic| {
                one(error
                    .at_field(format!("/tools/{index}/motion"))
                    .of_tool(index))
            };
            let motion = match &tool.motion {
                model::Motion::Fixed => explicit::Motion::Fixed,
                model::Motion::Prescribed(motion) => {
                    let stroke = Stroke::new(motion.stroke, motion.speed, motion.ramp_time)
                        .map_err(|error| at(map::explicit_error(&error, tools, None)))?;
                    let [x, y, z] = motion.axis;
                    let axis = motion.unit_axis().unwrap_or_else(|| Vec3::new(x, y, z));
                    explicit::Motion::prescribed(axis, stroke)
                        .map_err(|error| at(map::explicit_error(&error, tools, None)))?
                }
            };
            setup_tools.push(explicit::Tool {
                name: tool.name.clone(),
                mesh: surface.clone().map_err(|error| vec![error])?,
                motion,
            });
        }
        let end_time = project.end_time().ok_or_else(|| {
            one(Diagnostic::error(api::PROBLEM_END_TIME_REQUIRED, &[])
                .at_field("/forming/end_time"))
        })?;
        let n = forming.output_states;
        // The quotient first, so that the last output time is the end time exactly.
        let output_times = (1..=n)
            .map(|k| end_time * (f64::from(k) / f64::from(n)))
            .collect();
        Ok(FormingSetup {
            mesh,
            thickness: project.blank.thickness,
            density: material.density,
            material: material_law,
            shell,
            clamps,
            tools: setup_tools,
            end_time,
            time_step_factor: forming.time_step_factor,
            output_times,
            initial_velocities: None,
        })
    }
}

impl PreparedRun {
    /// The run folder, made and empty.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// The project's warnings, those of [`Project::validate`]: the run logs them at its start
    /// and gives them first among its diagnostics.
    pub fn warnings(&self) -> &[Diagnostic] {
        &self.warnings
    }

    /// Runs the forming operation in the run's own pool (FS-106), writing `forming.fsres` in
    /// the run folder, and finishes the file whatever the outcome, so that the states written
    /// before a cancel or a failure stay readable.
    ///
    /// `progress` runs on the pool's thread that drives the run, at t = 0, about once per 10⁵
    /// element steps, and at the last step; returning [`Control::Cancel`] ends the run after
    /// the current step. The log subscriber that is the default where `run` is called
    /// receives the run's log: the facade passes it on to the pool's thread that drives the
    /// run, so that it gets that thread's lines too.
    ///
    /// # Panics
    ///
    /// A panic in `progress` goes on out of `run`, which then gives no [`Run`]. The results
    /// file keeps the states written before it, without its end record, so that it reads as a
    /// run that did not finish.
    pub fn run(self, mut progress: impl FnMut(&Progress) -> Control + Send) -> Run {
        let Self {
            folder,
            threads,
            pool,
            setup,
            tools,
            warnings,
        } = self;
        let path = folder.join(FORMING_RESULTS);
        // The project's warnings come first, and are logged here, once.
        let logged = warnings.len();
        let mut run = Run {
            folder,
            forming_results: path,
            outcome: Outcome::Failed,
            summary: None,
            diagnostics: warnings,
        };
        let mut writer = match ResultsWriter::create(&run.forming_results, Header::RESULTS) {
            Ok(writer) => writer,
            Err(error) => {
                for warning in &run.diagnostics {
                    tracing::warn!("{warning}");
                }
                let diagnostic = map::results_error(&error, Some(&run.forming_results));
                tracing::error!("{}", log_failed(&diagnostic));
                run.diagnostics.push(diagnostic);
                return run;
            }
        };
        tracing::info!(
            "{}",
            log_started(
                &run.folder,
                setup.mesh.elements.len(),
                setup.mesh.nodes.len(),
                threads,
                setup.end_time
            )
        );
        for warning in &run.diagnostics {
            tracing::warn!("{warning}");
        }
        let dispatch = tracing::dispatcher::get_default(tracing::Dispatch::clone);
        let result = pool.install(|| {
            tracing::dispatcher::with_default(&dispatch, || {
                explicit::run(&setup, &mut writer, |at| {
                    match progress(&Progress {
                        step: at.step,
                        time: at.time,
                        end_time: at.end_time,
                        time_step: at.time_step,
                        energies: at.energies,
                        balance_error: at.balance_error,
                    }) {
                        Control::Continue => explicit::Control::Continue,
                        Control::Cancel => explicit::Control::Cancel,
                    }
                })
            })
        });
        let finished = writer.finish();
        let file = &run.forming_results;
        match result {
            Ok(summary) => {
                run.outcome = match summary.outcome {
                    explicit::Outcome::Completed => Outcome::Completed,
                    explicit::Outcome::Cancelled => Outcome::Cancelled,
                };
                run.diagnostics
                    .extend(summary.warnings.iter().map(map::run_warning));
                run.summary = Some(Summary {
                    steps: summary.steps,
                    time: summary.time,
                    first_time_step: summary.first_time_step,
                    states: summary.states,
                    energies: summary.energies,
                    balance_error: summary.balance_error,
                    largest_balance_error: summary.largest_balance_error,
                });
            }
            Err(error) => {
                // In the results file, whose states end before the failure.
                let diagnostic = map::explicit_error(&error, &tools, Some(file));
                run.diagnostics.push(match diagnostic.location.file {
                    Some(_) => diagnostic,
                    None => diagnostic.in_file(file),
                });
            }
        }
        if let Err(error) = finished {
            let diagnostic = map::results_error(&error, Some(file));
            // The writer's first error comes back from the run and from finish().
            if !run.diagnostics.contains(&diagnostic) {
                run.diagnostics.push(diagnostic);
            }
            run.outcome = Outcome::Failed;
            run.summary = None;
        }
        for diagnostic in &run.diagnostics[logged..] {
            if diagnostic.is_error() {
                tracing::error!("{}", log_failed(diagnostic));
            } else {
                tracing::warn!("{diagnostic}");
            }
        }
        if let Some(line) = run
            .summary
            .as_ref()
            .and_then(|summary| log_ended(run.outcome, summary, file))
        {
            tracing::info!("{line}");
        }
        run
    }
}

/// The diagnostic of a thread pool that could not be built.
pub(crate) fn thread_pool_error(threads: usize, error: &dyn std::fmt::Display) -> Diagnostic {
    Diagnostic::error(
        api::RUN_THREAD_POOL,
        &[("threads", &threads), ("error", error)],
    )
}

/// The diagnostic of a mesh with inverted or non-convex elements, which names the element of
/// the smallest Jacobian ratio.
pub(crate) fn invalid_elements(report: &QualityReport) -> Diagnostic {
    let worst = report.jacobian_ratio.min_element.0;
    Diagnostic::error(
        api::MESH_INVALID_ELEMENTS,
        &[("count", &report.invalid_elements), ("element", &worst)],
    )
    .at_element(worst)
}

/// The log's line at the start of a run.
pub(crate) fn log_started(
    folder: &Path,
    elements: usize,
    nodes: usize,
    threads: usize,
    end_time: f64,
) -> String {
    api::LOG_RUN_STARTED.render(&[
        ("folder", &folder.display()),
        ("elements", &elements),
        ("nodes", &nodes),
        ("threads", &threads),
        ("end_time", &Num(end_time)),
    ])
}

/// The log's line at the end of a run that did not fail, whose results are in `file`.
pub(crate) fn log_ended(outcome: Outcome, summary: &Summary, file: &Path) -> Option<String> {
    let entry = match outcome {
        Outcome::Completed => api::LOG_RUN_COMPLETED,
        Outcome::Cancelled => api::LOG_RUN_CANCELLED,
        Outcome::Failed => return None,
    };
    Some(entry.render(&[
        ("steps", &summary.steps),
        ("time", &Num(summary.time)),
        ("states", &summary.states),
        ("file", &file.display()),
    ]))
}

/// The log's line for a run's failure.
pub(crate) fn log_failed(diagnostic: &Diagnostic) -> String {
    api::LOG_RUN_FAILED.render(&[("diagnostic", diagnostic)])
}

/// The diagnostic of a run folder that could not be made.
pub(crate) fn run_folder_error(folder: &Path, error: &io::Error) -> Diagnostic {
    Diagnostic::error(
        api::RUN_FOLDER,
        &[("folder", &folder.display()), ("error", error)],
    )
    .in_file(folder)
}

/// The UTC time `time` in ISO 8601's basic format, such as `20261225T101530Z`.
fn timestamp(time: SystemTime) -> String {
    // A clock before 1970 counts as 1970.
    let seconds = time
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let (days, second_of_day) = (seconds / 86_400, seconds % 86_400);
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}{month:02}{day:02}T{:02}{:02}{:02}Z",
        second_of_day / 3600,
        second_of_day % 3600 / 60,
        second_of_day % 60
    )
}

/// The date (year, month, day) of the day `days` after 1970-01-01, in the proleptic
/// Gregorian calendar (Hinnant, "chrono-Compatible Low-Level Date Algorithms",
/// `civil_from_days`, for days from 1970 on).
fn civil_from_days(days: u64) -> (u64, u64, u64) {
    let z = days + 719_468;
    let era = z / 146_097;
    let day_of_era = z % 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + u64::from(month <= 2);
    (year, month, day)
}

/// Makes the run folder `stamp` in `runs`, or `stamp-2`, `stamp-3` and so on, the first that
/// does not exist: creating it is the test, so two runs never get the same folder.
fn create_run_folder(runs: &Path, stamp: &str) -> Result<PathBuf, Diagnostic> {
    let failed = run_folder_error;
    fs::create_dir_all(runs).map_err(|error| failed(runs, &error))?;
    let mut n = 1_u64;
    loop {
        let folder = if n == 1 {
            runs.join(stamp)
        } else {
            runs.join(format!("{stamp}-{n}"))
        };
        match fs::create_dir(&folder) {
            Ok(()) => return Ok(folder),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => n += 1,
            Err(error) => return Err(failed(&folder, &error)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn timestamps_are_utc_in_basic_format() {
        let at = |seconds: u64| timestamp(UNIX_EPOCH + Duration::from_secs(seconds));
        assert_eq!(at(0), "19700101T000000Z");
        // 2000-02-29 23:59:59 UTC, a leap day.
        assert_eq!(at(951_868_799), "20000229T235959Z");
        // 2026-12-25 10:15:30 UTC.
        assert_eq!(at(1_798_193_730), "20261225T101530Z");
        // 2100-03-01 00:00:00 UTC: 2100 is not a leap year.
        assert_eq!(at(4_107_542_400), "21000301T000000Z");
    }

    #[test]
    fn runs_in_the_same_second_get_their_own_folders() {
        let runs = std::env::temp_dir().join(format!(
            "formsim-api-run-folders-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        let stamp = "20261225T101530Z";
        let first = create_run_folder(&runs, stamp).expect("the first folder");
        let second = create_run_folder(&runs, stamp).expect("the second folder");
        let third = create_run_folder(&runs, stamp).expect("the third folder");
        assert_eq!(first, runs.join(stamp));
        assert_eq!(second, runs.join("20261225T101530Z-2"));
        assert_eq!(third, runs.join("20261225T101530Z-3"));
        assert!(first.is_dir() && second.is_dir() && third.is_dir());
        fs::remove_dir_all(&runs).expect("the test folders are removed");
    }

    /// A log subscriber that keeps the messages of the events it receives.
    #[derive(Clone, Default)]
    struct Messages(std::sync::Arc<std::sync::Mutex<Vec<String>>>);

    impl tracing::Subscriber for Messages {
        fn enabled(&self, _: &tracing::Metadata<'_>) -> bool {
            true
        }
        fn new_span(&self, _: &tracing::span::Attributes<'_>) -> tracing::span::Id {
            tracing::span::Id::from_u64(1)
        }
        fn record(&self, _: &tracing::span::Id, _: &tracing::span::Record<'_>) {}
        fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}
        fn event(&self, event: &tracing::Event<'_>) {
            struct Message<'a>(&'a mut String);
            impl tracing::field::Visit for Message<'_> {
                fn record_debug(
                    &mut self,
                    field: &tracing::field::Field,
                    value: &dyn std::fmt::Debug,
                ) {
                    if field.name() == "message" {
                        *self.0 = format!("{value:?}");
                    }
                }
            }
            let mut message = String::new();
            event.record(&mut Message(&mut message));
            self.0.lock().expect("the messages lock").push(message);
        }
        fn enter(&self, _: &tracing::span::Id) {}
        fn exit(&self, _: &tracing::span::Id) {}
    }

    /// A project of a 10 × 10 mm blank (4 elements) that runs 10 µs against a fixed plane far
    /// above it, in a new folder.
    fn project_far_from_its_tool() -> Project {
        let json = r#"{
          "format": "formsim-project",
          "version": 0,
          "blank": {
            "shape": { "type": "rectangle", "corner": [0.0, 0.0], "width": 10.0, "height": 10.0 },
            "z": 0.0,
            "thickness": 1.0,
            "element_size": 5.0
          },
          "material": {
            "density": 7.85e-9,
            "youngs_modulus": 207000.0,
            "poissons_ratio": 0.3,
            "yield_function": { "type": "von_mises" },
            "hardening": { "type": "table", "points": [[0.0, 300.0], [0.2, 480.0]] }
          },
          "tools": [
            {
              "name": "Plane",
              "role": "die",
              "geometry": { "type": "stl", "file": "plane.stl", "unit": "mm" },
              "flip_normals": false,
              "motion": { "type": "fixed" }
            }
          ],
          "boundary": { "clamp": "all" },
          "forming": { "end_time": 1e-5 }
        }"#;
        // One triangle 10 mm above the blank, its normal down towards it.
        let stl = "solid plane\n facet normal 0 0 -1\n  outer loop\n   vertex -20 -20 10\n   \
                   vertex 0 20 10\n   vertex 20 -20 10\n  endloop\n endfacet\nendsolid plane\n";
        let plane = formsim_geom::read_stl(stl.as_bytes(), formsim_geom::LengthUnit::Millimetre)
            .expect("the plane reads")
            .mesh;
        let folder = std::env::temp_dir().join(format!(
            "formsim-api-run-warnings-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos())
        ));
        fs::create_dir_all(&folder).expect("the project folder");
        Project {
            file: folder.join("formsim-project.json"),
            folder,
            model: model::Project::from_json(json).expect("the project reads"),
            tools: vec![Ok(plane)],
        }
    }

    #[test]
    fn the_projects_warnings_go_with_the_run_into_its_diagnostics_and_its_log() {
        // Version 0 has no rule that gives a warning, so the test gives one to the run's
        // preparation, as validate() would.
        let project = project_far_from_its_tool();
        assert_eq!(project.validate(), Vec::new());
        let warning = Diagnostic::warning(
            api::PROJECT_DENSITY_UNITS,
            &[("density", &Num(2e-6)), ("limit", &Num(1e-6))],
        )
        .at_field("/material/density")
        .in_file(&project.file);
        let prepared = project
            .prepare(vec![warning.clone()], &RunOptions::with_threads(1))
            .expect("a warning does not stop a run");
        assert_eq!(prepared.warnings(), std::slice::from_ref(&warning));

        // No other unit test of the crate starts a run, so no other thread reaches the run's
        // log calls first, which would hide them (tracing caches their interest; see
        // tests/log.rs).
        let messages = Messages::default();
        let run = tracing::subscriber::with_default(messages.clone(), || {
            prepared.run(|_| Control::Continue)
        });
        assert_eq!(run.outcome(), Outcome::Completed, "{:?}", run.diagnostics());
        assert_eq!(run.diagnostics(), std::slice::from_ref(&warning));
        let log = messages.0.lock().expect("the messages lock").clone();
        let shown = warning.to_string();
        assert_eq!(
            log.iter().filter(|line| **line == shown).count(),
            1,
            "{log:?}"
        );
        // The warning comes right after the line that starts the run.
        let started = log
            .iter()
            .position(|line| line.starts_with("run started in"))
            .expect("the start's line");
        assert_eq!(log.get(started + 1), Some(&shown), "{log:?}");
        fs::remove_dir_all(project.folder()).expect("the test folder is removed");
    }

    #[test]
    fn a_project_with_errors_is_refused_with_its_errors_only() {
        let project = project_far_from_its_tool();
        let warning = Diagnostic::warning(
            api::PROJECT_DENSITY_UNITS,
            &[("density", &Num(2e-6)), ("limit", &Num(1e-6))],
        );
        let error = Diagnostic::error(api::PROBLEM_NO_TOOLS, &[]).at_field("/tools");
        let refused = project
            .prepare(vec![warning, error.clone()], &RunOptions::with_threads(1))
            .expect_err("an error stops a run");
        assert_eq!(refused, [error]);
        assert!(!project.folder().join(RUNS).exists());
        fs::remove_dir_all(project.folder()).expect("the test folder is removed");
    }
}
