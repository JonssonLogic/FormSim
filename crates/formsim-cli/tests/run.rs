//! FS-108, criteria 1, 4 and 5: `formsim run` on FS-111's fixture writes the results and the
//! log into a new run folder and prints the folder's path on stdout; `--threads` sets the size
//! of the run's pool; progress lines go to stderr, and `--quiet` leaves only the errors.

mod common;

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use formsim_api::strings::cli;
use formsim_api::{EndTime, FileEnd, Project, Results};

use common::{
    FIXTURE_ELEMENTS, FIXTURE_NODES, FIXTURE_STATES, api_text, facade_summary, fixture,
    fixture_with, formsim, formsim_interleaved, is_timestamp, log_messages, names, printed_folder,
    replace_once, short, template_values, text,
};

/// The fixture's end time, from the facade.
#[track_caller]
fn end_time(file: &Path) -> f64 {
    let project = Project::open(file).expect("the project opens");
    match project.end_time() {
        EndTime::At(time) | EndTime::EndOfLastMotion(Some(time)) => time,
        EndTime::EndOfLastMotion(None) => panic!("the fixture's motion has an end"),
    }
}

/// The run folder that the run printed, checked: in `runs/` of the project folder, named by a
/// timestamp, holding the results and the log and nothing else; the results open and are
/// complete. Returns the log's text.
#[track_caller]
fn check_run_folder(project_folder: &Path, folder: &Path, states: usize) -> String {
    assert_eq!(folder.parent(), Some(project_folder.join("runs").as_path()));
    let name = folder
        .file_name()
        .and_then(OsStr::to_str)
        .unwrap_or_default();
    assert!(is_timestamp(name), "{}", folder.display());
    assert_eq!(names(folder), ["forming.fsres", "log.txt"]);
    let results = Results::open(folder.join("forming.fsres")).expect("the results open");
    assert_eq!(results.n_states(), states);
    assert_eq!(results.end(), &FileEnd::Closed);
    fs::read_to_string(folder.join("log.txt")).expect("the log reads")
}

/// The line that the facade logs at the start of a run of the fixture in `folder` with
/// `threads` threads, up to `end_time` (formsim-api's `api.log.run_started`).
fn run_started(folder: &Path, threads: usize, end_time: f64) -> String {
    let template = api_text("api.log.run_started");
    template
        .replace("{folder}", &folder.display().to_string())
        .replace("{elements}", &FIXTURE_ELEMENTS.to_string())
        .replace("{nodes}", &FIXTURE_NODES.to_string())
        .replace("{threads}", &threads.to_string())
        .replace("{end_time}", &format!("{end_time:?}"))
}

