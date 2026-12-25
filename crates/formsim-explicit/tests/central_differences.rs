//! Acceptance tests of the central-difference pieces (FS-106, criterion 2): one degree of
//! freedom x″ = −ω²x through the loop's steps 2, 4, 8 and 9, against explicit.md, "Reference
//! values", and the pieces at their edges.

use formsim_core::math::Vec3;
use formsim_explicit::{
    accelerations, advance, first_non_finite, half_step, kinetic_energy, tool_work_increment,
    work_increment,
};

/// ω = 1000 rad/s.
const OMEGA: f64 = 1000.0;

/// |actual − expected| <= rel·|expected|.
fn assert_rel(actual: f64, expected: f64, rel: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= rel * expected.abs(),
        "{what}: {actual:e}, expected {expected:e} within {rel:e} relative"
    );
}

/// x″ = −ω²x from x0 = 1 mm and v0 = 0 through steps 2, 4, 8 and 9 with the steps `steps`:
/// the spring's internal force is k x with k = m ω² and m = 1 t. Returns x0, x1, ….
fn oscillator(steps: &[f64]) -> Vec<f64> {
    let k = OMEGA * OMEGA;
    let mass = [1.0];
    let (mut x, mut v, mut a) = ([1.0], [0.0], [0.0]);
    let (mut v_half, mut x_next) = ([0.0], [0.0]);
    accelerations(&[k * x[0]], None, &mass, &mut a);
    let mut xs = vec![x[0]];
    for &dt in steps {
        half_step(&v, &a, dt, &mut v_half); // 2: v_{n+1/2} = v_n + (Δt/2) a_n
        advance(&x, &v_half, dt, &mut x_next); // 4: x_{n+1} = x_n + Δt v_{n+1/2}
        accelerations(&[k * x_next[0]], None, &mass, &mut a); // 8: a_{n+1} = −f_int/m
        half_step(&v_half, &a, dt, &mut v); // 9: v_{n+1} = v_{n+1/2} + (Δt/2) a_{n+1}
        x = x_next;
        xs.push(x[0]);
    }
    xs
}

#[test]
fn a_constant_step_gives_the_discrete_solution() {
    // ωΔt = 0.1: the discrete solution is cos(nθ) with cos θ = 1 − (ωΔt)²/2.
    let xs = oscillator(&[1e-4; 100]);
    assert_rel(xs[100], -0.836794927110388, 1e-12, "x_100");
}

#[test]
fn past_the_stability_limit_the_amplitude_grows_by_the_root() {
    // ωΔt = 0.9·2√1.28, a single free square at the factor 0.9: |x_{n+1}/x_n| tends to the
    // larger root of λ² − (2 − ω²Δt²)λ + 1 = 0.
    let dt = 2.0364675298172568 / OMEGA;
    let xs = oscillator(&[dt; 41]);
    assert_rel(
        (xs[41] / xs[40]).abs(),
        1.46426220702802,
        1e-12,
        "|x_41/x_40|",
    );
    // The sign alternates: the root is negative.
    assert!(xs[41] * xs[40] < 0.0);
}

#[test]
fn variable_steps_give_the_reference() {
    // Δt_k = 1e-4 (0.8 + 0.2 frac(0.6180339887498949 k)) s for k = 0..199.
    let steps: Vec<f64> = (0..200)
        .map(|k| 1e-4 * (0.8 + 0.2 * (f64::from(k) * 0.6180339887498949).fract()))
        .collect();
    let xs = oscillator(&steps);
    assert_rel(xs[200], 0.663096476596069, 1e-12, "x_200");
}

#[test]
fn a_node_is_three_independent_degrees_of_freedom() {
    // The Vec3 pieces give each component what the f64 pieces give it.
    let v = [Vec3::new(1.0, -2.0, 3.5), Vec3::new(0.25, 0.0, -7.0)];
    let a = [Vec3::new(-10.0, 4.0, 0.5), Vec3::new(3.0, -1.0, 2.0)];
    let mut out = [Vec3::zeros(); 2];
    half_step(&v, &a, 0.1, &mut out);
    for n in 0..2 {
        for c in 0..3 {
            let mut scalar = [0.0];
            half_step(&[v[n][c]], &[a[n][c]], 0.1, &mut scalar);
            assert_eq!(out[n][c].to_bits(), scalar[0].to_bits());
        }
    }
    advance(&v, &a, 0.1, &mut out);
    assert_eq!(out[1], v[1] + a[1] * 0.1);
}

