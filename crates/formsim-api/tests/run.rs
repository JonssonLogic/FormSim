//! FS-111, criteria 4, 5 and 7: runs into `runs/<timestamp>/forming.fsres`, bit-identical for
//! any number of threads, cancelled from the progress callback, and never in the same
//! folder. The run's log is tested in `log.rs`.

mod common;

use std::fs;

use formsim_api::{Control, FileEnd, Outcome, Project, Results, RunOptions};

use common::{FIXTURE_END_TIME, fixture, fixture_with};

/// Whether `name` is a run folder's name: `YYYYMMDDTHHMMSSZ`, perhaps with `-n`.
fn is_timestamp(name: &str) -> bool {
    let (stamp, suffix) = name.split_once('-').unwrap_or((name, "1"));
    let bytes = stamp.as_bytes();
    bytes.len() == 16
        && bytes[..8].iter().all(u8::is_ascii_digit)
        && bytes[8] == b'T'
        && bytes[9..15].iter().all(u8::is_ascii_digit)
        && bytes[15] == b'Z'
        && suffix.parse::<u32>().is_ok()
}

/// What the progress callback saw at one call: whether it ran on a thread of a rayon pool,
/// that pool's number of threads, and the run's end time.
#[derive(Debug, PartialEq)]
struct Seen {
    in_pool: bool,
    threads: usize,
    end_time: f64,
}

#[test]
fn a_run_writes_every_state_and_is_the_same_for_one_and_four_threads() {
    let project = Project::open(fixture("run-threads")).expect("the fixture opens");
    let preview = project.mesh().expect("the fixture meshes");
    let mut files = Vec::new();
    for threads in [1, 4] {
        let mut seen = Vec::new();
        let run = project
            .run(&RunOptions::with_threads(threads), |progress| {
                seen.push(Seen {
                    in_pool: rayon::current_thread_index().is_some(),
                    threads: rayon::current_num_threads(),
                    end_time: progress.end_time,
                });
                Control::Continue
            })
            .expect("the fixture runs");
        // The callback ran in the run's own pool of `threads` threads, every time.
        assert!(!seen.is_empty());
        let expected = Seen {
            in_pool: true,
            threads,
            end_time: FIXTURE_END_TIME,
        };
        assert!(seen.iter().all(|s| *s == expected), "{seen:?}");
        assert_eq!(run.outcome(), Outcome::Completed, "{:?}", run.diagnostics());
        assert!(run.diagnostics().is_empty(), "{:?}", run.diagnostics());
        assert_eq!(
            run.folder().parent(),
            Some(project.folder().join("runs").as_path())
        );
        let name = run
            .folder()
            .file_name()
            .and_then(|n| n.to_str())
            .expect("a name");
        assert!(is_timestamp(name), "{name}");
        assert_eq!(run.forming_results(), run.folder().join("forming.fsres"));
        let summary = *run.summary().expect("a completed run has a summary");
        assert!(summary.time >= FIXTURE_END_TIME);
        // The run's first step is the preview's estimate (criterion 3).
        assert_eq!(
            summary.first_time_step.to_bits(),
            preview.time_step.to_bits()
        );

        let results = Results::open(run.forming_results()).expect("the results open");
        assert_eq!(results.end(), &FileEnd::Closed);
        assert_eq!(results.note(), None);
        // The state at t = 0 and one per output state: 20 in the fixture.
        assert_eq!(results.n_states(), 21);
        assert_eq!(summary.states, 21);
        let mut previous = -1.0;
        for index in 0..results.n_states() {
            let state = results.state(index).expect("every state reads");
            assert!(state.time > previous);
            assert_eq!(state.nodes.len(), 25);
            assert_eq!(state.thickness.len(), 16);
            previous = state.time;
        }
        assert_eq!(previous, summary.time);
        files.push(fs::read(run.forming_results()).expect("the results read"));
    }
    assert!(files[0] == files[1], "1 and 4 threads give different files");
}

#[test]
fn the_derived_thinning_is_that_of_formsim_results() {
    let project = Project::open(fixture("run-thinning")).expect("the fixture opens");
    let run = project
        .run(&RunOptions::with_threads(2), |_| Control::Continue)
        .expect("the fixture runs");
    let results = Results::open(run.forming_results()).expect("the results open");
    let first = results.state(0).expect("the first state");
    assert!(
        formsim_api::nodal_thinning_percent(&first)
            .iter()
            .all(|&t| t == 0.0)
    );
    let last = results
        .state(results.n_states() - 1)
        .expect("the last state");
    let mesh = last.mesh;
    let mut thinning = vec![0.0; mesh.elements.len()];
    formsim_api::derived::thinning(mesh.initial_thickness, last.thickness, &mut thinning);
    let mut areas = vec![0.0; mesh.elements.len()];
    formsim_api::derived::element_areas(last.nodes, mesh.elements, &mut areas);
    let mut nodal = vec![0.0; mesh.nodes.len()];
    formsim_api::derived::nodal_mean(mesh.elements, &areas, &thinning, &mut nodal);
    let percent: Vec<f32> = nodal.iter().map(|t| 100.0 * t).collect();
    assert_eq!(formsim_api::nodal_thinning_percent(&last), percent);
    // The punch has pressed the blank's centre: its sheet got thinner there.
    assert!(percent[12] > 0.0, "{percent:?}");
}

