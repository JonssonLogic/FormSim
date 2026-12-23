//! Acceptance tests of the element validity and of the failure report (FS-105, criterion 12;
//! shell.md, "Element validity"; ARCHITECTURE.md, "Error handling").

mod common;

use common::{E, NU, assert_rel, elastic_material, params};
use formsim_core::id::{ElemId, NodeId};
use formsim_core::math::Vec3;
use formsim_element::{ElementError, ElementStates, Kinematics, StepOutputs, step};
use formsim_material::MaterialError;

const N_ELEMENTS: usize = 40;
const NIP: usize = 5;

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

struct Run {
    result: Result<(), ElementError>,
    states: ElementStates,
    outputs: StepOutputs,
}

/// One step from the strip to `x_next`, with a uniform stretch rate on top, in a pool of
/// `threads` threads; `prepare` may change the states first.
fn run(x_next: &[Vec3], threads: usize, prepare: impl Fn(&mut ElementStates)) -> Run {
    let (x_n, elements) = strip();
    let dt = 1e-6;
    let v: Vec<Vec3> = x_n
        .iter()
        .zip(x_next)
        .map(|(a, b)| (b - a) / dt + Vec3::new(10.0 * a.x, 0.0, 0.0))
        .collect();
    let omega = vec![Vec3::zeros(); x_n.len()];
    let p = params(NIP);
    let mut states = ElementStates::new(N_ELEMENTS, &p, 1.0);
    prepare(&mut states);
    let mut outputs = StepOutputs::new(N_ELEMENTS);
    let kinematics = Kinematics {
        x_n: &x_n,
        x_next,
        velocity: &v,
        angular_velocity: &omega,
        dt,
    };
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .expect("a thread pool");
    let result = pool.install(|| {
        step(
            &elements,
            &kinematics,
            &elastic_material(E, NU),
            7.85e-9,
            &p,
            &mut states,
            &mut outputs,
        )
    });
    Run {
        result,
        states,
        outputs,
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
                assert_rel(jacobian, -0.4, 1e-12, "J3 of the non-convex element");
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
                assert_rel(jacobian, -1.0, 1e-12, "J1 of the inverted element");
            }
            other => panic!("{threads} threads: {other:?}"),
        }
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

/// Criterion 12: a material error is reported with its element and integration point, and a
/// lower failing element wins over a higher one, whatever the kind of failure.
#[test]
fn material_error_names_element_and_point() {
    let (x, _) = strip();
    let mut x_next = x.clone();
    make_inverted(&mut x_next, 20);
    let poison = |states: &mut ElementStates| {
        states.points_mut()[11 * NIP + 3].stress.s22 = f64::NAN;
    };
    for threads in [1, 16] {
        let run = run(&x_next, threads, poison);
        match run.result {
            Err(ElementError::Material {
                element,
                point,
                source: MaterialError::NotFinite { state, .. },
            }) => {
                assert_eq!(element, ElemId(11), "{threads} threads: the element");
                assert_eq!(point, 3, "{threads} threads: the integration point");
                assert!(state.stress.s22.is_nan(), "the input state is reported");
            }
            other => panic!("{threads} threads: {other:?}"),
        }
        // The failing elements keep their states and contribute no forces; the others step.
        let stressed = |e: usize| run.states.points()[e * NIP].stress.s11;
        assert_eq!(run.states.points()[11 * NIP].stress.s11, 0.0);
        assert_eq!(stressed(20), 0.0, "the inverted element keeps its state");
        assert!(stressed(10) > 0.0, "element 10 is stretched");
        assert!(stressed(21) > 0.0, "element 21 is stretched");
        for e in [11, 20] {
            for slot in &run.outputs.forces()[4 * e..4 * e + 4] {
                assert_eq!(*slot, [0.0; 6], "element {e}: no forces");
            }
            assert_eq!(run.outputs.hourglass_energy()[e], 0.0);
        }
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
