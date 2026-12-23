//! The mesh pass: one step of every element, in parallel (shell.md, "Which configuration";
//! explicit.md, "Central differences", step 5).

use formsim_core::id::{ElemId, NodeId};
use formsim_core::math::{Strain2, Vec3};
use formsim_material::{MaterialError, PointState, VonMises};
use rayon::prelude::*;

use crate::state::StateParts;
use crate::{
    ElementError, ElementStates, Geometry, HourglassConstants, MAX_NIP, NodalForces, ShellParams,
    characteristic_length, hourglass_forces, hourglass_rates, internal_forces, resultants,
    strain_rates, wave_speed,
};

/// The nodal kinematics of one step n → n+1 of the time loop (explicit.md, "Central
/// differences"), one entry per node, in global components: the positions at tn and tn+1,
/// the half-step velocities and the step.
#[derive(Clone, Copy, Debug)]
pub struct Kinematics<'a> {
    /// xn, in mm.
    pub x_n: &'a [Vec3],
    /// xn+1, in mm.
    pub x_next: &'a [Vec3],
    /// vn+1/2, in mm/s.
    pub velocity: &'a [Vec3],
    /// ωn+1/2, in rad/s.
    pub angular_velocity: &'a [Vec3],
    /// Δtn+1/2, in s.
    pub dt: f64,
}

/// What the mesh pass writes for each element, sized once by [`StepOutputs::new`] and
/// overwritten by every [`step`].
#[derive(Clone, Debug)]
pub struct StepOutputs {
    /// Four slots per element, [fx, fy, fz, mx, my, mz] in global axes.
    forces: Vec<[f64; 6]>,
    /// Δte at xn+1 per element.
    time_steps: Vec<f64>,
    /// ΔEhg per element.
    hourglass_energy: Vec<f64>,
    /// Whether an integration point of the element lies past its hardening table.
    beyond_table: Vec<bool>,
    /// Each element's failure in the last pass, if it failed.
    failures: Vec<Option<ElementError>>,
}

impl StepOutputs {
    /// The outputs of a mesh of `n_elements` elements, zero until the first [`step`].
    pub fn new(n_elements: usize) -> Self {
        Self {
            forces: vec![[0.0; 6]; 4 * n_elements],
            time_steps: vec![0.0; n_elements],
            hourglass_energy: vec![0.0; n_elements],
            beyond_table: vec![false; n_elements],
            failures: vec![None; n_elements],
        }
    }

    /// The number of elements.
    pub fn len(&self) -> usize {
        self.time_steps.len()
    }

    /// True if there are no elements.
    pub fn is_empty(&self) -> bool {
        self.time_steps.is_empty()
    }

    /// The internal nodal forces and moments at xn+1 in global axes, [fx, fy, fz, mx, my, mz]
    /// in N and N·mm: slot 4e + I holds element e's node I (0 to 3, in the element's order),
    /// the slot numbering of `formsim_core::par::gather` with the elements' nodes as the slot
    /// nodes. They include the hourglass forces. The equation of motion is
    /// M a = fext − fint. A failed element's slots are 0.
    pub fn forces(&self) -> &[[f64; 6]] {
        &self.forces
    }

    /// Each element's time step Δte = Ls/c at xn+1, in s: the value
    /// [`time_steps`](crate::time_steps) gives at xn+1, bit for bit.
    pub fn time_steps(&self) -> &[f64] {
        &self.time_steps
    }

    /// Each element's hourglass energy of the step, ΔEhg = Δt Σ Q̄ q̇ over the five modes with
    /// Q̄ = (Qn + Qn+1)/2, in N·mm (shell.md, "Hourglass control"). 0 for a failed element.
    pub fn hourglass_energy(&self) -> &[f64] {
        &self.hourglass_energy
    }

    /// Whether the update of an integration point of the element reported `beyond_table`:
    /// its ε̄p lies past the last point of a hardening table, where M1 continues the last
    /// segment. The time loop writes one warning per run (material.md, "Hardening"). False
    /// for a failed element.
    pub fn beyond_table(&self) -> &[bool] {
        &self.beyond_table
    }
}

