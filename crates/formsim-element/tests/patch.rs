//! Acceptance tests on MacNeal and Harder's (1985) distorted five-element patch (FS-105,
//! criterion 8): a constant membrane strain and a constant curvature, each applied in one
//! step, give constant stresses and moments in every element, and the interior nodes of the
//! membrane patch are in equilibrium.

mod common;

use common::{assert_rel, elastic_material, params};
use formsim_core::id::NodeId;
use formsim_core::math::{Stress2, Vec3};
use formsim_core::par::{Adjacency, gather};
use formsim_element::{ElementStates, Geometry, Kinematics, StepOutputs, resultants, step};

/// The patch's elastic constants and thickness (MacNeal and Harder 1985).
const E_PATCH: f64 = 1e6;
const NU_PATCH: f64 = 0.25;
const T_PATCH: f64 = 0.001;
/// The task's scale of the applied fields, small enough that the step is linear.
const S: f64 = 1e-6;

/// The patch: the rectangle 0.24 × 0.12 with the interior nodes (0.04, 0.02), (0.18, 0.03),
/// (0.16, 0.08) and (0.08, 0.08), and five counterclockwise elements.
fn patch() -> (Vec<Vec3>, Vec<[NodeId; 4]>) {
    let nodes = [
        (0.0, 0.0),
        (0.24, 0.0),
        (0.24, 0.12),
        (0.0, 0.12),
        (0.04, 0.02),
        (0.18, 0.03),
        (0.16, 0.08),
        (0.08, 0.08),
    ]
    .map(|(x, y)| Vec3::new(x, y, 0.0))
    .to_vec();
    let elements = [
        [0, 1, 5, 4],
        [1, 2, 6, 5],
        [2, 3, 7, 6],
        [3, 0, 4, 7],
        [4, 5, 6, 7],
    ]
    .map(|e| e.map(NodeId))
    .to_vec();
    (nodes, elements)
}

const INTERIOR: std::ops::Range<usize> = 4..8;

/// Runs one step from the stress-free patch with the displacements `u` and the rotations
/// `theta` of the step, applied over Δt; returns the states, the outputs, x_{n+1} and the
/// elements.
fn one_step(
    u: impl Fn(&Vec3) -> Vec3,
    theta: impl Fn(&Vec3) -> Vec3,
    nip: usize,
) -> (ElementStates, StepOutputs, Vec<Vec3>, Vec<[NodeId; 4]>) {
    let (x0, elements) = patch();
    let dt = 1e-3;
    let x_next: Vec<Vec3> = x0.iter().map(|x| x + u(x)).collect();
    let v: Vec<Vec3> = x0.iter().map(|x| u(x) / dt).collect();
    let omega: Vec<Vec3> = x0.iter().map(|x| theta(x) / dt).collect();
    let p = params(nip);
    let mut states = ElementStates::new(elements.len(), &p, T_PATCH);
    let mut outputs = StepOutputs::new(elements.len());
    let kinematics = Kinematics {
        x_n: &x0,
        x_next: &x_next,
        velocity: &v,
        angular_velocity: &omega,
        dt,
    };
    step(
        &elements,
        &kinematics,
        &elastic_material(E_PATCH, NU_PATCH),
        7.85e-9,
        &p,
        &mut states,
        &mut outputs,
    )
    .expect("a valid step");
    (states, outputs, x_next, elements)
}

/// The angle of an element's ê1 from the global x axis at the nodes `x`.
fn frame_angle(x: &[Vec3], element: &[NodeId; 4]) -> f64 {
    let nodes = element.map(|n| x[n.index()]);
    let g = Geometry::new(&nodes).expect("not degenerate");
    let e1 = g.e1();
    e1.y.atan2(e1.x)
}

/// In global axes: the components of the element-frame tensor `local` in the frame whose
/// axis 1 lies at −θ from ê1, that is the global x axis.
fn to_global(local: &Stress2, angle: f64) -> Stress2 {
    local.rotated(-angle)
}

fn assert_tensor(actual: &Stress2, xx: f64, yy: f64, xy: f64, what: &str) {
    assert_rel(actual.s11, xx, 1e-6, &format!("{what}: xx"));
    assert_rel(actual.s22, yy, 1e-6, &format!("{what}: yy"));
    assert_rel(actual.s12, xy, 1e-6, &format!("{what}: xy"));
}

/// Criterion 8, membrane: u = s·1e-3 (x + y/2), v = s·1e-3 (y + x/2) gives σxx = σyy =
/// (4000/3) s and σxy = 400 s in every element, and no net force at the interior nodes.
#[test]
fn membrane_patch_test() {
    let c = S * 1e-3;
    for nip in [3, 7] {
        let (states, outputs, x_next, elements) = one_step(
            |x| Vec3::new(c * (x.x + x.y / 2.0), c * (x.y + x.x / 2.0), 0.0),
            |_| Vec3::zeros(),
            nip,
        );
        for (e, element) in elements.iter().enumerate() {
            let angle = frame_angle(&x_next, element);
            for k in 0..nip {
                let local = states.points()[e * nip + k].stress;
                assert_tensor(
                    &to_global(&local, angle),
                    4000.0 / 3.0 * S,
                    4000.0 / 3.0 * S,
                    400.0 * S,
                    &format!("NIP {nip}, element {e}, point {k}: σ"),
                );
            }
        }

        // Gather the element forces to the nodes; the interior nodes are in equilibrium.
        let slot_nodes: Vec<NodeId> = elements.iter().flatten().copied().collect();
        let adjacency = Adjacency::from_slot_nodes(8, &slot_nodes).expect("valid slots");
        let mut nodal = vec![[0.0; 6]; 8];
        gather(&adjacency, outputs.forces(), &mut nodal);
        let force = |n: usize| Vec3::new(nodal[n][0], nodal[n][1], nodal[n][2]);
        let largest = (0..8).map(|n| force(n).norm()).fold(0.0, f64::max);
        assert!(largest > 0.0, "the corners carry the stress");
        for n in INTERIOR {
            let net = force(n).norm();
            assert!(
                net <= 1e-9 * largest,
                "NIP {nip}: net force {net:e} at interior node {n}, largest {largest:e}"
            );
        }
    }
}

/// Criterion 8, bending: the Kirchhoff rotations θx = ∂w/∂y and θy = −∂w/∂x of
/// w = s·1e-3 (x² + xy + y²)/2 give mxx = myy = (1/9)e-6 s and mxy = (1/30)e-6 s in every
/// element, with shell.md's m̂ = −∫ ẑ σ dẑ.
#[test]
fn bending_patch_test() {
    let c = S * 1e-3;
    for nip in [3, 7] {
        let p = params(nip);
        let (states, _, x_next, elements) = one_step(
            |x| Vec3::new(0.0, 0.0, c * (x.x * x.x + x.x * x.y + x.y * x.y) / 2.0),
            |x| {
                Vec3::new(
                    c * (x.x + 2.0 * x.y) / 2.0,
                    -c * (2.0 * x.x + x.y) / 2.0,
                    0.0,
                )
            },
            nip,
        );
        for (e, element) in elements.iter().enumerate() {
            let r = resultants(
                &states.points()[e * nip..(e + 1) * nip],
                states.transverse_shear()[e],
                states.thickness()[e],
                p.rule(),
            );
            let angle = frame_angle(&x_next, element);
            assert_tensor(
                &to_global(&r.moment, angle),
                1e-6 * S / 9.0,
                1e-6 * S / 9.0,
                1e-6 * S / 30.0,
                &format!("NIP {nip}, element {e}: m"),
            );
        }
    }
}