#[test]
fn accelerations_divide_the_net_force_by_the_mass() {
    let internal = [Vec3::new(2.0, -4.0, 6.0), Vec3::new(1.0, 1.0, 1.0)];
    let contact = [Vec3::new(0.0, 0.0, 10.0), Vec3::new(-1.0, 3.0, 0.0)];
    let mass = [2.0, 0.5];
    let mut out = [Vec3::zeros(); 2];
    accelerations(&internal, Some(&contact), &mass, &mut out);
    assert_eq!(out[0], Vec3::new(-1.0, 2.0, 2.0), "(f_c − f_int)/m");
    assert_eq!(out[1], Vec3::new(-4.0, 4.0, -2.0));
    accelerations(&internal, None, &mass, &mut out);
    assert_eq!(
        out[0],
        Vec3::new(-1.0, 2.0, -3.0),
        "−f_int/m without external forces"
    );
}

#[test]
fn the_first_non_finite_entry_is_found() {
    assert_eq!(first_non_finite::<f64>(&[]), None);
    assert_eq!(first_non_finite(&[1.0, f64::MAX, -0.0]), None);
    assert_eq!(first_non_finite(&[1.0, f64::NAN, f64::INFINITY]), Some(1));
    assert_eq!(first_non_finite(&[f64::NEG_INFINITY]), Some(0));
    // 20 000 entries, so that the search splits into tasks of at least 4096 entries: entries
    // in three of them are not finite.
    let mut nodes = vec![Vec3::zeros(); 20_000];
    assert_eq!(first_non_finite(&nodes), None);
    nodes[19_999].z = f64::NAN;
    nodes[15_000].x = f64::NEG_INFINITY;
    nodes[7_500].y = f64::INFINITY;
    assert_eq!(
        first_non_finite(&nodes),
        Some(7_500),
        "the lowest, not the first found"
    );
}

#[test]
fn the_energy_pieces_follow_their_formulas() {
    let mass = [2.0, 3.0];
    let v = [Vec3::new(1.0, 2.0, 2.0), Vec3::new(0.0, 0.0, -1.0)];
    assert_eq!(kinetic_energy(&mass, &v), 0.5 * (2.0 * 9.0 + 3.0 * 1.0));
    assert_eq!(kinetic_energy::<f64>(&[], &[]), 0.0);
    // ½ Σ (f_n + f_{n+1})·(Δt v): the trapezoidal rule, not f_{n+1} alone.
    let before = [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 4.0)];
    let after = [Vec3::new(3.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 2.0)];
    let w = work_increment(&before, &after, &v, 0.5);
    // Node 0: (4, 0, 0)·(0.5, 1, 1) = 2; node 1: (0, 0, 6)·(0, 0, −0.5) = −3.
    assert_eq!(w, 0.5 * (2.0 - 3.0));
    // ½ (F_n + F_{n+1})·a Δs.
    let wt = tool_work_increment(
        Vec3::new(0.0, 0.0, 2.0),
        Vec3::new(1.0, 0.0, 4.0),
        Vec3::new(0.0, 0.0, -1.0),
        0.25,
    );
    // (1, 0, 6)·(0, 0, −0.25) = −1.5.
    assert_eq!(wt, 0.5 * -1.5);
}

#[test]
fn ordered_sums_do_not_depend_on_the_thread_count() {
    // More entries than one chunk of the ordered sum, with values whose sum depends on the
    // order of the additions.
    let n = 5000;
    let mass: Vec<f64> = (0..n).map(|i| 1.0 + (i % 7) as f64 * 1e-3).collect();
    let v: Vec<Vec3> = (0..n)
        .map(|i| Vec3::new((i as f64).sin() * 1e3, (i as f64).cos(), 1e-8 * i as f64))
        .collect();
    let sums = formsim_core::testing::check_thread_counts(|| {
        vec![kinetic_energy(&mass, &v), work_increment(&v, &v, &v, 1e-7)]
    });
    assert!(sums.is_ok(), "{sums:?}");
}

#[test]
#[should_panic(expected = "differ in length")]
fn slices_of_different_lengths_are_a_bug() {
    let mut out = [0.0; 2];
    half_step(&[1.0, 2.0], &[1.0], 0.1, &mut out);
}
