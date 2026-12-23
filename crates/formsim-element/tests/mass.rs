//! Acceptance tests of the lumped mass, the rotary inertia and the time step (FS-105,
//! criterion 11; shell.md, "Mass and rotary inertia" and "Time step").

mod common;

use common::{
    E, NU, ONE_ELEMENT, OneStep, RHO, assert_rel, elastic_material, params, reference_nodes,
};
use formsim_core::id::NodeId;
use formsim_core::math::Vec3;
use formsim_element::{
    ElementStates, Geometry, element_mass, hourglass_rates, lumped_mass, time_steps, wave_speed,
};
use formsim_material::Elastic;

/// The task's values for the reference element with ρ = 7.85e-9 t/mm³ and t0 = 1 mm,
/// computed by the orchestrator from shell.md's formulas.
const MASS: f64 = 2.272575e-8;
const ALPHA: f64 = 0.361875;
const INERTIA: f64 = 8.22388078125e-9;
const WAVE_SPEED: f64 = 5349080.223334549;
const TIME_STEP: f64 = 2.331176058335199e-7;

fn elastic() -> Elastic {
    Elastic::new(E, NU).expect("valid elastic constants")
}

/// Criterion 11: me, αe, Ie, c and Δte of the reference element.
#[test]
fn reference_element_mass_and_time_step() {
    let x = reference_nodes();
    let m = element_mass(&x, RHO, 1.0);
    assert_rel(m.mass, MASS, 1e-12, "me = ρ t0 A0");
    assert_rel(m.alpha, ALPHA, 1e-12, "αe = max(t0²/12, A0/8)");
    assert_rel(m.inertia, INERTIA, 1e-12, "Ie = αe me");
    assert_rel(wave_speed(&elastic(), RHO), WAVE_SPEED, 1e-12, "c");
    let mut out = [0.0];
    time_steps(&x, &ONE_ELEMENT, &elastic(), RHO, &mut out);
    assert_rel(out[0], TIME_STEP, 1e-12, "Δte");
}

