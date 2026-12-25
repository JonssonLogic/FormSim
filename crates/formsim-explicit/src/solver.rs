//! The time loop of explicit.md, "Central differences": the solver's state, its start and
//! one step.

use std::mem;

use formsim_contact::{
    ContactForces, ContactTool, ToolSurface, contact_pass, initial_penetrations,
};
use formsim_core::id::NodeId;
use formsim_core::math::Vec3;
use formsim_core::par::{Adjacency, gather, ordered_sum};
use formsim_element::{ElementStates, Kinematics, ShellParams, StepOutputs, lumped_mass};
use formsim_material::VonMises;
use rayon::prelude::*;

use crate::setup::{self, element_id, node_id};
use crate::{
    Energies, ExplicitError, FormingSetup, Motion, Warning, accelerations, advance,
    first_non_finite, half_step, kinetic_energy, tool_work_increment, work_increment,
};

/// Entries per rayon task in the solver's own loops at least.
const MIN_TASK_LEN: usize = 4096;

/// The explicit solver: the state of a forming run and its time loop (explicit.md, "Central
/// differences"), one step at a time. [`run`](crate::run) drives it to the end time and writes
/// the results; tests and benchmarks drive it directly.
///
/// [`new`](Self::new) checks the setup and makes the start: the lumped masses, the first step
/// Δt1/2 from the elements' Δte at x0, the initial-penetration check and the contact pass at
/// x0, and a0. Each [`step`](Self::step) takes the solver from tn to tn+1.
///
/// Every sum over nodes or elements is an ordered sum and the element forces reach the nodes
/// through `formsim_core::par::gather`, so the state after each step is bit-identical for any
/// number of threads (ADR-0005). The solver runs in the caller's rayon pool.
#[derive(Clone, Debug)]
pub struct Solver {
    // The model.
    elements: Vec<[NodeId; 4]>,
    adjacency: Adjacency,
    material: VonMises,
    density: f64,
    shell: ShellParams,
    /// t0, in mm.
    thickness: f64,
    time_step_factor: f64,
    mass: Vec<f64>,
    inertia: Vec<f64>,
    fixed_translations: Vec<usize>,
    fixed_rotations: Vec<usize>,
    surfaces: Vec<ToolSurface>,
    motions: Vec<Motion>,

    // The state at tn.
    steps: u64,
    time: f64,
    first_time_step: f64,
    /// The step that ended at tn, Δtn−1/2; Δt1/2 at t = 0.
    time_step: f64,
    /// The step that the next call takes, Δtn+1/2.
    next_time_step: f64,
    x: Vec<Vec3>,
    v: Vec<Vec3>,
    v_half: Vec<Vec3>,
    a: Vec<Vec3>,
    omega: Vec<Vec3>,
    omega_half: Vec<Vec3>,
    alpha: Vec<Vec3>,
    f_int: Vec<Vec3>,
    m_int: Vec<Vec3>,
    states: ElementStates,
    contact: ContactForces,
    strokes: Vec<f64>,
    work: Work,
    energies: Energies,
    largest_balance_error: f64,
    warnings: Vec<Warning>,
    /// The error of a failed step, which every later step returns.
    failure: Option<ExplicitError>,

    // The working memory of a step, sized once.
    x_next: Vec<Vec3>,
    f_int_next: Vec<Vec3>,
    m_int_next: Vec<Vec3>,
    gathered: Vec<[f64; 6]>,
    outputs: StepOutputs,
    contact_next: ContactForces,
    strokes_next: Vec<f64>,

    /// The faults that a unit test injects.
    #[cfg(test)]
    faults: Vec<Fault>,
}

/// The work terms summed over the steps, in N·mm (explicit.md, "Energies").
#[derive(Clone, Copy, Debug, Default)]
struct Work {
    /// Wint.
    internal: f64,
    /// Ehg.
    hourglass: f64,
    /// Wc.
    contact: f64,
    /// Wtool.
    tool: f64,
}

/// A NaN that a unit test puts into a node's acceleration or angular acceleration in one step,
/// just before the check of step 8. That check is the backstop for the forces and moments,
/// which the element pass does not check for finite values (FS-262); no test input is known
/// that reaches it before an earlier check fails, so the unit tests reach it this way.
#[cfg(test)]
#[derive(Clone, Copy, Debug)]
pub(crate) struct Fault {
    /// The step, counted from 1.
    pub step: u64,
    /// The node.
    pub node: usize,
    /// Which of the node's accelerations gets the NaN.
    pub into: FaultInto,
}

