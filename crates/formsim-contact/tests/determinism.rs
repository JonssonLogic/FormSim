//! Determinism of the contact pass (FS-112, criterion 9; ADR-0005).

mod common;

use common::{at_rest, node, plate, random_direction, run, sphere, tool_id};
use formsim_core::math::Vec3;
use formsim_core::testing::{SplitMix64, check_thread_counts};

/// Criterion 9: a pass of 10 000 random nodes (SplitMix64, seed 1) against a sphere of radius
/// 10 and a plane below it gives bit-identical node forces and tool totals in pools of 1, 2,
/// 3, 7 and 16 threads. The nodes lie between 10 and 10.6 from the sphere's centre, so none
/// crosses a tool; the test checks that many touch the sphere and some the plane.
#[test]
#[ignore = "FS-112"]
fn the_pass_is_bit_identical_for_any_thread_count() {
    let ball = sphere(Vec3::zeros(), 10.0, 16, 32);
    let floor = plate(-15.0, -15.0, 30.0, 6, -10.7, true);
    let tools = [at_rest(&ball), at_rest(&floor)];
    let mut rng = SplitMix64::new(1);
    let n = 10_000;
    let nodes: Vec<Vec3> = (0..n)
        .map(|_| random_direction(&mut rng) * rng.uniform(10.0, 10.6))
        .collect();
    let masses: Vec<f64> = (0..n).map(|_| rng.uniform(0.5e-8, 2e-8)).collect();

    check_thread_counts(|| {
        let forces = run(&nodes, &masses, &tools).expect("no crossing");
        forces
            .node_forces()
            .iter()
            .chain(forces.tool_forces())
            .flat_map(|f| [f.x, f.y, f.z])
            .collect()
    })
    .expect("bit-identical for 1, 2, 3, 7 and 16 threads");

    let forces = run(&nodes, &masses, &tools).expect("no crossing");
    let touching = |t: usize| {
        (0..n)
            .filter(|&a| forces.force(node(a), tool_id(t)) != Vec3::zeros())
            .count()
    };
    let (on_ball, on_floor) = (touching(0), touching(1));
    assert!(
        on_ball > 1000 && on_floor > 10,
        "{on_ball} nodes touch the sphere and {on_floor} the plane"
    );
}