/// One step for every element, in parallel over elements (shell.md, "Which configuration";
/// explicit.md, "Central differences", step 5). For each element:
///
/// 1. **Validity** at xn+1: the frame exists ([`ElementError::Degenerate`]) and every corner
///    Jacobian is positive ([`ElementError::InvalidCorner`]).
/// 2. **Rates** at the midpoint configuration xn+1/2 = (xn + xn+1)/2, so that a rigid
///    rotation gives no strain: the frame, which must exist there too
///    ([`ElementError::Degenerate`]), A, B, τ and zw there, the velocities in its frame, the
///    [`StrainRates`](crate::StrainRates) and the hourglass rates.
/// 3. **Layers:** at each Gauss point, Δεk = Δt (Dᵐ + ẑk κ̇) with ẑk = ζk tn/2, and the
///    material update ([`VonMises::update`]).
/// 4. **Transverse shear**, elastic: σ31 += G Δt γ̇31 and σ23 += G Δt γ̇23.
/// 5. **Thickness:** tn+1 = tn exp(½ Σk wk Δε33,k).
/// 6. **Hourglass:** Q += Δt C q̇ with the [`HourglassConstants`] of the midpoint geometry
///    and tn; ΔEhg = Δt Σ Q̄ q̇.
/// 7. **Forces** at xn+1: the [`resultants`] with tn+1, the [`internal_forces`] and the
///    [`hourglass_forces`] with A, B, τ and zw at xn+1, turned to global axes by the frame
///    at xn+1.
/// 8. **Time step** Δte = Ls/c at xn+1.
///
/// Each element reads its nodes from `kinematics` and its state from `states`, and writes
/// only its own state, its four force slots and its entries of `outputs`. Nothing is
/// accumulated across elements, so every output is bit-identical for any number of threads
/// (ADR-0005). The pass allocates nothing.
///
/// A failed element keeps the state it had, gets zero forces and zero hourglass energy, and
/// its Δte is still computed; the other elements step as usual.
///
/// The density and Δt must be finite and positive, and the states must come from
/// [`ElementStates::new`] or from passes that returned `Ok`. The pass does not check them:
/// the caller validates the project's values once, before the first step. With other values
/// the outputs mean nothing; a density of 0 or below, for example, gives a Δte of 0 or NaN
/// without an error.
///
/// # Errors
///
/// The failure of the lowest failing element, so that the report does not depend on the
/// number of threads. Within an element the checks run in this order, and the first that
/// fails is reported:
///
/// 1. [`ElementError::Degenerate`] if xn+1 gives no frame;
/// 2. [`ElementError::InvalidCorner`] for the first corner, counted from 0, whose Jacobian at
///    xn+1 is <= 0 or not finite;
/// 3. [`ElementError::Degenerate`] if xn+1/2 gives no frame;
/// 4. [`ElementError::Material`] for the first failing integration point, counted from the
///    bottom.
///
/// After an error the states mix two times: the elements that stepped hold their state at
/// tn+1, the failed ones theirs at tn. Neither write them to the results nor step them again.
///
/// # Panics
///
/// Before the loop, if the arrays of `kinematics` differ in length, an element names a node
/// that is not below that length, `states` or `outputs` do not have one entry per element,
/// `states` has another NIP than `params`, or there are more than 2³² elements.
pub fn step(
    elements: &[[NodeId; 4]],
    kinematics: &Kinematics<'_>,
    material: &VonMises,
    density: f64,
    params: &ShellParams,
    states: &mut ElementStates,
    outputs: &mut StepOutputs,
) -> Result<(), ElementError> {
    let n_nodes = kinematics.x_n.len();
    for (name, len) in [
        ("x_next", kinematics.x_next.len()),
        ("velocity", kinematics.velocity.len()),
        ("angular_velocity", kinematics.angular_velocity.len()),
    ] {
        assert_eq!(len, n_nodes, "step: {name} has {len} nodes, x_n {n_nodes}");
    }
    check_nodes(elements, n_nodes);
    let n = elements.len();
    assert_eq!(
        states.len(),
        n,
        "step: states for {} elements",
        states.len()
    );
    assert_eq!(
        outputs.len(),
        n,
        "step: outputs for {} elements",
        outputs.len()
    );
    assert_eq!(
        states.nip(),
        params.nip(),
        "step: states with NIP {} for parameters with NIP {}",
        states.nip(),
        params.nip()
    );
    if let Some(last) = n.checked_sub(1) {
        assert!(
            u32::try_from(last).is_ok(),
            "step: {n} elements do not fit in an ElemId"
        );
    }

    let constants = PassConstants {
        dt: kinematics.dt,
        shear_modulus: material.elastic.shear_modulus(),
        wave_speed: wave_speed(&material.elastic, density),
        params: *params,
    };
    let nip = params.nip();
    let StateParts {
        thickness,
        points,
        transverse_shear,
        hourglass,
    } = states.parts_mut();
    (
        elements.par_iter(),
        thickness.par_iter_mut(),
        points.par_chunks_mut(nip),
        transverse_shear.par_iter_mut(),
        hourglass.par_iter_mut(),
        outputs.forces.par_chunks_mut(4),
        outputs.time_steps.par_iter_mut(),
        outputs.hourglass_energy.par_iter_mut(),
        outputs.beyond_table.par_iter_mut(),
        outputs.failures.par_iter_mut(),
    )
        .into_par_iter()
        .enumerate()
        .for_each(
            |(e, (element, t, p, shear, q, forces, time_step, energy, beyond, failure))| {
                let gather = |nodal: &[Vec3]| element.map(|node| nodal[node.index()]);
                let motion = Motion {
                    x_n: gather(kinematics.x_n),
                    x_next: gather(kinematics.x_next),
                    velocity: gather(kinematics.velocity),
                    angular_velocity: gather(kinematics.angular_velocity),
                };
                *time_step = characteristic_length(&motion.x_next) / constants.wave_speed;
                let state = ElementState {
                    thickness: t,
                    points: p,
                    transverse_shear: shear,
                    hourglass: q,
                };
                match element_step(&motion, &constants, material, state) {
                    Ok(output) => {
                        forces.copy_from_slice(&output.forces);
                        *energy = output.hourglass_energy;
                        *beyond = output.beyond_table;
                        *failure = None;
                    }
                    Err(cause) => {
                        forces.fill([0.0; 6]);
                        *energy = 0.0;
                        *beyond = false;
                        // The check above makes every element index fit in a u32.
                        *failure = Some(cause.at(ElemId(e as u32)));
                    }
                }
            },
        );

    match outputs.failures.iter().find_map(Option::as_ref) {
        Some(error) => Err(error.clone()),
        None => Ok(()),
    }
}