/// The acceleration that a [`Fault`] makes NaN.
#[cfg(test)]
#[derive(Clone, Copy, Debug)]
pub(crate) enum FaultInto {
    /// an+1, in its y component.
    Acceleration,
    /// ω̇n+1, in its x component.
    AngularAcceleration,
}

impl Solver {
    /// Checks `setup` and makes the start (explicit.md, "Central differences", "Start"):
    ///
    /// 1. the lumped masses and rotary inertias at x0;
    /// 2. each element's Δte at x0 (the internal forces at x0 are zero: the blank starts
    ///    stress-free);
    /// 3. the first step Δt1/2 = factor · min Δte(x0);
    /// 4. the initial-penetration check, and the contact pass at x0 with the penalty
    ///    stiffness from Δt1/2; then a0 and ω̇0 = 0, zero on clamped degrees of freedom.
    ///
    /// The velocities and the angular velocities start at the setup's start option
    /// ([`FormingSetup::initial_velocities`]), or at rest; clamped degrees of freedom start at
    /// zero.
    ///
    /// # Errors
    ///
    /// [`ExplicitError::Setup`] for the first rule of [`SetupError`](crate::SetupError) that
    /// the setup breaks, and [`ExplicitError::InitialPenetration`] if nodes start inside a
    /// tool. The contact pass and the accelerations at x0 are checked too, as
    /// [`ExplicitError::Contact`] and [`ExplicitError::Acceleration`] in step 0. The checks
    /// before the pass leave it no input that fails: the setup's positions are finite, and a
    /// node behind a tool's surface is an initial penetration. Only an extreme setup reaches
    /// the acceleration's check, such as a first step so small that the penalty stiffness
    /// 0.1 m/Δt1/2² overflows for a node in contact.
    pub fn new(setup: &FormingSetup) -> Result<Self, ExplicitError> {
        let checked = setup::check(setup)?;
        let nodes = &setup.mesh.nodes;
        let n = nodes.len();
        let elements = setup.mesh.elements.clone();
        let (mass, inertia) = lumped_mass(nodes, &elements, setup.density, setup.thickness);
        let first_time_step = checked.first_time_step;

        let surfaces: Vec<ToolSurface> = setup
            .tools
            .iter()
            .map(|tool| ToolSurface::new(tool.mesh.clone()))
            .collect();
        let motions: Vec<Motion> = setup.tools.iter().map(|tool| tool.motion).collect();
        let mut contact = ContactForces::new(n, surfaces.len());
        {
            let tools = contact_tools(&surfaces, &motions, 0.0);
            let penetrations = initial_penetrations(nodes, setup.thickness, &tools);
            if !penetrations.is_empty() {
                return Err(ExplicitError::InitialPenetration {
                    thickness: setup.thickness,
                    penetrations,
                });
            }
            contact_pass(
                nodes,
                &mass,
                setup.thickness,
                first_time_step,
                &tools,
                &mut contact,
            )
            .map_err(|error| ExplicitError::Contact {
                step: 0,
                time: 0.0,
                error,
            })?;
        }

        let zeros = vec![Vec3::zeros(); n];
        let (mut v, mut omega): (Vec<Vec3>, Vec<Vec3>) = match &setup.initial_velocities {
            Some(start) => start
                .iter()
                .map(|node| (node.velocity, node.angular_velocity))
                .unzip(),
            None => (zeros.clone(), zeros.clone()),
        };
        zero(&mut v, &checked.fixed_translations);
        zero(&mut omega, &checked.fixed_rotations);
        let mut a = zeros.clone();
        let mut alpha = zeros.clone();
        accelerations(&zeros, Some(contact.node_forces()), &mass, &mut a);
        accelerations(&zeros, None, &inertia, &mut alpha);
        zero(&mut a, &checked.fixed_translations);
        zero(&mut alpha, &checked.fixed_rotations);
        if let Some(node) = lowest(first_non_finite(&a), first_non_finite(&alpha)) {
            return Err(ExplicitError::Acceleration {
                step: 0,
                time: 0.0,
                node: node_id(node),
            });
        }
        let kinetic = kinetic_energy(&mass, &v) + kinetic_energy(&inertia, &omega);
        let strokes: Vec<f64> = motions.iter().map(|m| m.stroke_at(0.0)).collect();
        let n_elements = elements.len();

        Ok(Self {
            states: ElementStates::new(n_elements, &setup.shell, setup.thickness),
            outputs: StepOutputs::new(n_elements),
            contact_next: ContactForces::new(n, surfaces.len()),
            elements,
            adjacency: checked.adjacency,
            material: setup.material.clone(),
            density: setup.density,
            shell: setup.shell,
            thickness: setup.thickness,
            time_step_factor: setup.time_step_factor,
            mass,
            inertia,
            fixed_translations: checked.fixed_translations,
            fixed_rotations: checked.fixed_rotations,
            surfaces,
            motions,
            steps: 0,
            time: 0.0,
            first_time_step,
            time_step: first_time_step,
            next_time_step: first_time_step,
            x: nodes.clone(),
            v,
            v_half: zeros.clone(),
            a,
            omega,
            omega_half: zeros.clone(),
            alpha,
            f_int: zeros.clone(),
            m_int: zeros.clone(),
            contact,
            strokes_next: strokes.clone(),
            strokes,
            work: Work::default(),
            energies: Energies {
                kinetic,
                initial_kinetic: kinetic,
                ..Energies::default()
            },
            largest_balance_error: 0.0,
            warnings: Vec::new(),
            failure: None,
            x_next: zeros.clone(),
            f_int_next: zeros.clone(),
            m_int_next: zeros,
            gathered: vec![[0.0; 6]; n],
            #[cfg(test)]
            faults: Vec::new(),
        })
    }

