//! Acceptance tests of the stability limit (FS-106, criterion 6; explicit.md, "Central
//! differences", "Stability"): a single free elastic square in its dilatation mode.

mod common;

use common::{elastic_material, go_on, rectangle, results_path, run_to_file, setup, translating};
use formsim_core::math::Vec3;
use formsim_explicit::{ExplicitError, FormingSetup, Solver};

/// A single free 10 × 10 mm square of the elastic steel (σy = 10⁶ MPa), t0 1 mm, NIP 3,
/// started in its dilatation mode v = ε̇ (x − xc) with ε̇ = 100 /s, at the factor `factor`.
fn square(factor: f64) -> FormingSetup {
    let mesh = rectangle(0.0, 0.0, 10.0, 10.0, 10.0);
    assert_eq!(mesh.elements.len(), 1, "a single element");
    let centre = Vec3::new(5.0, 5.0, 0.0);
    let velocities = mesh.nodes.iter().map(|x| (x - centre) * 100.0).collect();
    let mut s = setup(mesh, elastic_material(), 3, 1.0);
    s.time_step_factor = factor;
    s.initial_velocities = translating(velocities);
    s
}

/// The largest nodal speed |v|, in mm/s.
fn largest_speed(solver: &Solver) -> f64 {
    solver
        .velocities()
        .iter()
        .map(|v| v.norm())
        .fold(0.0, f64::max)
}

#[test]
fn at_the_factor_0_79_a_free_square_stays_bounded() {
    let mut solver = Solver::new(&square(0.79)).expect("a valid setup");
    let start = largest_speed(&solver);
    let mut largest = start;
    for _ in 0..10_000 {
        solver.step().expect("the square stays stable");
        largest = largest.max(largest_speed(&solver));
    }
    // Below the limit, the discrete dilatation mode keeps its velocity amplitude: the
    // whole-step velocity is V cos(nΩΔt) for a start at x0 with v0 = V.
    assert!(
        largest <= 1.01 * start,
        "the speed grew from {start} to {largest} mm/s"
    );
}

#[test]
fn at_the_factor_0_9_the_amplitude_grows_and_the_run_stops_within_200_steps() {
    let mut solver = Solver::new(&square(0.9)).expect("a valid setup");
    let start = largest_speed(&solver);
    let mut speeds = Vec::new();
    let failure = loop {
        match solver.step() {
            Ok(()) => speeds.push(largest_speed(&solver)),
            Err(error) => break error,
        }
        assert!(solver.steps() < 200, "no failure within 200 steps");
    };
    // The task's growth of 1.46 per step (the larger root of λ² − (2 − ω²Δt²)λ + 1 = 0 at
    // ωΔt = 2.036), checked loosely as 1.4 per step over the first 20 steps.
    assert!(
        speeds.len() >= 20 && speeds[19] > 1.4_f64.powi(20) * start,
        "the amplitude grows: {start} mm/s at the start, {:?} after",
        &speeds[..speeds.len().min(20)]
    );

    // The same through run, which names the step. As the square grows, so do its Ls and Δt:
    // the time passes any modest end time before the step fails, so the run gets the largest
    // finite one.
    let path = results_path("unstable-square");
    let mut s = square(0.9);
    s.end_time = f64::MAX;
    let (result, written) = run_to_file(&s, &path, go_on);
    let error = result.expect_err("the run stops");
    let step = match &error {
        ExplicitError::Element { step, .. }
        | ExplicitError::ElementTimeStep { step, .. }
        | ExplicitError::TimeStepCollapse { step, .. }
        | ExplicitError::Contact { step, .. }
        | ExplicitError::Acceleration { step, .. } => *step,
        other => panic!("not a failure in a step: {other}"),
    };
    assert!(step <= 200, "the run stops in step {step}: {error}");
    assert_eq!(error.to_string(), failure.to_string());
    assert!(written.states >= 1);
}
