//! Acceptance tests of the progress callback and cancelling (FS-106, criterion 12).

mod common;

use common::{elastic_material, rectangle, results_path, run_to_file, setup, translating};
use formsim_core::math::Vec3;
use formsim_explicit::{Control, FormingSetup, Outcome, Progress};
use formsim_results::{FileEnd, Results};

/// The end time of the moving plate, in s: past the second progress call, which comes after
/// max(1, 10⁵/16) = 6250 steps of about 4.2e-7 s, at about 2.6e-3 s. So a run that ignores
/// Cancel ends here, after about 12 000 steps, and the test fails instead of running on.
const END: f64 = 5e-3;

/// A free elastic 10 × 10 mm plate of 4 × 4 elements in motion, with a state due every
/// 10⁻⁴ s.
fn moving_plate() -> FormingSetup {
    let mesh = rectangle(0.0, 0.0, 10.0, 10.0, 2.5);
    let velocities = mesh
        .nodes
        .iter()
        .map(|x| Vec3::new(0.0, 0.0, 10.0 * (x.x / 10.0)))
        .collect();
    let mut s = setup(mesh, elastic_material(), 3, END);
    s.initial_velocities = translating(velocities);
    s.output_times = (1..=50).map(|k| 1e-4 * f64::from(k)).collect();
    s
}

#[test]
fn progress_comes_at_a_bounded_rate_and_cancel_ends_the_run_after_the_step() {
    let setup = moving_plate();
    let mut calls: Vec<Progress> = Vec::new();
    let path = results_path("cancel");
    let (result, written) = run_to_file(&setup, &path, |progress: &Progress| {
        calls.push(*progress);
        // Cancel at the first call after the start.
        if progress.step > 0 {
            Control::Cancel
        } else {
            Control::Continue
        }
    });
    let summary = result.expect("a cancelled run is no error");
    assert_eq!(summary.outcome, Outcome::Cancelled);

    // Two calls: at the start and after many steps, not after each step.
    assert_eq!(calls.len(), 2, "{calls:?}");
    let (start, cancel) = (calls[0], calls[1]);
    assert_eq!((start.step, start.time), (0, 0.0));
    assert_eq!(start.time_step, summary.first_time_step);
    assert!(
        cancel.step >= 100,
        "the second call comes after {} steps",
        cancel.step
    );
    assert!(
        cancel.time < END,
        "the cancel comes before the end time, at {:e} s",
        cancel.time
    );

    // The run ended after the step of the call, which carried that step's values.
    assert_eq!(summary.steps, cancel.step);
    assert_eq!(summary.time, cancel.time);
    assert_eq!(summary.energies, cancel.energies);
    assert_eq!(summary.balance_error, cancel.balance_error);
    assert_eq!(cancel.end_time, setup.end_time);
    assert!(cancel.time_step > 0.0);
    assert!(cancel.energies.kinetic > 0.0);

    // Once the writer is finished, the states so far are readable, the last at the cancel.
    let results = Results::open(&path).expect("the results open");
    assert_eq!(*results.end(), FileEnd::Closed);
    assert_eq!(results.n_states() as u64, written.states);
    assert_eq!(summary.states, written.states);
    assert!(written.states >= 2);
    let last = results.state(results.n_states() - 1).expect("a state");
    assert_eq!(last.time, cancel.time);
    assert!(results.history().n_rows() >= results.n_states());
}

#[test]
fn cancel_at_the_start_keeps_the_initial_state() {
    let setup = moving_plate();
    let path = results_path("cancel-at-start");
    let (result, written) = run_to_file(&setup, &path, |_: &Progress| Control::Cancel);
    let summary = result.expect("a cancelled run is no error");
    assert_eq!(summary.outcome, Outcome::Cancelled);
    assert_eq!(summary.steps, 0);
    assert_eq!(written.states, 1);
    let results = Results::open(&path).expect("the results open");
    assert_eq!(results.n_states(), 1);
    assert_eq!(results.state(0).expect("a state").time, 0.0);
}