#[test]
#[ignore = "FS-108"]
fn a_run_of_a_project_file_writes_its_results_and_log_and_prints_its_folder() {
    let file = fixture("run-project-file");
    let project_folder = file.parent().expect("the project folder").to_path_buf();
    let output = formsim(&[
        OsStr::new("run"),
        file.as_os_str(),
        OsStr::new("--threads"),
        OsStr::new("2"),
    ]);
    let stderr = text(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{stderr}");
    let folder = printed_folder(&output);
    let log = check_run_folder(&project_folder, &folder, FIXTURE_STATES);

    // The facade's log, at INFO and above, in the run folder.
    let messages = log_messages(&log);
    let started = run_started(&folder, 2, end_time(&file));
    assert!(
        messages
            .iter()
            .any(|(level, message)| level == "INFO" && *message == started),
        "{started:?} in {log}"
    );
    let completed = messages
        .iter()
        .find_map(|(_, message)| template_values(api_text("api.log.run_completed"), message))
        .unwrap_or_else(|| panic!("the log ends the run: {log}"));
    assert_eq!(completed[2], FIXTURE_STATES.to_string(), "{log}");
    assert_eq!(
        completed[3],
        folder.join("forming.fsres").display().to_string()
    );

    // After the progress, stderr's last line sums the run up with the figures of the facade's
    // own run of a copy of the fixture, which are those of this run (R-EXP-02), to 4
    // significant digits: the steps, the time at the end, which the last step takes past the
    // end time, the states, and the largest energy balance error in %.
    let summary = facade_summary(&fixture("run-project-file-facade"), 2);
    let last = stderr.lines().last().unwrap_or_default();
    let values = template_values(cli::COMPLETED.text, last)
        .unwrap_or_else(|| panic!("the last line sums the run up: {stderr}"));
    assert_eq!(values[0], summary.steps.to_string(), "{last}");
    assert_eq!(values[0], completed[0], "{last}");
    assert_eq!(values[1], short(summary.time), "{last}");
    assert_eq!(values[2], summary.states.to_string(), "{last}");
    assert_eq!(
        values[3],
        short(100.0 * summary.largest_balance_error),
        "{last}"
    );
    // The figures that a mistake would print instead differ from these: the end time, and the
    // balance error at the end.
    assert_ne!(short(summary.time), short(end_time(&file)));
    assert_ne!(
        short(summary.largest_balance_error),
        short(summary.balance_error)
    );
}

#[test]
#[ignore = "FS-108"]
fn the_run_folder_is_named_before_the_run_starts() {
    // stdout and stderr in one file: the run folder's line comes before the progress line at
    // t = 0, which the run reports as it starts, and before the summary.
    let file = fixture("run-folder-first");
    let project_folder = file.parent().expect("the project folder").to_path_buf();
    let (code, output) =
        formsim_interleaved("run-folder-first", &[OsStr::new("run"), file.as_os_str()]);
    assert_eq!(code, Some(0), "{output}");
    let lines: Vec<&str> = output.lines().collect();
    assert!(lines.len() >= 3, "{output}");
    let folder = Path::new(lines[0]);
    assert_eq!(
        folder.parent(),
        Some(project_folder.join("runs").as_path()),
        "{output}"
    );
    check_run_folder(&project_folder, folder, FIXTURE_STATES);
    let progress = template_values(cli::PROGRESS.text, lines[1])
        .unwrap_or_else(|| panic!("the progress line at t = 0: {output}"));
    assert_eq!(
        (progress[0].as_str(), progress[2].as_str()),
        ("0.0", "0"),
        "{output}"
    );
    let last = lines.last().copied().unwrap_or_default();
    assert!(
        template_values(cli::COMPLETED.text, last).is_some(),
        "{output}"
    );
}

#[test]
#[ignore = "FS-108"]
fn a_run_of_a_project_folder_makes_a_new_run_folder_each_time() {
    let file = fixture("run-project-folder");
    let project_folder = file.parent().expect("the project folder").to_path_buf();
    let mut folders: Vec<PathBuf> = Vec::new();
    for _ in 0..2 {
        let output = formsim(&[OsStr::new("run"), project_folder.as_os_str()]);
        assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
        let folder = printed_folder(&output);
        check_run_folder(&project_folder, &folder, FIXTURE_STATES);
        folders.push(folder);
    }
    assert_ne!(folders[0], folders[1]);
    assert_eq!(names(&project_folder.join("runs")).len(), 2);
}

#[test]
#[ignore = "FS-108"]
fn the_threads_option_sets_the_size_of_the_runs_pool() {
    let file = fixture("run-threads");
    let project_folder = file.parent().expect("the project folder").to_path_buf();
    let end = end_time(&file);
    let cores = std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get);
    for (args, threads) in [
        (&["--threads", "3"][..], 3),
        (&["--threads=1"], 1),
        (&[], cores),
    ] {
        let mut all = vec![OsStr::new("run"), file.as_os_str()];
        all.extend(args.iter().map(OsStr::new));
        let output = formsim(&all);
        assert_eq!(output.status.code(), Some(0), "{}", text(&output.stderr));
        let folder = printed_folder(&output);
        let log = check_run_folder(&project_folder, &folder, FIXTURE_STATES);
        let started = run_started(&folder, threads, end);
        assert!(
            log_messages(&log)
                .iter()
                .any(|(_, message)| *message == started),
            "{args:?}: {started:?} in {log}"
        );
    }
}

#[test]
#[ignore = "FS-108"]
fn threads_that_are_not_a_number_above_0_are_usage_errors() {
    let file = fixture("run-threads-invalid");
    let project_folder = file.parent().expect("the project folder").to_path_buf();
    for threads in ["0", "x", "-1", "1.5", ""] {
        let output = formsim(&[
            OsStr::new("run"),
            file.as_os_str(),
            OsStr::new("--threads"),
            OsStr::new(threads),
        ]);
        let stderr = text(&output.stderr);
        assert_eq!(
            output.status.code(),
            Some(2),
            "--threads {threads:?}: {stderr}"
        );
        assert_eq!(text(&output.stdout), "", "--threads {threads:?}");
        // clap's usage error, not a diagnostic of the facade, which refuses 0 threads too.
        assert!(
            !stderr.is_empty() && !stderr.contains("error ["),
            "--threads {threads:?}: {stderr}"
        );
    }
    assert!(!project_folder.join("runs").exists());
}

