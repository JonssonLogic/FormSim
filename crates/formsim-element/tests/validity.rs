//! Acceptance tests of the element validity and of the failure report (FS-105, criterion 12;
//! shell.md, "Element validity"; ARCHITECTURE.md, "Error handling"), and of the contract of
//! `step` on failures, on an empty mesh and on a NIP mismatch.

mod common;

use common::{E, H, NU, RHO, assert_rel, elastic_material, params};
use formsim_core::id::{ElemId, NodeId};
use formsim_core::math::Vec3;
use formsim_element::{
    ElementError, ElementStates, Kinematics, ShellParams, StepOutputs, lumped_mass, step,
    time_steps,
};
use formsim_material::MaterialError;

const N_ELEMENTS: usize = 40;
const NIP: usize = 5;
/// Δt of every pass, in s.
const DT: f64 = 1e-6;
/// The tolerance of a corner Jacobian: the moved nodes (x0 + 0.3, x0 + 0.2, x0 + 0.8) and the
/// centroids are not exact in binary, so JI carries a few ulp of the strip's x0 <= 78 mm, about
/// 1e-14 of J.
const J_RTOL: f64 = 1e-12;

/// N_ELEMENTS separate unit squares along x, element e with the nodes 4e to 4e + 3.
fn strip() -> (Vec<Vec3>, Vec<[NodeId; 4]>) {
    let mut nodes = Vec::new();
    for e in 0..N_ELEMENTS {
        let x = 2.0 * e as f64;
        nodes.extend([
            Vec3::new(x, 0.0, 0.0),
            Vec3::new(x + 1.0, 0.0, 0.0),
            Vec3::new(x + 1.0, 1.0, 0.0),
            Vec3::new(x, 1.0, 0.0),
        ]);
    }
    let elements = (0..N_ELEMENTS)
        .map(|e| std::array::from_fn(|i| NodeId((4 * e + i) as u32)))
        .collect();
    (nodes, elements)
}

/// Moves node 3 (index 2) of element `e` to (x0 + 0.3, 0.3): non-convex, with the corner
/// Jacobian J3 = −0.4 by shell.md's formula.
fn make_non_convex(x: &mut [Vec3], e: usize) {
    let x0 = 2.0 * e as f64;
    x[4 * e + 2] = Vec3::new(x0 + 0.3, 0.3, 0.0);
}

/// Moves node 3 (index 2) of element `e` to (x0 − 0.5, −0.5), past node 1: inverted, with
/// ê3 = −Z from the diagonals and the corner Jacobian J1 = −1.
fn make_inverted(x: &mut [Vec3], e: usize) {
    let x0 = 2.0 * e as f64;
    x[4 * e + 2] = Vec3::new(x0 - 0.5, -0.5, 0.0);
}

/// Moves node 3 (index 2) of element `e` to (x0 + 0.5, 0.5), on the segment from node 2 to
/// node 4: J3 = 0. Every local coordinate is a multiple of 1/8, so J3 is exactly 0.0.
fn make_flat_corner(x: &mut [Vec3], e: usize) {
    let x0 = 2.0 * e as f64;
    x[4 * e + 2] = Vec3::new(x0 + 0.5, 0.5, 0.0);
}

/// Moves nodes 3 and 4 (indices 2 and 3) of element `e` to (x0 + 0.2, 1) and (x0 + 0.8, 1):
/// a bow-tie, with ê3 = +Z, J1 = J2 = 1 and J3 = J4 = −0.6.
fn make_bow_tie(x: &mut [Vec3], e: usize) {
    let x0 = 2.0 * e as f64;
    x[4 * e + 2] = Vec3::new(x0 + 0.2, 1.0, 0.0);
    x[4 * e + 3] = Vec3::new(x0 + 0.8, 1.0, 0.0);
}

/// Puts a NaN into σ22 at points 1 and 3 of element 11, so that its material update fails at
/// point 1, the lower of the two.
fn poison(states: &mut ElementStates) {
    for point in [1, 3] {
        states.points_mut()[11 * NIP + point].stress.s22 = f64::NAN;
    }
}

/// Element `e`'s state as bits: t, then σ11, σ22, σ12 and ε̄p at each point, σ23 and σ31,
/// and Q. Bits, so that the NaN of a poisoned point compares equal to itself.
fn state_bits(states: &ElementStates, e: usize) -> Vec<u64> {
    let mut bits = vec![states.thickness()[e].to_bits()];
    for point in states.element_points(e) {
        let s = point.stress;
        bits.extend([s.s11, s.s22, s.s12, point.eps_p].map(f64::to_bits));
    }
    bits.extend(states.transverse_shear()[e].map(f64::to_bits));
    bits.extend(states.hourglass()[e].map(f64::to_bits));
    bits
}

