//! Acceptance tests of the clamped degrees of freedom (FS-106, criterion 5): they stay exactly
//! zero, bit for bit, in vn+1/2, an+1 and vn+1 at every step.

mod common;

use common::{clamps, elastic_material, plate, rectangle, setup};
use formsim_core::math::Vec3;
use formsim_explicit::{Clamp, Fixed, Motion, NodeVelocity, Solver, Stroke, Tool};

/// Steps of each run.
const STEPS: u64 = 300;

/// Whether every component is +0.0, bit for bit.
fn plus_zero(v: &Vec3) -> bool {
    v.x.to_bits() == 0 && v.y.to_bits() == 0 && v.z.to_bits() == 0
}

/// The start of node `i` of the plate: a velocity and an angular velocity, different at each
/// node.
fn start_of(i: usize) -> NodeVelocity {
    NodeVelocity {
        velocity: Vec3::new(10.0, -20.0, 300.0 + i as f64),
        angular_velocity: Vec3::new(-5.0 + i as f64, 7.0, 2.0),
    }
}

/// A 4 × 4 plate of 10 × 10 mm with its boundary nodes clamped by `fixed`, started with a
/// velocity and an angular velocity at every node, the clamped ones too, and pushed from below
/// by a flat tool that rises at 1000 mm/s from 0.01 mm under the blank's lower surface: the
/// clamped nodes get contact forces and internal forces, and their accelerations must still
/// be zero.
fn plate_solver(fixed: Fixed) -> (Solver, Vec<usize>) {
    let mesh = rectangle(0.0, 0.0, 10.0, 10.0, 2.5);
    let boundary = mesh.boundary_nodes();
    let start = (0..mesh.nodes.len()).map(start_of).collect();
    let mut s = setup(mesh, elastic_material(), 3, 1.0);
    s.clamps = clamps(&boundary, fixed);
    s.initial_velocities = Some(start);
    s.tools = vec![Tool {
        name: "lower".into(),
        mesh: plate(-5.0, -5.0, 20.0, 4, -0.51, true),
        motion: Motion::prescribed(
            Vec3::z(),
            Stroke::new(1.0, 1000.0, 0.0).expect("a valid stroke"),
        )
        .expect("a valid axis"),
    }];
    let clamped = boundary.iter().map(|n| n.index()).collect();
    (Solver::new(&s).expect("a valid setup"), clamped)
}

/// Runs the plate and checks the clamped degrees of freedom at every step; returns whether
/// a clamped node had a contact force, and whether a clamped node's rotation moved.
fn check_every_step(fixed: Fixed) -> (bool, bool) {
    let (mut solver, clamped) = plate_solver(fixed);
    let x0: Vec<Vec3> = solver.positions().to_vec();
    let rotations_clamped = fixed == Fixed::All;
    let (mut pushed, mut turned) = (false, false);
    // The start: clamped degrees of freedom at +0.0 whatever the start option gives them, the
    // others at the start option's values.
    for node in 0..x0.len() {
        let start = start_of(node);
        let (v0, omega0) = (solver.velocities()[node], solver.angular_velocities()[node]);
        if clamped.contains(&node) {
            assert!(plus_zero(&v0), "v0 at node {node}");
            assert!(
                plus_zero(&solver.accelerations()[node]),
                "a0 at node {node}"
            );
            if rotations_clamped {
                assert!(plus_zero(&omega0), "ω0 at node {node}");
            } else {
                assert_eq!(omega0, start.angular_velocity, "ω0 at node {node}");
            }
        } else {
            assert_eq!(v0, start.velocity, "v0 at node {node}");
            assert_eq!(omega0, start.angular_velocity, "ω0 at node {node}");
        }
    }
    for _ in 0..STEPS {
        solver.step().expect("the plate does not fail");
        let step = solver.steps();
        for &node in &clamped {
            let what = |name: &str| format!("{name} at clamped node {node} in step {step}");
            assert!(
                plus_zero(&solver.half_step_velocities()[node]),
                "{}",
                what("vn+1/2")
            );
            assert!(plus_zero(&solver.accelerations()[node]), "{}", what("an+1"));
            assert!(plus_zero(&solver.velocities()[node]), "{}", what("vn+1"));
            assert_eq!(solver.positions()[node], x0[node], "{}", what("x"));
            if rotations_clamped {
                assert!(
                    plus_zero(&solver.half_step_angular_velocities()[node]),
                    "{}",
                    what("ωn+1/2")
                );
                assert!(
                    plus_zero(&solver.angular_accelerations()[node]),
                    "{}",
                    what("ω̇n+1")
                );
                assert!(
                    plus_zero(&solver.angular_velocities()[node]),
                    "{}",
                    what("ωn+1")
                );
            }
            pushed |= solver.contact_forces()[node] != Vec3::zeros();
            turned |= solver.angular_velocities()[node] != Vec3::zeros();
        }
    }
    // The free nodes moved.
    assert!(
        solver
            .velocities()
            .iter()
            .enumerate()
            .any(|(n, v)| !clamped.contains(&n) && *v != Vec3::zeros())
    );
    (pushed, turned)
}

#[test]
fn clamped_translations_stay_zero_bit_for_bit() {
    let (pushed, turned) = check_every_step(Fixed::Translations);
    assert!(
        pushed,
        "the tool pushes a clamped node, so its acceleration is zeroed"
    );
    assert!(
        turned,
        "the rotations of a node with clamped translations stay free"
    );
}

#[test]
fn all_six_clamped_degrees_of_freedom_stay_zero_bit_for_bit() {
    let (pushed, turned) = check_every_step(Fixed::All);
    assert!(
        pushed,
        "the tool pushes a clamped node, so its acceleration is zeroed"
    );
    assert!(!turned);
}

#[test]
fn a_node_clamped_twice_has_the_union_of_its_clamps() {
    let mesh = rectangle(0.0, 0.0, 10.0, 10.0, 5.0);
    let node = mesh.boundary_nodes()[0];
    let start = vec![
        NodeVelocity {
            velocity: Vec3::new(1.0, 2.0, 3.0),
            angular_velocity: Vec3::new(4.0, -5.0, 6.0),
        };
        mesh.nodes.len()
    ];
    let mut s = setup(mesh, elastic_material(), 3, 1.0);
    s.clamps = vec![
        Clamp {
            node,
            fixed: Fixed::Translations,
        },
        Clamp {
            node,
            fixed: Fixed::All,
        },
        Clamp {
            node,
            fixed: Fixed::Translations,
        },
    ];
    s.initial_velocities = Some(start);
    let mut solver = Solver::new(&s).expect("a valid setup");
    assert!(plus_zero(&solver.velocities()[node.index()]));
    assert!(plus_zero(&solver.angular_velocities()[node.index()]));
    for _ in 0..20 {
        solver.step().expect("no failure");
        assert!(plus_zero(&solver.velocities()[node.index()]));
        assert!(plus_zero(&solver.angular_velocities()[node.index()]));
    }
}