#[test]
#[ignore = "FS-108"]
fn progress_lines_give_the_time_and_the_percentage_of_the_end_time() {
    // 0.01 s, about 24 000 steps: the facade reports at t = 0, about once per 10⁵ element steps
    // (6250 steps of the fixture's 16 elements) and at the last step.
    let file = fixture_with("run-progress", |json| {
        replace_once(
            &json,
            r#""end_time": "end_of_last_motion""#,
            r#""end_time": 0.01"#,
        )
    });
    let output = formsim(&[OsStr::new("run"), file.as_os_str()]);
    let stderr = text(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{stderr}");
    let lines: Vec<&str> = stderr.lines().collect();
    let (last, progress) = lines.split_last().expect("stderr has lines");
    assert!(
        template_values(cli::COMPLETED.text, last).is_some(),
        "{stderr}"
    );
    assert!(
        (3..=101).contains(&progress.len()),
        "a line per new percentage: {stderr}"
    );
    let mut previous: Option<u64> = None;
    for line in progress {
        let values = template_values(cli::PROGRESS.text, line)
            .unwrap_or_else(|| panic!("a progress line: {line:?} in {stderr}"));
        let time: f64 = values[0].parse().expect("the time is a number");
        assert_eq!(values[1], "0.01", "{line}");
        let percent: u64 = values[2].parse().expect("the percentage is a whole number");
        // The percentage is ⌊100 · t / T⌋ of the time before its rounding to 4 significant
        // digits, which moves 100 · t / T by less than 0.01: hence the margin of 0.01 on each
        // side. A percentage rounded up still fails, unless 100 · t / T lies within 0.01 of a
        // whole number.
        let exact = 100.0 * time / 0.01;
        let whole = percent as f64;
        assert!(
            whole - 0.01 <= exact && exact < whole + 1.0 + 0.01,
            "{line}"
        );
        assert!(previous.is_none_or(|p| percent > p), "{stderr}");
        previous = Some(percent);
    }
    assert_eq!(progress[0], "t = 0.0 s of 0.01 s (0 %)");
    assert_eq!(
        *progress.last().expect("a last line"),
        "t = 0.01 s of 0.01 s (100 %)"
    );
}

#[test]
#[ignore = "FS-108"]
fn quiet_prints_no_progress_no_warnings_and_no_summary() {
    // A hardening table that ends at ε̄p = 1e-4: the run goes past it and warns, once.
    let file = fixture_with("run-quiet", |json| {
        replace_once(
            &json,
            "[[0.0, 300.0], [0.1, 400.0], [1.0, 600.0]]",
            "[[0.0, 300.0], [0.0001, 300.1]]",
        )
    });
    let output = formsim(&[OsStr::new("run"), file.as_os_str()]);
    let stderr = text(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{stderr}");
    let warnings: Vec<&str> = stderr
        .lines()
        .filter(|line| line.starts_with("warning [api.run.beyond_table]: "))
        .collect();
    assert_eq!(warnings.len(), 1, "{stderr}");

    let output = formsim(&[OsStr::new("run"), file.as_os_str(), OsStr::new("--quiet")]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(text(&output.stderr), "");
    // stdout still names the run folder, which holds the warning in its log.
    let folder = printed_folder(&output);
    let log = fs::read_to_string(folder.join("log.txt")).expect("the log reads");
    assert!(
        log_messages(&log).iter().any(|(level, _)| level == "WARN"),
        "{log}"
    );
}

#[test]
#[ignore = "FS-108"]
fn quiet_still_prints_the_errors() {
    let folder = common::project_folder("run-quiet-error");
    let missing = folder.join("no-project-here");
    let output = formsim(&[
        OsStr::new("run"),
        missing.as_os_str(),
        OsStr::new("--quiet"),
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(text(&output.stdout), "");
    let stderr = text(&output.stderr);
    assert!(
        stderr.starts_with("error [api.project.not_found]: "),
        "{stderr}"
    );
}