/// The strip's elements, with states and outputs that persist from one pass to the next.
struct Strip {
    elements: Vec<[NodeId; 4]>,
    params: ShellParams,
    states: ElementStates,
    outputs: StepOutputs,
}

impl Strip {
    fn new() -> Self {
        let (_, elements) = strip();
        let params = params(NIP);
        Self {
            elements,
            states: ElementStates::new(N_ELEMENTS, &params, 1.0),
            outputs: StepOutputs::new(N_ELEMENTS),
            params,
        }
    }

    /// One pass from `x_n` to `x_next` in a pool of `threads` threads, elastic, with the
    /// velocities (x_{n+1} − x_n)/Δt plus a uniform stretch rate of 10/s and a w-mode
    /// hourglass velocity of 10 h mm/s, so that every element that steps gets forces and
    /// hourglass energy.
    fn pass(&mut self, x_n: &[Vec3], x_next: &[Vec3], threads: usize) -> Result<(), ElementError> {
        let v: Vec<Vec3> = x_n
            .iter()
            .zip(x_next)
            .enumerate()
            .map(|(i, (a, b))| (b - a) / DT + Vec3::new(10.0 * a.x, 0.0, 10.0 * H[i % 4]))
            .collect();
        let omega = vec![Vec3::zeros(); x_n.len()];
        let kinematics = Kinematics {
            x_n,
            x_next,
            velocity: &v,
            angular_velocity: &omega,
            dt: DT,
        };
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .expect("a thread pool");
        pool.install(|| {
            step(
                &self.elements,
                &kinematics,
                &elastic_material(E, NU),
                RHO,
                &self.params,
                &mut self.states,
                &mut self.outputs,
            )
        })
    }
}

struct Run {
    result: Result<(), ElementError>,
    states: ElementStates,
    outputs: StepOutputs,
}

/// One pass of a new strip from the unit squares to `x_next`, in a pool of `threads` threads;
/// `prepare` may change the states first.
fn run(x_next: &[Vec3], threads: usize, prepare: impl Fn(&mut ElementStates)) -> Run {
    let (x_n, _) = strip();
    let mut mesh = Strip::new();
    prepare(&mut mesh.states);
    let result = mesh.pass(&x_n, x_next, threads);
    Run {
        result,
        states: mesh.states,
        outputs: mesh.outputs,
    }
}

/// Criterion 12: a non-convex element and an inverted element at x_{n+1} fail with their
/// corner Jacobians, and the mesh pass reports the lowest failing element whatever the
/// number of threads.
#[test]
fn invalid_elements_fail_and_the_lowest_is_reported() {
    let (x, _) = strip();
    let mut both = x.clone();
    make_non_convex(&mut both, 17);
    make_inverted(&mut both, 29);
    let mut inverted = x.clone();
    make_inverted(&mut inverted, 29);
    for threads in [1, 16] {
        match run(&both, threads, |_| {}).result {
            Err(ElementError::InvalidCorner {
                element,
                corner,
                jacobian,
            }) => {
                assert_eq!(element, ElemId(17), "{threads} threads: the lowest");
                assert_eq!(corner, 2, "{threads} threads: node 3's corner");
                assert_rel(jacobian, -0.4, J_RTOL, "J3 of the non-convex element");
            }
            other => panic!("{threads} threads: {other:?}"),
        }
        match run(&inverted, threads, |_| {}).result {
            Err(ElementError::InvalidCorner {
                element,
                corner,
                jacobian,
            }) => {
                assert_eq!(
                    element,
                    ElemId(29),
                    "{threads} threads: the inverted element"
                );
                assert_eq!(corner, 0, "{threads} threads: node 1's corner");
                assert_rel(jacobian, -1.0, J_RTOL, "J1 of the inverted element");
            }
            other => panic!("{threads} threads: {other:?}"),
        }
    }
}

/// Criterion 12 at its edge: a corner Jacobian of exactly 0 fails too (shell.md: JI <= 0).
#[test]
fn a_corner_jacobian_of_zero_fails() {
    let (mut x, _) = strip();
    make_flat_corner(&mut x, 23);
    match run(&x, 4, |_| {}).result {
        Err(ElementError::InvalidCorner {
            element,
            corner,
            jacobian,
        }) => {
            assert_eq!(element, ElemId(23));
            assert_eq!(corner, 2, "node 3's corner");
            assert_eq!(jacobian, 0.0, "J3");
        }
        other => panic!("{other:?}"),
    }
}