#[test]
fn cancel_ends_the_run_after_the_current_step() {
    // Run long enough to get a progress callback after t = 0: one per 10⁵ / 16 = 6250 steps.
    let file = fixture_with("run-cancel", |json| {
        json.replace("\"end_of_last_motion\"", "0.01")
    });
    let project = Project::open(file).expect("the project opens");
    let mut cancelled_at = None;
    let mut calls_after_cancel = 0;
    let run = project
        .run(&RunOptions::with_threads(2), |progress| {
            if cancelled_at.is_some() {
                calls_after_cancel += 1;
                Control::Cancel
            } else if progress.step > 0 {
                cancelled_at = Some((progress.step, progress.time));
                Control::Cancel
            } else {
                Control::Continue
            }
        })
        .expect("the project runs");
    let (step, time) = cancelled_at.expect("a progress callback after t = 0");
    assert_eq!(calls_after_cancel, 0, "the run went on after the cancel");
    assert_eq!(run.outcome(), Outcome::Cancelled, "{:?}", run.diagnostics());
    let summary = run.summary().expect("a cancelled run has a summary");
    assert_eq!((summary.steps, summary.time), (step, time));
    assert!(time < 0.01);

    let results = Results::open(run.forming_results()).expect("the results open");
    assert_eq!(results.end(), &FileEnd::Closed);
    let last = results
        .state(results.n_states() - 1)
        .expect("the last state");
    assert_eq!(last.time, time);
}

#[test]
fn two_runs_never_share_a_folder() {
    let project = Project::open(fixture("run-folders")).expect("the fixture opens");
    let options = RunOptions::with_threads(1);
    let first = project
        .prepare_run(&options)
        .expect("the first run is prepared");
    let second = project
        .prepare_run(&options)
        .expect("the second run is prepared");
    assert_ne!(first.folder(), second.folder());
    assert!(first.folder().is_dir() && second.folder().is_dir());
    let first = first.run(|_| Control::Continue);
    let second = second.run(|_| Control::Continue);
    assert_eq!(first.outcome(), Outcome::Completed);
    assert_eq!(second.outcome(), Outcome::Completed);
    assert!(first.forming_results().is_file() && second.forming_results().is_file());
}

#[test]
fn zero_threads_are_refused() {
    let project = Project::open(fixture("run-no-threads")).expect("the fixture opens");
    let errors = project
        .prepare_run(&RunOptions::with_threads(0))
        .expect_err("no threads");
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].id, "api.run.no_threads");
    assert!(!project.folder().join("runs").exists());
}

#[test]
fn a_project_with_errors_does_not_run() {
    let file = fixture_with("run-refused", |json| {
        json.replace("\"stroke\": 0.5", "\"stroke\": 0.0")
    });
    let project = Project::open(file).expect("the project opens");
    let errors = project
        .run(&RunOptions::with_threads(1), |_| Control::Continue)
        .expect_err("a stroke of 0 does not run");
    assert_eq!(errors, project.validate());
    assert!(!project.folder().join("runs").exists());
}

#[test]
fn a_tool_that_starts_in_the_blank_is_refused_before_anything_is_written() {
    // The punch's bottom at z = 0.3, inside the blank's upper half.
    let file = fixture_with("run-penetration", |json| json);
    let folder = file.parent().expect("the project folder");
    fs::write(
        folder.join("tools/punch.stl"),
        common::ascii_stl(&common::aligned_box([-2.0, -2.0, 0.3], [2.0, 2.0, 2.3])),
    )
    .expect("the punch is written");
    let project = Project::open(&file).expect("the project opens");
    let errors = project
        .run(&RunOptions::with_threads(1), |_| Control::Continue)
        .expect_err("the punch starts in the blank");
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].id, "api.run.initial_penetration");
    assert!(errors[0].cause.contains("\"Punch\""), "{}", errors[0]);
    assert_eq!(errors[0].location.file.as_deref(), Some(file.as_path()));
    assert!(!folder.join("runs").exists());
}
