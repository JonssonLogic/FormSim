//! `formsim run`: one forming run of a project through formsim-api, in the facade's two phases
//! (ADR-0011): prepare the run, which makes its folder; install the log subscriber that writes
//! `log.txt` into the folder; then run.

use std::fs::File;
use std::io::Write;
use std::path::Path;

use formsim_api::strings::cli;
use formsim_api::{Control, Outcome, Project, RunOptions};

use crate::args::RunArgs;
use crate::output::{self, ProgressLines, diagnostic_lines};

/// The name of the log file in the run folder (ARCHITECTURE.md, "The project folder").
pub(crate) const LOG_FILE: &str = "log.txt";

/// Runs the project of `args`, writing to `stdout` and `stderr`, and returns the exit status
/// ([`crate::SUCCESS`], [`crate::RUN_FAILED`] or [`crate::NOT_STARTED`]):
///
/// 1. `Project::open(&args.project)`. On its error: the error's lines
///    ([`diagnostic_lines`]) on stderr, also with `--quiet`;
///    status 2.
/// 2. `project.prepare_run(&options)`, with `RunOptions::with_threads(n)` for `--threads n`,
///    or `RunOptions::default()` without it (as many threads as the machine runs at once). On
///    its errors: the lines of each error on stderr, in the facade's order, also with
///    `--quiet`; status 2. The facade makes no run folder then.
/// 3. [`create_log`] in the run folder (`prepared.folder()`). On its error: its lines on
///    stderr, also with `--quiet`; status 2. The run folder stays, empty.
/// 4. On stdout, the run folder's path (`Path::display`) and a newline, flushed, before the
///    run starts. It is the only thing the command line ever writes on stdout apart from
///    clap's help and version, so that a script can read the folder's path, also of a run
///    that then fails or is killed.
/// 5. Unless `--quiet`: the lines of each of the project's warnings (`prepared.warnings()`) on
///    stderr. Their number, `prepared.warnings().len()`, is needed in step 7: take it before
///    the run.
/// 6. `prepared.run(progress)` inside `tracing::dispatcher::with_default` with
///    [`log_dispatch`] of the log file, so that the run's log goes into `log.txt`. The progress
///    callback runs on a thread of the run's pool. Unless `--quiet`, it writes on stderr the
///    line, if any, that [`output::ProgressLines`] gives for
///    each report (`progress.time` of `progress.end_time`). One `ProgressLines` serves the
///    whole run: it is made before `prepared.run` and moved into the callback, since a new
///    one per report would make every report a line. The callback always returns
///    `Control::Continue`.
/// 7. The run's diagnostics after the project's warnings (`run.diagnostics()` from the index
///    of step 5), in their order: the run's own warnings and its failure, each with its lines
///    on stderr. With `--quiet`, only those that are errors.
/// 8. By the outcome; `run.summary()` is `Some` for `Completed` and `Cancelled`, and `None`
///    for `Failed`:
///    - `Completed`: unless `--quiet`, [`completed_line`](crate::output::completed_line) of
///      the summary's steps, time, states and largest balance error on stderr; status 0;
///    - `Failed`: status 1;
///    - `Cancelled`, which the command line never asks for: unless `--quiet`,
///      [`cancelled_line`](crate::output::cancelled_line) of the summary's steps, time and
///      states on stderr; status 1.
///
/// Errors in writing to stdout or stderr are ignored: they never stop or fail a run. rayon's
/// global pool is never configured: the facade runs the forming in a pool of its own
/// (ARCHITECTURE.md, "Threads and determinism"). Nothing here ends the process: the facade
/// finishes the results file before `run` returns (ADR-0010).
pub(crate) fn run(
    args: &RunArgs,
    stdout: &mut (dyn Write + Send),
    stderr: &mut (dyn Write + Send),
) -> u8 {
    let quiet = args.quiet;
    let project = match Project::open(&args.project) {
        Ok(project) => project,
        Err(diagnostic) => {
            write_lines(stderr, &diagnostic_lines(&diagnostic));
            return crate::NOT_STARTED;
        }
    };
    let options = args.threads.map_or_else(RunOptions::default, |threads| {
        RunOptions::with_threads(threads.get())
    });
    let prepared = match project.prepare_run(&options) {
        Ok(prepared) => prepared,
        Err(diagnostics) => {
            for diagnostic in &diagnostics {
                write_lines(stderr, &diagnostic_lines(diagnostic));
            }
            return crate::NOT_STARTED;
        }
    };
    let log = match create_log(prepared.folder()) {
        Ok(log) => log,
        Err(lines) => {
            write_lines(stderr, &lines);
            return crate::NOT_STARTED;
        }
    };
    // stdout holds the folder's path and nothing else, so that a script can read it.
    let _ = writeln!(stdout, "{}", prepared.folder().display());
    let _ = stdout.flush();
    if !quiet {
        for warning in prepared.warnings() {
            write_lines(stderr, &diagnostic_lines(warning));
        }
    }
    let warnings = prepared.warnings().len();

    // One ProgressLines for the whole run, so that it prints each new percentage once.
    let mut progress_lines = ProgressLines::default();
    let dispatch = log_dispatch(log);
    let run = tracing::dispatcher::with_default(&dispatch, || {
        prepared.run(|progress| {
            if !quiet && let Some(line) = progress_lines.line(progress.time, progress.end_time) {
                let _ = writeln!(stderr, "{line}");
            }
            Control::Continue
        })
    });

    // The run's own warnings and its failure; with --quiet, only the errors.
    for diagnostic in run.diagnostics().iter().skip(warnings) {
        if !quiet || diagnostic.is_error() {
            write_lines(stderr, &diagnostic_lines(diagnostic));
        }
    }
    let status = match run.outcome() {
        Outcome::Completed => crate::SUCCESS,
        Outcome::Cancelled | Outcome::Failed => crate::RUN_FAILED,
    };
    if !quiet {
        match (run.outcome(), run.summary()) {
            (Outcome::Completed, Some(summary)) => {
                let line = output::completed_line(
                    summary.steps,
                    summary.time,
                    summary.states,
                    summary.largest_balance_error,
                );
                let _ = writeln!(stderr, "{line}");
            }
            (Outcome::Cancelled, Some(summary)) => {
                let line = output::cancelled_line(summary.steps, summary.time, summary.states);
                let _ = writeln!(stderr, "{line}");
            }
            _ => {}
        }
    }
    status
}