/// The report names the first failing corner, counted from 0: in the bow-tie both J3 and J4
/// are −0.6, and node 3's corner is reported.
#[test]
fn a_bow_tie_reports_its_first_failing_corner() {
    let (mut x, _) = strip();
    make_bow_tie(&mut x, 13);
    match run(&x, 4, |_| {}).result {
        Err(ElementError::InvalidCorner {
            element,
            corner,
            jacobian,
        }) => {
            assert_eq!(element, ElemId(13));
            assert_eq!(corner, 2, "node 3's corner, the first of the two");
            assert_rel(jacobian, -0.6, J_RTOL, "J3 of the bow-tie");
        }
        other => panic!("{other:?}"),
    }
}

/// An element whose nodes collapse onto a line has no frame: it fails as degenerate.
#[test]
fn collapsed_element_fails() {
    let (mut x, _) = strip();
    for i in 0..4 {
        x[4 * 5 + i].y = 0.0;
    }
    match run(&x, 4, |_| {}).result {
        Err(ElementError::Degenerate { element }) => assert_eq!(element, ElemId(5)),
        other => panic!("{other:?}"),
    }
}

/// An element valid at x_{n+1} whose midpoint configuration has no frame fails as
/// degenerate: x_n = (0, 0), (1, 0), (1, −1), (0, −1) and x_{n+1} the unit square put the
/// midpoint's nodes on y = 0, where the diagonals are parallel.
#[test]
fn an_element_without_a_frame_at_the_midpoint_fails() {
    let (x_next, _) = strip();
    let mut x_n = x_next.clone();
    let e = 7;
    let x0 = 2.0 * e as f64;
    x_n[4 * e + 2] = Vec3::new(x0 + 1.0, -1.0, 0.0);
    x_n[4 * e + 3] = Vec3::new(x0, -1.0, 0.0);
    let mut mesh = Strip::new();
    match mesh.pass(&x_n, &x_next, 4) {
        Err(ElementError::Degenerate { element }) => assert_eq!(element, ElemId(7)),
        other => panic!("{other:?}"),
    }
}

/// Criterion 12: a material error is reported with its element and its first failing
/// integration point, counted from the bottom, and a lower failing element wins over a higher
/// one, whatever the kind of failure.
#[test]
fn material_error_names_element_and_point() {
    let (x, _) = strip();
    let mut x_next = x.clone();
    make_inverted(&mut x_next, 20);
    for threads in [1, 16] {
        match run(&x_next, threads, poison).result {
            Err(ElementError::Material {
                element,
                point,
                error: MaterialError::NotFinite { state, .. },
            }) => {
                assert_eq!(element, ElemId(11), "{threads} threads: the element");
                assert_eq!(point, 1, "{threads} threads: the lower of the two points");
                assert!(state.stress.s22.is_nan(), "the input state is reported");
            }
            other => panic!("{threads} threads: {other:?}"),
        }
    }
}

/// A reporter that walks the chain of causes (`Error::source`, as tracing and anyhow's `{:#}`
/// do) prints the material's message once.
#[test]
fn the_material_error_appears_once_in_the_chain_of_causes() {
    let (x, _) = strip();
    let error = run(&x, 1, poison).result.expect_err("element 11 fails");
    let ElementError::Material { error: cause, .. } = &error else {
        panic!("{error:?}");
    };
    let chain: Vec<String> =
        std::iter::successors(Some(&error as &dyn std::error::Error), |e| e.source())
            .map(ToString::to_string)
            .collect();
    let text = chain.join(": ");
    assert_eq!(text.matches(&cause.to_string()).count(), 1, "{text}");
}