/// Panics if an element names a node that is not below `n_nodes`.
pub(crate) fn check_nodes(elements: &[[NodeId; 4]], n_nodes: usize) {
    for (e, element) in elements.iter().enumerate() {
        if let Some(node) = element.iter().find(|node| node.index() >= n_nodes) {
            panic!(
                "element {e} names node {}, but there are {n_nodes} nodes",
                node.0
            );
        }
    }
}

/// What every element of a pass shares.
struct PassConstants {
    /// Δtn+1/2.
    dt: f64,
    /// G of the transverse shear.
    shear_modulus: f64,
    /// c of the time step.
    wave_speed: f64,
    /// NIP, the rule and the hourglass coefficients.
    params: ShellParams,
}

/// One element's nodal kinematics, gathered from the mesh.
struct Motion {
    x_n: [Vec3; 4],
    x_next: [Vec3; 4],
    velocity: [Vec3; 4],
    angular_velocity: [Vec3; 4],
}

/// One element's state, borrowed from [`ElementStates`].
struct ElementState<'a> {
    thickness: &'a mut f64,
    points: &'a mut [PointState],
    transverse_shear: &'a mut [f64; 2],
    hourglass: &'a mut [f64; 5],
}

/// What one element's step gives besides its new state.
struct ElementOutput {
    /// Global nodal forces and moments at xn+1.
    forces: NodalForces,
    /// ΔEhg.
    hourglass_energy: f64,
    /// An integration point lies past its hardening table.
    beyond_table: bool,
}

/// Why one element's step failed; [`Failure::at`] adds the element.
enum Failure {
    Degenerate,
    InvalidCorner { corner: usize, jacobian: f64 },
    Material { point: usize, error: MaterialError },
}

impl Failure {
    fn at(self, element: ElemId) -> ElementError {
        match self {
            Self::Degenerate => ElementError::Degenerate { element },
            Self::InvalidCorner { corner, jacobian } => ElementError::InvalidCorner {
                element,
                corner,
                jacobian,
            },
            Self::Material { point, error } => ElementError::Material {
                element,
                point,
                error,
            },
        }
    }
}