    /// One step n → n+1 of explicit.md, "Central differences":
    ///
    /// 1. tn+1 = tn + Δtn+1/2;
    /// 2. vn+1/2 = vn + (Δtn+1/2/2) an, and the same for ω;
    /// 3. clamped degrees of freedom set to zero in vn+1/2 and ωn+1/2;
    /// 4. xn+1 = xn + Δtn+1/2 vn+1/2; the tools move to s(tn+1)·a;
    /// 5. the element pass (FS-105), and the internal forces gathered to the nodes;
    /// 6. Δtn+3/2 = factor · min Δte(xn+1);
    /// 7. the contact pass at xn+1, with the penalty stiffness from Δtn+3/2 (FS-112);
    /// 8. an+1 = (fc − fint)/m and ω̇n+1 = −mint/I, zero on clamped degrees of freedom;
    /// 9. vn+1 = vn+1/2 + (Δtn+1/2/2) an+1, and the same for ω, zero on clamped degrees of
    ///    freedom;
    /// 10. the energies at tn+1 (explicit.md, "Energies").
    ///
    /// The step does not look at the end time: [`run`](crate::run) does.
    ///
    /// # Errors
    ///
    /// Each names the step and its time tn+1, and the element, node or tool (explicit.md,
    /// "Central differences", "Failure checks"), in the order of the steps above:
    ///
    /// - [`ExplicitError::Element`] if the element pass fails (step 5), which includes a node
    ///   whose position xn+1 is not finite: every node belongs to an element, and such an
    ///   element has no frame;
    /// - [`ExplicitError::ElementTimeStep`] if an element's Δte is not a finite number above
    ///   0, and [`ExplicitError::TimeStepCollapse`] if Δtn+3/2 falls below 1 % of Δt1/2
    ///   (step 6);
    /// - [`ExplicitError::Contact`] if a node crossed a tool surface (step 7);
    /// - [`ExplicitError::Acceleration`] if a node's an+1 or ω̇n+1 is not finite (step 8):
    ///   the backstop for the forces and moments, which the element pass does not check for
    ///   finite values (FS-262).
    ///
    /// After an error the state mixes two times and is no state of the model: the solver
    /// keeps the error and returns it from every later call.
    pub fn step(&mut self) -> Result<(), ExplicitError> {
        if let Some(error) = &self.failure {
            return Err(error.clone());
        }
        let result = self.advance_one();
        if let Err(error) = &result {
            self.failure = Some(error.clone());
        }
        result
    }