/// The failure path of `step` on outputs that an earlier pass wrote: a failed element keeps
/// its state, gets zero slots and zero ΔEhg, and still gets the Δte of x_{n+1}, while the
/// other elements step; the next valid pass on the same outputs returns Ok.
#[test]
fn failed_elements_keep_their_state_and_the_next_valid_pass_clears_them() {
    let (x, elements) = strip();
    let mut x_next = x.clone();
    make_inverted(&mut x_next, 20);
    let mut expected_time_steps = vec![0.0; N_ELEMENTS];
    time_steps(
        &x_next,
        &elements,
        &elastic_material(E, NU).elastic,
        RHO,
        &mut expected_time_steps,
    );
    for threads in [1, 16] {
        let mut mesh = Strip::new();
        mesh.pass(&x, &x, threads).expect("a valid pass");
        for e in [11, 20] {
            let slots = &mesh.outputs.forces()[4 * e..4 * e + 4];
            assert!(
                slots.iter().flatten().any(|f| *f != 0.0),
                "element {e}: the valid pass writes forces"
            );
            assert!(
                mesh.outputs.hourglass_energy()[e] > 0.0,
                "element {e}: the valid pass writes ΔEhg"
            );
        }
        let healthy = mesh.states.clone();
        poison(&mut mesh.states);
        let before = mesh.states.clone();

        let error = mesh.pass(&x, &x_next, threads).expect_err("11 and 20 fail");
        assert!(
            matches!(error, ElementError::Material { element, .. } if element == ElemId(11)),
            "{threads} threads: {error:?}"
        );
        for e in [11, 20] {
            let what = format!("{threads} threads, element {e}");
            assert_eq!(
                state_bits(&mesh.states, e),
                state_bits(&before, e),
                "{what}: keeps its state"
            );
            for slot in &mesh.outputs.forces()[4 * e..4 * e + 4] {
                assert_eq!(*slot, [0.0; 6], "{what}: no forces");
            }
            assert_eq!(mesh.outputs.hourglass_energy()[e], 0.0, "{what}: no ΔEhg");
            assert_eq!(
                mesh.outputs.time_steps()[e].to_bits(),
                expected_time_steps[e].to_bits(),
                "{what}: Δte at x_(n+1)"
            );
        }
        for e in [10, 21] {
            assert_ne!(
                state_bits(&mesh.states, e),
                state_bits(&before, e),
                "{threads} threads: element {e} steps"
            );
        }

        // Element 11 mended, the next valid pass clears the failures of the last one.
        mesh.states.points_mut()[11 * NIP..12 * NIP].copy_from_slice(healthy.element_points(11));
        mesh.pass(&x, &x, threads)
            .unwrap_or_else(|error| panic!("{threads} threads: {error:?} is stale"));
    }
}

/// Without failures the pass returns Ok and every element steps.
#[test]
fn valid_strip_steps() {
    let (x, _) = strip();
    let run = run(&x, 3, |_| {});
    run.result.expect("no element fails");
    for e in 0..N_ELEMENTS {
        assert!(run.states.points()[e * NIP].stress.s11 > 0.0, "element {e}");
        assert!(run.outputs.time_steps()[e] > 0.0, "element {e}: Δte");
    }
}

/// The checklist's empty input: a mesh without elements steps, with or without nodes, and
/// gives no time steps and no mass.
#[test]
fn a_mesh_without_elements_steps() {
    let material = elastic_material(E, NU);
    let p = params(NIP);
    let no_elements: [[NodeId; 4]; 0] = [];
    let (nodes, _) = strip();
    for x in [&nodes[..], &[]] {
        let zeros = vec![Vec3::zeros(); x.len()];
        let kinematics = Kinematics {
            x_n: x,
            x_next: x,
            velocity: &zeros,
            angular_velocity: &zeros,
            dt: DT,
        };
        let mut states = ElementStates::new(0, &p, 1.0);
        let mut outputs = StepOutputs::new(0);
        step(
            &no_elements,
            &kinematics,
            &material,
            RHO,
            &p,
            &mut states,
            &mut outputs,
        )
        .expect("no element fails");
        assert!(outputs.is_empty() && outputs.forces().is_empty());

        let mut none: [f64; 0] = [];
        time_steps(x, &no_elements, &material.elastic, RHO, &mut none);
        let (mass, inertia) = lumped_mass(x, &no_elements, RHO, 1.0);
        assert_eq!(mass, vec![0.0; x.len()], "no mass");
        assert_eq!(inertia, vec![0.0; x.len()], "no rotary inertia");
    }
}

/// `step`'s contract (# Panics): states made for another NIP than the parameters' panic before
/// the loop, where the parallel zip would otherwise pair elements with the wrong points.
#[test]
#[should_panic(expected = "step: states with NIP 5 for parameters with NIP 7")]
fn states_for_another_nip_panic() {
    let (x, elements) = strip();
    let zeros = vec![Vec3::zeros(); x.len()];
    let kinematics = Kinematics {
        x_n: &x,
        x_next: &x,
        velocity: &zeros,
        angular_velocity: &zeros,
        dt: DT,
    };
    let mut states = ElementStates::new(N_ELEMENTS, &params(5), 1.0);
    let mut outputs = StepOutputs::new(N_ELEMENTS);
    let _ = step(
        &elements,
        &kinematics,
        &elastic_material(E, NU),
        RHO,
        &params(7),
        &mut states,
        &mut outputs,
    );
}
