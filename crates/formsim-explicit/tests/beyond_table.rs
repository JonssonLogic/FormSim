//! Acceptance test of the beyond-table warning (FS-106, criterion 11; material.md,
//! "Hardening"): one warning per run, not one per point or step.

mod common;

use common::{go_on, rectangle, results_path, run_to_file, setup, table_material, translating};
use formsim_core::id::ElemId;
use formsim_core::math::Vec3;
use formsim_explicit::{Outcome, Warning};
use formsim_results::Results;

#[test]
fn a_run_past_the_table_reports_one_warning() {
    // One free 10 × 10 mm square, started in its dilatation mode at ε̇ = 10⁴ /s, of a
    // material whose table ends at ε̄p = 0.001: every point flows past the table's end in the
    // first steps and stays there.
    let mesh = rectangle(0.0, 0.0, 10.0, 10.0, 10.0);
    let centre = Vec3::new(5.0, 5.0, 0.0);
    let velocities = mesh.nodes.iter().map(|x| (x - centre) * 1e4).collect();
    let mut s = setup(
        mesh,
        table_material(vec![(0.0, 100.0), (0.001, 110.0)]),
        3,
        1e-4,
    );
    s.initial_velocities = translating(velocities);
    s.output_times = vec![2e-5, 5e-5];

    let path = results_path("beyond-table");
    let (result, _) = run_to_file(&s, &path, go_on);
    let summary = result.expect("the run completes");
    assert_eq!(summary.outcome, Outcome::Completed);
    assert_eq!(summary.warnings.len(), 1, "{:?}", summary.warnings);
    let Warning::BeyondTable { step, element, .. } = summary.warnings[0];
    assert_eq!(element, ElemId::new(0));
    assert!(step < summary.steps);

    // Every point of each state after t = 0, at the two output times and at the end, lies
    // past the table: many points and steps, one warning.
    let results = Results::open(&path).expect("the results open");
    assert_eq!(results.n_states(), 4, "t = 0, two output times and the end");
    for i in 1..results.n_states() {
        let state = results.state(i).expect("a state");
        assert_eq!(state.plastic_strain.len(), 3);
        assert!(
            state.plastic_strain.iter().all(|&p| p > 0.001),
            "state {i} at {:e} s: {:?}",
            state.time,
            state.plastic_strain
        );
    }
    assert!(
        summary.steps > step + 10,
        "the run went on past the table for many steps"
    );
}