    fn advance_one(&mut self) -> Result<(), ExplicitError> {
        let dt = self.next_time_step;
        let step = self.steps + 1;
        let time = self.time + dt;

        half_step(&self.v, &self.a, dt, &mut self.v_half);
        half_step(&self.omega, &self.alpha, dt, &mut self.omega_half);
        zero(&mut self.v_half, &self.fixed_translations);
        zero(&mut self.omega_half, &self.fixed_rotations);
        advance(&self.x, &self.v_half, dt, &mut self.x_next);
        for (stroke, motion) in self.strokes_next.iter_mut().zip(&self.motions) {
            *stroke = motion.stroke_at(time);
        }

        let kinematics = Kinematics {
            x_n: &self.x,
            x_next: &self.x_next,
            velocity: &self.v_half,
            angular_velocity: &self.omega_half,
            dt,
        };
        formsim_element::step(
            &self.elements,
            &kinematics,
            &self.material,
            self.density,
            &self.shell,
            &mut self.states,
            &mut self.outputs,
        )
        .map_err(|error| ExplicitError::Element { step, time, error })?;
        gather(&self.adjacency, self.outputs.forces(), &mut self.gathered);
        split(&self.gathered, &mut self.f_int_next, &mut self.m_int_next);

        let (element, smallest) =
            smallest_time_step(self.outputs.time_steps()).map_err(|(element, time_step)| {
                ExplicitError::ElementTimeStep {
                    step,
                    time,
                    element: element_id(element),
                    time_step,
                }
            })?;
        let dt_next = self.time_step_factor * smallest;
        if dt_next < 0.01 * self.first_time_step {
            return Err(ExplicitError::TimeStepCollapse {
                step,
                time,
                element: element_id(element),
                time_step: dt_next,
                first: self.first_time_step,
            });
        }

        let tools = contact_tools(&self.surfaces, &self.motions, time);
        contact_pass(
            &self.x_next,
            &self.mass,
            self.thickness,
            dt_next,
            &tools,
            &mut self.contact_next,
        )
        .map_err(|error| ExplicitError::Contact { step, time, error })?;

        accelerations(
            &self.f_int_next,
            Some(self.contact_next.node_forces()),
            &self.mass,
            &mut self.a,
        );
        accelerations(&self.m_int_next, None, &self.inertia, &mut self.alpha);
        zero(&mut self.a, &self.fixed_translations);
        zero(&mut self.alpha, &self.fixed_rotations);
        #[cfg(test)]
        for fault in self.faults.iter().filter(|fault| fault.step == step) {
            match fault.into {
                FaultInto::Acceleration => self.a[fault.node].y = f64::NAN,
                FaultInto::AngularAcceleration => self.alpha[fault.node].x = f64::NAN,
            }
        }
        if let Some(node) = lowest(first_non_finite(&self.a), first_non_finite(&self.alpha)) {
            return Err(ExplicitError::Acceleration {
                step,
                time,
                node: node_id(node),
            });
        }

        half_step(&self.v_half, &self.a, dt, &mut self.v);
        half_step(&self.omega_half, &self.alpha, dt, &mut self.omega);
        zero(&mut self.v, &self.fixed_translations);
        zero(&mut self.omega, &self.fixed_rotations);

        self.add_work(dt);
        let kinetic =
            kinetic_energy(&self.mass, &self.v) + kinetic_energy(&self.inertia, &self.omega);
        self.energies = Energies {
            kinetic,
            internal: self.work.internal - self.work.hourglass,
            hourglass: self.work.hourglass,
            contact: self.work.tool - self.work.contact,
            tool_work: self.work.tool,
            external_work: 0.0,
            initial_kinetic: self.energies.initial_kinetic,
        };
        self.largest_balance_error = self
            .largest_balance_error
            .max(self.energies.balance_error());
        self.note_beyond_table(step, time);

        mem::swap(&mut self.x, &mut self.x_next);
        mem::swap(&mut self.f_int, &mut self.f_int_next);
        mem::swap(&mut self.m_int, &mut self.m_int_next);
        mem::swap(&mut self.contact, &mut self.contact_next);
        mem::swap(&mut self.strokes, &mut self.strokes_next);
        self.steps = step;
        self.time = time;
        self.time_step = dt;
        self.next_time_step = dt_next;
        Ok(())
    }