/// Writes each of `lines` on its own line of `out`; errors in writing are ignored.
fn write_lines(out: &mut (dyn Write + Send), lines: &[String]) {
    for line in lines {
        let _ = writeln!(out, "{line}");
    }
}

/// Creates [`LOG_FILE`], empty, in the run folder `folder`. If it cannot: the lines of the
/// error [`cli::LOG_CREATE`] ([`error_lines`](crate::output::error_lines)), with the log
/// file's path (`Path::display`) as `file`, the I/O error as `error`, and the log file as the
/// location.
pub(crate) fn create_log(folder: &Path) -> Result<File, Vec<String>> {
    let path = folder.join(LOG_FILE);
    File::create(&path).map_err(|error| {
        output::error_lines(
            cli::LOG_CREATE,
            &[("file", &path.display()), ("error", &error)],
            Some(&path),
        )
    })
}

/// The log dispatcher that writes the run's log into `file`: tracing-subscriber's `fmt`
/// subscriber (`tracing_subscriber::fmt()`) with `std::sync::Mutex::new(file)` as its writer,
/// without ANSI colours (`with_ansi(false)`) and without the events' targets
/// (`with_target(false)`), at its default level, INFO, made into a `tracing::Dispatch`. Each
/// event is one line with the UTC time, the level and the message, such as
/// `2026-12-25T10:15:30.123456Z  INFO run started in …`; a DEBUG or TRACE event writes nothing.
pub(crate) fn log_dispatch(file: File) -> tracing::Dispatch {
    let subscriber = tracing_subscriber::fmt()
        .with_writer(std::sync::Mutex::new(file))
        .with_ansi(false)
        .with_target(false)
        .finish();
    tracing::Dispatch::new(subscriber)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;

    /// A new, empty folder for one test, in the system's temporary folder.
    fn test_folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir()
            .join("formsim-cli-unit")
            .join(format!("{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("the test folder can be made");
        folder
    }

    #[test]
    fn the_log_has_one_line_per_event_without_colours_from_info_on() {
        let folder = test_folder("log-dispatch");
        let path = folder.join(LOG_FILE);
        let file = File::create(&path).expect("the log file can be created");
        let dispatch = log_dispatch(file);
        tracing::dispatcher::with_default(&dispatch, || {
            tracing::info!("the first line");
            tracing::debug!("a line below the log's level");
            tracing::warn!("the second line");
            tracing::error!("the third line");
        });
        drop(dispatch);
        let log = fs::read_to_string(&path).expect("the log reads");
        let lines: Vec<&str> = log.lines().collect();
        assert_eq!(lines.len(), 3, "{log}");
        for (line, (level, message)) in lines.iter().zip([
            ("INFO", "the first line"),
            ("WARN", "the second line"),
            ("ERROR", "the third line"),
        ]) {
            // The level, then the message, with nothing between them: no target.
            assert!(line.ends_with(&format!("{level} {message}")), "{line}");
            // The UTC time first: 2026-12-25T10:15:30.123456Z.
            let time = line.split_whitespace().next().unwrap_or_default();
            assert!(
                time.len() >= 20 && time.as_bytes()[10] == b'T' && time.ends_with('Z'),
                "{line}"
            );
        }
        assert!(!log.contains('\u{1b}'), "{log:?}");
        fs::remove_dir_all(&folder).expect("the test folder is removed");
    }

    #[test]
    fn the_log_is_created_empty_in_the_run_folder() {
        let folder = test_folder("create-log");
        let file = create_log(&folder).expect("the log can be created");
        drop(file);
        assert_eq!(fs::read(folder.join(LOG_FILE)).expect("the log reads"), b"");
        fs::remove_dir_all(&folder).expect("the test folder is removed");
    }

    #[test]
    fn a_log_that_cannot_be_created_gives_the_error_with_its_cause_and_fix() {
        let parent = test_folder("create-log-error");
        let folder = parent.join("no-such-folder");
        let path = folder.join(LOG_FILE);
        let error = File::create(&path).expect_err("the folder does not exist");
        let lines = create_log(&folder).expect_err("the log cannot be created");
        assert_eq!(
            lines,
            [
                format!(
                    "error [cli.log.create]: cannot create the log file {}: {error}. Fix: check \
                     that FormSim may write to the run folder and that the disk is not full",
                    path.display()
                ),
                format!("  in {}", path.display()),
            ]
        );
        assert!(!folder.exists());
        fs::remove_dir_all(&parent).expect("the test folder is removed");
    }

    #[test]
    fn a_project_that_does_not_exist_is_refused_with_status_2() {
        let folder = test_folder("missing-project");
        let project = folder.join("no-such-project");
        let args = RunArgs {
            project: project.clone(),
            threads: None,
            quiet: true,
        };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_eq!(run(&args, &mut out, &mut err), crate::NOT_STARTED);
        assert!(out.is_empty(), "{}", String::from_utf8_lossy(&out));
        let err = String::from_utf8(err).expect("stderr is UTF-8");
        let lines: Vec<&str> = err.lines().collect();
        assert_eq!(lines.len(), 2, "{err}");
        assert!(
            lines[0].starts_with("error [api.project.not_found]: "),
            "{err}"
        );
        assert!(lines[0].contains(". Fix: "), "{err}");
        // A path that is no folder is taken as the project file (Project::open).
        assert_eq!(lines[1], format!("  in {}", project.display()));
        assert!(!project.exists());
        fs::remove_dir_all(&folder).expect("the test folder is removed");
    }
}