/// The lumped mass gives a quarter of me and Ie to each node of the element, and a node
/// shared by elements the sum of their quarters.
#[test]
fn lumped_mass_gives_each_node_a_quarter() {
    let x = reference_nodes();
    let (mass, inertia) = lumped_mass(&x, &ONE_ELEMENT, RHO, 1.0);
    assert_eq!((mass.len(), inertia.len()), (4, 4));
    for i in 0..4 {
        assert_rel(mass[i], MASS / 4.0, 1e-12, &format!("mass of node {i}"));
        assert_rel(
            inertia[i],
            INERTIA / 4.0,
            1e-12,
            &format!("inertia of node {i}"),
        );
    }

    // Two unit squares side by side, t0 = 0.5: A0/8 = 0.125 > t0²/12, and nodes 1 and 4
    // belong to both. A node that no element names has no mass.
    let nodes = [
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(2.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(1.0, 1.0, 0.0),
        Vec3::new(2.0, 1.0, 0.0),
        Vec3::new(9.0, 9.0, 9.0),
    ];
    let elements = [[0, 1, 4, 3], [1, 2, 5, 4]].map(|e| e.map(NodeId));
    let (mass, inertia) = lumped_mass(&nodes, &elements, RHO, 0.5);
    let me = RHO * 0.5 * 1.0;
    let ie = 0.125 * me;
    // 1e-15: each quarter is a product of exact binary numbers with ρ, and each node adds at
    // most two of them.
    for (n, count) in [1.0, 2.0, 1.0, 1.0, 2.0, 1.0, 0.0].into_iter().enumerate() {
        assert_rel(
            mass[n],
            count * me / 4.0,
            1e-15,
            &format!("mass of node {n}"),
        );
        assert_rel(
            inertia[n],
            count * ie / 4.0,
            1e-15,
            &format!("inertia of node {n}"),
        );
    }
}

/// αe = max(t0²/12, A0/8): a small element with a thick sheet takes the fibre's t0²/12.
#[test]
fn rotary_inertia_takes_the_larger_of_the_two_terms() {
    let side = 0.5;
    let x = [
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(side, 0.0, 0.0),
        Vec3::new(side, side, 0.0),
        Vec3::new(0.0, side, 0.0),
    ];
    // A0/8 = 0.03125 against t0²/12 = 0.75 at t0 = 3 mm. 1e-15 here and below: products of
    // exact binary numbers with ρ, one or two roundings each.
    let m = element_mass(&x, RHO, 3.0);
    assert_rel(m.alpha, 9.0 / 12.0, 1e-15, "αe = t0²/12");
    assert_rel(m.mass, RHO * 3.0 * side * side, 1e-15, "me");
    assert_rel(m.inertia, 0.75 * m.mass, 1e-15, "Ie");
    // At t0 = 0.1 mm, A0/8 is the larger.
    let m = element_mass(&x, RHO, 0.1);
    assert_rel(m.alpha, side * side / 8.0, 1e-15, "αe = A0/8");
}

/// Criterion 11: time_steps at x_{n+1} equals the Δte that step returns, bit for bit, and the
/// step's Δte follows the current geometry, not x_n.
#[test]
fn time_steps_equal_the_step_time_step_bit_for_bit() {
    let material = elastic_material(E, NU);
    let p = params(3);
    let x_n = reference_nodes();
    let stretch = [1.03, 0.98, 1.01];
    let x_next = x_n.map(|x| Vec3::new(x.x * stretch[0], x.y * stretch[1], x.z * stretch[2]));
    let dt = 1e-7;
    let v: [Vec3; 4] = std::array::from_fn(|i| (x_next[i] - x_n[i]) / dt);
    let mut states = ElementStates::new(1, &p, 1.0);
    let outputs = OneStep {
        x_n,
        x_next,
        v,
        omega: [Vec3::zeros(); 4],
        dt,
    }
    .run(&material, RHO, &p, &mut states)
    .expect("a valid step");
    let mut at_next = [0.0];
    time_steps(&x_next, &ONE_ELEMENT, &elastic(), RHO, &mut at_next);
    assert_eq!(
        outputs.time_steps()[0].to_bits(),
        at_next[0].to_bits(),
        "Δte of step and time_steps at x_{{n+1}}"
    );
    let mut at_n = [0.0];
    time_steps(&x_n, &ONE_ELEMENT, &elastic(), RHO, &mut at_n);
    assert!(
        (outputs.time_steps()[0] - at_n[0]).abs() > 1e-3 * at_n[0],
        "the step's Δte follows x_{{n+1}}"
    );
}

/// Criterion 11: a square of side a = 2.5 mm has Δte = a/c, and under the pure twist
/// w = k x y with k = 0.01 the w-mode rate is q̇ᵂ = k a² (shell.md, "Hourglass control").
#[test]
fn square_time_step_and_twist_rate() {
    let a = 2.5;
    let x = [
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(a, 0.0, 0.0),
        Vec3::new(a, a, 0.0),
        Vec3::new(0.0, a, 0.0),
    ];
    let c = (E / (RHO * (1.0 - NU * NU))).sqrt();
    let mut out = [0.0];
    time_steps(&x, &ONE_ELEMENT, &elastic(), RHO, &mut out);
    assert_rel(out[0], a / c, 1e-13, "Δte = a/c");

    let k = 0.01;
    let g = Geometry::new(&x).expect("not degenerate");
    // w = k x y with the Kirchhoff rotations θx = ∂w/∂y = k x and θy = −∂w/∂x = −k y.
    let v = x.map(|p| Vec3::new(0.0, 0.0, k * p.x * p.y));
    let omega = x.map(|p| Vec3::new(k * p.x, -k * p.y, 0.0));
    let q = hourglass_rates(&g, &v, &omega);
    assert_rel(q[4], k * a * a, 1e-13, "q̇ᵂ = k a²");
}
