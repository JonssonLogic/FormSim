//! `formsim run`: one forming run of a project through formsim-api, in the facade's two phases
//! (ADR-0011): prepare the run, which makes its folder; install the log subscriber that writes
//! `log.txt` into the folder; then run.

use std::fs::File;
use std::io::Write;
use std::path::Path;

use formsim_api::strings::cli;

use crate::args::RunArgs;

/// The name of the log file in the run folder (ARCHITECTURE.md, "The project folder").
#[cfg_attr(not(test), expect(dead_code, reason = "scaffold for FS-108"))]
pub(crate) const LOG_FILE: &str = "log.txt";

/// Runs the project of `args`, writing to `stdout` and `stderr`, and returns the exit status
/// ([`crate::SUCCESS`], [`crate::RUN_FAILED`] or [`crate::NOT_STARTED`]):
///
/// 1. `Project::open(&args.project)`. On its error: the error's lines
///    ([`diagnostic_lines`](crate::output::diagnostic_lines)) on stderr, also with `--quiet`;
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
///    line, if any, that [`output::ProgressLines`](crate::output::ProgressLines) gives for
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
#[cfg_attr(not(test), expect(dead_code, reason = "scaffold for FS-108"))]
pub(crate) fn run(
    args: &RunArgs,
    stdout: &mut (dyn Write + Send),
    stderr: &mut (dyn Write + Send),
) -> u8 {
    let _ = (create_log, stdout, stderr);
    let _ = (crate::SUCCESS, crate::RUN_FAILED, crate::NOT_STARTED);
    todo!("FS-108: run {}", args.project.display())
}

/// Creates [`LOG_FILE`], empty, in the run folder `folder`. If it cannot: the lines of the
/// error [`cli::LOG_CREATE`] ([`error_lines`](crate::output::error_lines)), with the log
/// file's path (`Path::display`) as `file`, the I/O error as `error`, and the log file as the
/// location.
#[cfg_attr(not(test), expect(dead_code, reason = "scaffold for FS-108"))]
pub(crate) fn create_log(folder: &Path) -> Result<File, Vec<String>> {
    let _ = cli::LOG_CREATE;
    todo!("FS-108: create the log file in {}", folder.display())
}

/// The log dispatcher that writes the run's log into `file`: tracing-subscriber's `fmt`
/// subscriber (`tracing_subscriber::fmt()`) with `std::sync::Mutex::new(file)` as its writer,
/// without ANSI colours (`with_ansi(false)`) and without the events' targets
/// (`with_target(false)`), at its default level, INFO, made into a `tracing::Dispatch`. Each
/// event is one line with the UTC time, the level and the message, such as
/// `2026-12-25T10:15:30.123456Z  INFO run started in …`; a DEBUG or TRACE event writes nothing.
#[cfg_attr(not(test), expect(dead_code, reason = "scaffold for FS-108"))]
pub(crate) fn log_dispatch(file: File) -> tracing::Dispatch {
    let _ = tracing_subscriber::fmt;
    todo!("FS-108: the log dispatcher of {file:?}")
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
    #[ignore = "FS-108"]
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
    #[ignore = "FS-108"]
    fn the_log_is_created_empty_in_the_run_folder() {
        let folder = test_folder("create-log");
        let file = create_log(&folder).expect("the log can be created");
        drop(file);
        assert_eq!(fs::read(folder.join(LOG_FILE)).expect("the log reads"), b"");
        fs::remove_dir_all(&folder).expect("the test folder is removed");
    }

    #[test]
    #[ignore = "FS-108"]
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
    #[ignore = "FS-108"]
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