    /// Adds the step's work increments (explicit.md, "Energies"): the `*_next` arrays hold
    /// the forces at tn+1, the others those at tn.
    fn add_work(&mut self, dt: f64) {
        let internal = work_increment(&self.f_int, &self.f_int_next, &self.v_half, dt)
            + work_increment(&self.m_int, &self.m_int_next, &self.omega_half, dt);
        let hourglass = self.outputs.hourglass_energy();
        let hourglass = ordered_sum(hourglass.len(), |e| hourglass[e]);
        let contact = work_increment(
            self.contact.node_forces(),
            self.contact_next.node_forces(),
            &self.v_half,
            dt,
        );
        let (before, after) = (self.contact.tool_forces(), self.contact_next.tool_forces());
        let tool = self
            .motions
            .iter()
            .enumerate()
            .fold(0.0, |sum, (t, motion)| {
                sum + tool_work_increment(
                    before[t],
                    after[t],
                    motion.axis(),
                    self.strokes_next[t] - self.strokes[t],
                )
            });
        self.work.internal += internal;
        self.work.hourglass += hourglass;
        self.work.contact += contact;
        self.work.tool += tool;
    }

    /// Records the run's one beyond-table warning (material.md, "Hardening") at the first
    /// step whose element pass reports a point past a table, and logs it once.
    fn note_beyond_table(&mut self, step: u64, time: f64) {
        if self
            .warnings
            .iter()
            .any(|w| matches!(w, Warning::BeyondTable { .. }))
        {
            return;
        }
        if let Some(element) = self.outputs.beyond_table().iter().position(|&b| b) {
            let warning = Warning::BeyondTable {
                step,
                time,
                element: element_id(element),
            };
            tracing::warn!("{warning}");
            self.warnings.push(warning);
        }
    }

    /// Makes `fault` happen in its step, in a unit test, besides the faults injected before.
    #[cfg(test)]
    pub(crate) fn inject(&mut self, fault: Fault) {
        self.faults.push(fault);
    }

    /// The number of steps taken.
    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// The current time tn, in s.
    pub fn time(&self) -> f64 {
        self.time
    }

    /// The step that ended at the current time, Δtn−1/2, in s; at t = 0 the first step.
    pub fn time_step(&self) -> f64 {
        self.time_step
    }

    /// The step that the next call of [`step`](Self::step) takes, Δtn+1/2, in s.
    pub fn next_time_step(&self) -> f64 {
        self.next_time_step
    }

    /// The first step Δt1/2 = factor · min Δte(x0), in s.
    pub fn first_time_step(&self) -> f64 {
        self.first_time_step
    }

    /// The nodes' positions xn, in mm.
    pub fn positions(&self) -> &[Vec3] {
        &self.x
    }

    /// The nodes' whole-step velocities vn, in mm/s.
    pub fn velocities(&self) -> &[Vec3] {
        &self.v
    }

    /// The nodes' half-step velocities vn−1/2 of the last step, in mm/s; zero before the
    /// first step.
    pub fn half_step_velocities(&self) -> &[Vec3] {
        &self.v_half
    }

    /// The nodes' accelerations an, in mm/s².
    pub fn accelerations(&self) -> &[Vec3] {
        &self.a
    }

    /// The nodes' whole-step angular velocities ωn, in rad/s.
    pub fn angular_velocities(&self) -> &[Vec3] {
        &self.omega
    }

    /// The nodes' half-step angular velocities ωn−1/2 of the last step, in rad/s; zero
    /// before the first step.
    pub fn half_step_angular_velocities(&self) -> &[Vec3] {
        &self.omega_half
    }

    /// The nodes' angular accelerations ω̇n, in rad/s².
    pub fn angular_accelerations(&self) -> &[Vec3] {
        &self.alpha
    }

    /// The lumped nodal masses, in t.
    pub fn masses(&self) -> &[f64] {
        &self.mass
    }

    /// The nodal rotary inertias, in t·mm².
    pub fn rotary_inertias(&self) -> &[f64] {
        &self.inertia
    }

    /// The elements' state at tn.
    pub fn element_states(&self) -> &ElementStates {
        &self.states
    }

    /// Each node's total contact force at tn, in N.
    pub fn contact_forces(&self) -> &[Vec3] {
        self.contact.node_forces()
    }

    /// The total force that each tool exerts on the blank at tn, in N.
    pub fn tool_forces(&self) -> &[Vec3] {
        self.contact.tool_forces()
    }