/// One element's step, as [`step`] describes it. The state changes only on success.
fn element_step(
    motion: &Motion,
    c: &PassConstants,
    material: &VonMises,
    state: ElementState<'_>,
) -> Result<ElementOutput, Failure> {
    // 1. Validity at xn+1.
    let end = Geometry::new(&motion.x_next).ok_or(Failure::Degenerate)?;
    if let Some((corner, jacobian)) = end
        .corner_jacobians()
        .into_iter()
        .enumerate()
        // A NaN or an infinite corner Jacobian fails too.
        .find(|&(_, jacobian)| jacobian <= 0.0 || !jacobian.is_finite())
    {
        return Err(Failure::InvalidCorner { corner, jacobian });
    }

    // 2. Rates at the midpoint configuration.
    let x_mid: [Vec3; 4] = std::array::from_fn(|i| (motion.x_n[i] + motion.x_next[i]) * 0.5);
    let mid = Geometry::new(&x_mid).ok_or(Failure::Degenerate)?;
    let v = motion.velocity.map(|a| mid.to_local(&a));
    let omega = motion.angular_velocity.map(|a| mid.to_local(&a));
    let rates = strain_rates(&mid, &v, &omega);
    let q_dot = hourglass_rates(&mid, &v, &omega);
    let dt = c.dt;
    let t_n = *state.thickness;
    let rule = c.params.rule();
    let nip = rule.len();

    // 3. Layers, with the heights from tn; the new states are kept until the end.
    let mut updated = [PointState::default(); MAX_NIP];
    let mut d_eps33 = 0.0;
    let mut beyond_table = false;
    let half_t = 0.5 * t_n;
    let layers = state.points.iter().zip(rule.points()).zip(rule.weights());
    for (k, ((point, &zeta), &weight)) in layers.enumerate() {
        let z = zeta * half_t;
        let d_eps = Strain2 {
            e11: dt * (rates.membrane.e11 + z * rates.curvature.e11),
            e22: dt * (rates.membrane.e22 + z * rates.curvature.e22),
            g12: dt * (rates.membrane.g12 + z * rates.curvature.g12),
        };
        let update = material
            .update(point, &d_eps)
            .map_err(|error| Failure::Material { point: k, error })?;
        updated[k] = update.state;
        d_eps33 += weight * update.d_eps33;
        beyond_table |= update.beyond_table;
    }

    // 4. Transverse shear, elastic, without κ.
    let g = c.shear_modulus;
    let shear = [
        state.transverse_shear[0] + g * dt * rates.transverse_shear[0],
        state.transverse_shear[1] + g * dt * rates.transverse_shear[1],
    ];

    // 5. Thickness from the Gauss mean of Δε33.
    let t_next = t_n * (0.5 * d_eps33).exp();

    // 6. Hourglass resultants, with the constants of the midpoint geometry and tn.
    let factors = HourglassConstants::new(&mid, t_n, &material.elastic, &c.params).per_mode();
    let mut q = *state.hourglass;
    let mut energy = 0.0;
    for mode in 0..5 {
        let before = q[mode];
        q[mode] += dt * factors[mode] * q_dot[mode];
        energy += 0.5 * (before + q[mode]) * q_dot[mode];
    }

    // 7. Forces at xn+1 with tn+1, in global axes.
    let r = resultants(&updated[..nip], shear, t_next, rule);
    let internal = internal_forces(&end, &r);
    let stabilizing = hourglass_forces(&end, &q);
    let forces = std::array::from_fn(|i| {
        let (a, b) = (internal[i], stabilizing[i]);
        let force = end.to_global(&Vec3::new(a[0] + b[0], a[1] + b[1], a[2] + b[2]));
        let moment = end.to_global(&Vec3::new(a[3] + b[3], a[4] + b[4], a[5] + b[5]));
        [force.x, force.y, force.z, moment.x, moment.y, moment.z]
    });

    // The step succeeded: commit the new state.
    state.points.copy_from_slice(&updated[..nip]);
    *state.thickness = t_next;
    *state.transverse_shear = shear;
    *state.hourglass = q;
    Ok(ElementOutput {
        forces,
        hourglass_energy: dt * energy,
        beyond_table,
    })
}