    /// Each tool's stroke s(tn), in mm; 0 for a fixed tool.
    pub fn tool_strokes(&self) -> &[f64] {
        &self.strokes
    }

    /// Each tool's position at tn, the translation s(tn)·a of its mesh, in mm.
    pub fn tool_positions(&self) -> Vec<Vec3> {
        self.motions
            .iter()
            .map(|motion| motion.translation(self.time))
            .collect()
    }

    /// The energies at tn.
    pub fn energies(&self) -> &Energies {
        &self.energies
    }

    /// The balance error at tn (explicit.md, "Energies").
    pub fn balance_error(&self) -> f64 {
        self.energies.balance_error()
    }

    /// The largest balance error of the steps so far; 0 before the first step.
    pub fn largest_balance_error(&self) -> f64 {
        self.largest_balance_error
    }

    /// The warnings so far: at most one beyond-table warning (material.md, "Hardening").
    pub fn warnings(&self) -> &[Warning] {
        &self.warnings
    }
}

/// The tools for the contact pass at time `time`.
fn contact_tools<'a>(
    surfaces: &'a [ToolSurface],
    motions: &[Motion],
    time: f64,
) -> Vec<ContactTool<'a>> {
    surfaces
        .iter()
        .zip(motions)
        .map(|(surface, motion)| ContactTool {
            surface,
            translation: motion.translation(time),
        })
        .collect()
}

/// Sets the entries of `nodes` to the zero vector, +0.0 in each component.
fn zero(values: &mut [Vec3], nodes: &[usize]) {
    for &node in nodes {
        values[node] = Vec3::zeros();
    }
}

/// The lower of two optional indices.
fn lowest(a: Option<usize>, b: Option<usize>) -> Option<usize> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    }
}

/// Splits the gathered [fx, fy, fz, mx, my, mz] into forces and moments.
fn split(gathered: &[[f64; 6]], forces: &mut [Vec3], moments: &mut [Vec3]) {
    forces
        .par_iter_mut()
        .zip(moments.par_iter_mut())
        .zip(gathered.par_iter())
        .with_min_len(MIN_TASK_LEN)
        .for_each(|((f, m), g)| {
            *f = Vec3::new(g[0], g[1], g[2]);
            *m = Vec3::new(g[3], g[4], g[5]);
        });
}

/// The smallest Δte and its element, the lowest among equals; or, as the error, the lowest
/// element whose Δte is not a finite number above 0, with its Δte. The result does not depend
/// on the number of threads.
fn smallest_time_step(time_steps: &[f64]) -> Result<(usize, f64), (usize, f64)> {
    if let Some(e) = time_steps
        .par_iter()
        .with_min_len(MIN_TASK_LEN)
        .position_first(|&dt| !(dt.is_finite() && dt > 0.0))
    {
        return Err((e, time_steps[e]));
    }
    Ok(time_steps
        .par_iter()
        .copied()
        .enumerate()
        .with_min_len(MIN_TASK_LEN)
        .reduce(
            || (usize::MAX, f64::INFINITY),
            |a, b| if (b.1, b.0) < (a.1, a.0) { b } else { a },
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_smallest_time_step_is_the_lowest_among_equals() {
        assert_eq!(smallest_time_step(&[3.0, 1.0, 2.0, 1.0]), Ok((1, 1.0)));
        let many: Vec<f64> = (0..20_000).map(|i| 1.0 + (i % 5000) as f64).collect();
        assert_eq!(smallest_time_step(&many), Ok((0, 1.0)));
    }

    #[test]
    fn a_time_step_that_is_not_finite_and_positive_is_reported() {
        assert_eq!(smallest_time_step(&[3.0, 0.0, f64::NAN]), Err((1, 0.0)));
        let bad = smallest_time_step(&[3.0, f64::NAN, -1.0]).unwrap_err();
        assert_eq!(bad.0, 1);
        assert!(bad.1.is_nan());
    }

    #[test]
    fn lowest_takes_the_lower_index() {
        assert_eq!(lowest(Some(4), Some(2)), Some(2));
        assert_eq!(lowest(None, Some(2)), Some(2));
        assert_eq!(lowest(Some(4), None), Some(4));
        assert_eq!(lowest(None, None), None);
    }
}
