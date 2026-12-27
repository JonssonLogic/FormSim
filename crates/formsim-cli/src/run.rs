//! `formsim run`: one forming run of a project through formsim-api, in the facade's two phases
//! (ADR-0011): prepare the run, which makes its folder; install the log subscriber that writes
//! `log.txt` into the folder; then run.

use std::fs::File;
use std::io::{self, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};

use formsim_api::strings::cli;
use formsim_api::{Control, Outcome, Project, RunOptions};

use crate::args::RunArgs;
use crate::output::{self, ProgressLines, diagnostic_lines};

/// The name of the log file in the run folder (ARCHITECTURE.md, "The project folder").
pub(crate) const LOG_FILE: &str = "log.txt";

// A panic that aborts the process cannot be caught, and `catch_panic` would then report
// nothing (FS-288): the command line needs the default, `panic = "unwind"`.
#[cfg(not(panic = "unwind"))]
compile_error!("formsim-cli needs panic = \"unwind\", so that a panic inside the run is reported");

/// Runs the project of `args`, writing to `stdout` and `stderr`, and returns the exit status
/// ([`crate::SUCCESS`], [`crate::RUN_FAILED`] or [`crate::NOT_STARTED`]):
///
/// 1. `Project::open(&args.project)`. On its error: the error's lines
///    ([`diagnostic_lines`]) on stderr, also with `--quiet`; status 2.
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
///    line, if any, that [`output::ProgressLines`] gives for each report (`progress.time` of
///    `progress.end_time`). One `ProgressLines` serves the whole run: it is made before
///    `prepared.run` and borrowed by the callback, since a new one per report would make every
///    report a line. The callback always returns `Control::Continue`.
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

/// Step 4 of [`run`] (FS-280): writes the run folder's path `folder` (`Path::display`) as it
/// is, not escaped (see [`output`]'s module doc), and a newline on `stdout`, then flushes it.
/// The first error, of the write or of the flush, comes back; after a failed write there is no
/// flush. An error that the system does not report is no error here: Rust's stdout takes a
/// missing handle as a successful write.
#[cfg_attr(not(test), expect(dead_code, reason = "scaffold for FS-280"))]
pub(crate) fn print_folder(stdout: &mut (dyn Write + Send), folder: &Path) -> io::Result<()> {
    let _ = stdout;
    todo!(
        "FS-280: write {} and a newline, and flush",
        folder.display()
    )
}

/// The lines of the error [`cli::FOLDER_WRITE`] (FS-280), from
/// [`error_lines`](crate::output::error_lines): the run folder's path (`Path::display`) as
/// `folder`, the I/O error as `error`, and the run folder as the file of its location.
#[cfg_attr(not(test), expect(dead_code, reason = "scaffold for FS-280"))]
pub(crate) fn folder_write_lines(folder: &Path, error: &io::Error) -> Vec<String> {
    todo!(
        "FS-280: the lines of cli.folder.write for {} and {error}",
        folder.display()
    )
}

/// The writer of the run's log (FS-287), which [`log_writer_dispatch`] gives to
/// tracing-subscriber's `fmt` layer:
///
/// - each event goes into the file as one line: within the event, every `\r` is written as the
///   two characters `\r`, and every `\n` but the one that ends the event as `\n`, so that a
///   message with line breaks, such as a panic's, stays on its line. Every other character,
///   backslashes, quotes and tabs too, is written as it is;
/// - the first I/O error of a write or a flush is kept, for [`take_first_error`], and the
///   layer is told that the write succeeded, so that it prints nothing; later events are still
///   written, each with its own attempt;
/// - it never panics, also when a thread panicked while it held the lock: a poisoned lock is
///   used as it is (`PoisonError::into_inner`).
///
/// A clone shares the file and the kept error, so that [`run`] can keep one and give one to
/// the layer.
///
/// [`take_first_error`]: LogWriter::take_first_error
#[derive(Clone)]
#[cfg_attr(not(test), expect(dead_code, reason = "scaffold for FS-287"))]
pub(crate) struct LogWriter {
    shared: Arc<Mutex<LogFile>>,
}

/// What the clones of a [`LogWriter`] share: the file, and the first I/O error.
#[expect(
    dead_code,
    reason = "scaffold for FS-287: nothing reads the fields before it, in the test build either"
)]
struct LogFile {
    file: Box<dyn Write + Send>,
    first_error: Option<io::Error>,
}

impl LogWriter {
    /// A writer into `file`: the run's `log.txt` from [`create_log`], or any writer in tests.
    #[cfg_attr(not(test), expect(dead_code, reason = "scaffold for FS-287"))]
    pub(crate) fn new(file: impl Write + Send + 'static) -> Self {
        let _ = Box::new(file) as Box<dyn Write + Send>;
        todo!("FS-287: a log writer")
    }

    /// The first I/O error that a write or a flush gave, taken out of the writer: the next
    /// call gives `None`, unless a later write or flush fails, whose error is then kept anew.
    #[cfg_attr(not(test), expect(dead_code, reason = "scaffold for FS-287"))]
    pub(crate) fn take_first_error(&self) -> Option<io::Error> {
        let _ = &self.shared;
        todo!("FS-287: take the first error")
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for LogWriter {
    type Writer = LogEvent<'a>;

    /// The writer of one event: the `fmt` layer formats each event into one buffer, and writes
    /// it with `write_all` through a new writer from this function.
    fn make_writer(&'a self) -> Self::Writer {
        let _ = LogEvent { writer: self };
        todo!("FS-287: the writer of one event")
    }
}

/// The writer of one event of the log, from [`LogWriter`]'s `make_writer`. A write escapes the
/// event as [`LogWriter`] says and puts the line into the shared file with one `write_all`,
/// under one lock, so that a file that takes part of a write still gets the whole line; a
/// flush flushes the shared file. Either keeps its I/O error if it is the first, and returns
/// `Ok`: a write with the length of the buffer it was given (not of the escaped line, since
/// `write_all` slices its buffer by that count).
#[cfg_attr(not(test), expect(dead_code, reason = "scaffold for FS-287"))]
pub(crate) struct LogEvent<'a> {
    writer: &'a LogWriter,
}

impl Write for LogEvent<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let _ = &self.writer;
        todo!("FS-287: write an event of {} bytes as one line", buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        todo!("FS-287: flush the log file")
    }
}

/// The log dispatcher of the run (FS-287): tracing-subscriber's `fmt` subscriber
/// (`tracing_subscriber::fmt()`) with `writer` as its writer, without ANSI colours
/// (`with_ansi(false)`) and without the events' targets (`with_target(false)`), at its default
/// level, INFO, with `log_internal_errors(true)`, made into a `tracing::Dispatch`. Each event
/// is one line with the UTC time, the level and the message, such as
/// `2026-12-25T10:15:30.123456Z  INFO run started in …`; a DEBUG or TRACE event writes
/// nothing.
///
/// `log_internal_errors(true)` is the subscriber's default, written out so that it stays: an
/// event that cannot be formatted leaves the subscriber's own line in the log, not nothing.
/// The subscriber would print on the process's stderr only if the writer returned an error,
/// which it never does.
#[cfg_attr(not(test), expect(dead_code, reason = "scaffold for FS-287"))]
pub(crate) fn log_writer_dispatch(writer: LogWriter) -> tracing::Dispatch {
    let _ = writer;
    todo!("FS-287: the log's dispatcher")
}

/// The end of the run's log, at each of [`run`]'s exits once the log is made (FS-287): if
/// `writer` kept an error, the lines of [`log_write_lines`] of `log` and the error on
/// `stderr`, unless `quiet`. The error is taken out of the writer in either case, so that a
/// second call prints nothing. Errors in writing to stderr are ignored.
#[cfg_attr(not(test), expect(dead_code, reason = "scaffold for FS-287"))]
pub(crate) fn print_log_warning(
    writer: &LogWriter,
    log: &Path,
    quiet: bool,
    stderr: &mut (dyn Write + Send),
) {
    let _ = (writer, quiet, stderr);
    todo!("FS-287: the warning of a failed write of {}", log.display())
}

/// The lines of the warning [`cli::LOG_WRITE`] (FS-287), from
/// [`warning_lines`](crate::output::warning_lines): the log file's path (`Path::display`) as
/// `file`, the I/O error as `error`, and the log file as the file of its location.
#[cfg_attr(not(test), expect(dead_code, reason = "scaffold for FS-287"))]
pub(crate) fn log_write_lines(log: &Path, error: &io::Error) -> Vec<String> {
    todo!(
        "FS-287: the lines of cli.log.write for {} and {error}",
        log.display()
    )
}

/// Runs `f`, and catches a panic in it (FS-288): `Ok` with `f`'s value, or `Err` with the
/// panic's message: the payload as a `&str` or a `String`, as `panic!` gives them, as it is,
/// line breaks included; for any other payload, [`cli::RUN_PANIC_NO_MESSAGE`]'s text through
/// [`output::text`]. `f` is taken as unwind safe (`AssertUnwindSafe`): after a panic, [`run`]
/// only reports it and returns.
///
/// A panic on a thread of the run's pool reaches it too: rayon resumes the panic, with its
/// payload, on the thread that called the pool. Rust's panic hook has already printed its own
/// message on the process's stderr by then; that stays.
#[cfg_attr(not(test), expect(dead_code, reason = "scaffold for FS-288"))]
pub(crate) fn catch_panic<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    let _ = (f, cli::RUN_PANIC_NO_MESSAGE);
    todo!("FS-288: run and catch a panic")
}

/// The lines of the error [`cli::RUN_PANIC`] (FS-288), from
/// [`error_lines`](crate::output::error_lines): the panic's message as `message`, the log
/// file's path (`Path::display`) as `file`, and the log file as the file of its location.
#[cfg_attr(not(test), expect(dead_code, reason = "scaffold for FS-288"))]
pub(crate) fn panic_lines(message: &str, log: &Path) -> Vec<String> {
    todo!(
        "FS-288: the lines of cli.run.panic for {message:?} and {}",
        log.display()
    )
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

    // --------------------------------------------------------------------------------------
    // Writers for the tests of FS-280, FS-287 and FS-288

    /// A writer that records, in order, what it is given and each flush, in a shared list.
    #[derive(Clone, Default)]
    struct Recording {
        calls: Arc<Mutex<Vec<Call>>>,
    }

    #[derive(Clone, Debug, PartialEq)]
    enum Call {
        Write(Vec<u8>),
        Flush,
    }

    impl Recording {
        /// The bytes of every write, in order.
        fn bytes(&self) -> Vec<u8> {
            self.calls
                .lock()
                .expect("not poisoned")
                .iter()
                .filter_map(|call| match call {
                    Call::Write(bytes) => Some(bytes.clone()),
                    Call::Flush => None,
                })
                .flatten()
                .collect()
        }

        /// The calls, in order.
        fn calls(&self) -> Vec<Call> {
            self.calls.lock().expect("not poisoned").clone()
        }
    }

    impl Write for Recording {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            let mut calls = self.calls.lock().expect("not poisoned");
            calls.push(Call::Write(buf.to_vec()));
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            self.calls.lock().expect("not poisoned").push(Call::Flush);
            Ok(())
        }
    }

    /// A writer whose writes fail in order with the errors of `writes` (`None`: that write
    /// succeeds), and once they are used up succeed; whose first flush fails with `flush`, if
    /// it is set; that takes at most `most` bytes of each write that succeeds, if it is set, as
    /// a nearly full disk can; and that passes what it takes on to `written`.
    struct Scripted {
        writes: std::collections::VecDeque<Option<&'static str>>,
        flush: Option<&'static str>,
        most: Option<usize>,
        written: Recording,
    }

    impl Scripted {
        /// Writes that fail as `writes` says; flushes that succeed.
        fn writes(writes: &[Option<&'static str>]) -> (Self, Recording) {
            let written = Recording::default();
            let scripted = Self {
                writes: writes.iter().copied().collect(),
                flush: None,
                most: None,
                written: written.clone(),
            };
            (scripted, written)
        }

        /// Writes that fail as `writes` says; a first flush that fails with `error`.
        fn flush_fails_after(
            writes: &[Option<&'static str>],
            error: &'static str,
        ) -> (Self, Recording) {
            let (mut scripted, written) = Self::writes(writes);
            scripted.flush = Some(error);
            (scripted, written)
        }

        /// Writes that succeed; a first flush that fails with `error`.
        fn flush_fails(error: &'static str) -> (Self, Recording) {
            Self::flush_fails_after(&[], error)
        }

        /// Writes that succeed, each taking at most `most` bytes of its buffer.
        fn short_writes(most: usize) -> (Self, Recording) {
            let (mut scripted, written) = Self::writes(&[]);
            scripted.most = Some(most);
            (scripted, written)
        }
    }

    impl Write for Scripted {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            match self.writes.pop_front().flatten() {
                Some(text) => Err(io::Error::other(text)),
                None => {
                    let taken = self.most.map_or(buf.len(), |most| most.min(buf.len()));
                    self.written.write(&buf[..taken])
                }
            }
        }

        fn flush(&mut self) -> io::Result<()> {
            match self.flush.take() {
                Some(text) => Err(io::Error::other(text)),
                None => self.written.flush(),
            }
        }
    }

    /// Runs `events` with [`log_writer_dispatch`] of a clone of `writer` as the dispatcher.
    fn log_through(writer: &LogWriter, events: impl FnOnce()) {
        let dispatch = log_writer_dispatch(writer.clone());
        tracing::dispatcher::with_default(&dispatch, events);
    }

    // --------------------------------------------------------------------------------------
    // FS-280: a failed write of the run folder's path

    #[test]
    #[ignore = "FS-280"]
    fn the_folders_path_is_written_with_a_newline_and_then_flushed() {
        let folder = PathBuf::from("C:\\p").join("runs").join("20261225T101530Z");
        let mut out = Recording::default();
        print_folder(&mut out, &folder).expect("the writes succeed");
        assert_eq!(
            String::from_utf8(out.bytes()).expect("UTF-8"),
            format!("{}\n", folder.display())
        );
        // The flush comes last, after the newline: a script reads the line at once.
        assert_eq!(out.calls().last(), Some(&Call::Flush));
    }

    #[test]
    #[ignore = "FS-280"]
    fn a_failed_write_or_flush_of_the_folders_path_is_returned() {
        let folder = PathBuf::from("runs").join("20261225T101530Z");
        // The first write fails: its error comes back, and there is no flush after it.
        let (mut out, written) = Scripted::writes(&[Some("the pipe is being closed")]);
        let error = print_folder(&mut out, &folder).expect_err("the write fails");
        assert_eq!(error.to_string(), "the pipe is being closed");
        assert!(
            !written.calls().contains(&Call::Flush),
            "{:?}",
            written.calls()
        );
        // The second write fails. With one write for the line, the line is out and the result
        // is Ok; with two, the newline is missing, and that write's error must come back.
        let (mut out, written) = Scripted::writes(&[None, Some("the pipe is being closed")]);
        let result = print_folder(&mut out, &folder);
        let complete = written.bytes() == format!("{}\n", folder.display()).into_bytes();
        assert_eq!(result.is_ok(), complete, "{result:?}");
        // Every write succeeds and the flush fails: the flush's error comes back.
        let (mut out, written) = Scripted::flush_fails("the disk is full");
        let error = print_folder(&mut out, &folder).expect_err("the flush fails");
        assert_eq!(error.to_string(), "the disk is full");
        assert_eq!(
            String::from_utf8(written.bytes()).expect("UTF-8"),
            format!("{}\n", folder.display())
        );
    }

    #[test]
    #[ignore = "FS-280"]
    fn a_failed_write_of_the_folders_path_gives_the_error_with_its_cause_fix_and_folder() {
        let folder = PathBuf::from("runs").join("20261225T101530Z");
        let error = io::Error::other("the pipe is being closed");
        assert_eq!(
            folder_write_lines(&folder, &error),
            [
                format!(
                    "error [cli.folder.write]: cannot write the run folder's path {} to stdout: \
                     the pipe is being closed. Fix: let stdout go to a terminal, to a file that \
                     can be written or to a program that reads it, and run the project again",
                    folder.display()
                ),
                format!("  in {}", folder.display()),
            ]
        );
    }

    // --------------------------------------------------------------------------------------
    // FS-287: a failed write of log.txt during a run, and one line per event

    #[test]
    #[ignore = "FS-287"]
    fn the_writer_dispatch_writes_one_line_per_event_without_colours_from_info_on() {
        // FS-108's test of log_dispatch, through the writer: it replaces that test.
        let folder = test_folder("log-writer-dispatch");
        let path = folder.join(LOG_FILE);
        let file = File::create(&path).expect("the log file can be created");
        let writer = LogWriter::new(file);
        log_through(&writer, || {
            tracing::info!("the first line");
            tracing::debug!("a line below the log's level");
            tracing::warn!("the second line");
            tracing::error!("the third line");
        });
        drop(writer);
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
    #[ignore = "FS-287"]
    fn each_event_is_one_line_with_its_line_breaks_escaped() {
        let out = Recording::default();
        let writer = LogWriter::new(out.clone());
        log_through(&writer, || {
            tracing::info!("one line");
            tracing::warn!("first\nsecond");
            tracing::error!("a\r\nb\rc\n");
            tracing::info!("the file C:\\Users\\Åsa\\dome.json\tnamed \"run 1\" for Jürgen");
        });
        let log = String::from_utf8(out.bytes()).expect("UTF-8");
        let lines: Vec<&str> = log.split('\n').collect();
        // Four lines, each ended by its event's own newline, so the text ends with one.
        assert_eq!(lines.len(), 5, "{log:?}");
        assert_eq!(lines[4], "", "{log:?}");
        assert!(lines[0].ends_with("INFO one line"), "{log:?}");
        assert!(lines[1].ends_with("WARN first\\nsecond"), "{log:?}");
        assert!(lines[2].ends_with("ERROR a\\r\\nb\\rc\\n"), "{log:?}");
        assert!(!log.contains('\r'), "{log:?}");
        // Every other character as it is: backslashes, a tab, quotes, letters beyond ASCII.
        assert!(
            lines[3]
                .ends_with("INFO the file C:\\Users\\Åsa\\dome.json\tnamed \"run 1\" for Jürgen"),
            "{log:?}"
        );
    }

    #[test]
    #[ignore = "FS-287"]
    fn an_event_is_written_whole_into_a_file_that_takes_part_of_each_write() {
        let (file, written) = Scripted::short_writes(7);
        let writer = LogWriter::new(file);
        log_through(&writer, || {
            tracing::info!("a line longer than one write of the file");
            tracing::warn!("first\nsecond");
        });
        let log = String::from_utf8(written.bytes()).expect("UTF-8");
        let lines: Vec<&str> = log.lines().collect();
        assert_eq!(lines.len(), 2, "{log:?}");
        assert!(
            lines[0].ends_with("INFO a line longer than one write of the file"),
            "{log:?}"
        );
        assert!(lines[1].ends_with("WARN first\\nsecond"), "{log:?}");
        assert!(writer.take_first_error().is_none());
        // A successful write gives the length of its own buffer, not of the escaped line.
        use tracing_subscriber::fmt::MakeWriter as _;
        assert_eq!(
            writer.make_writer().write(b"first\nsecond\n").ok(),
            Some(13)
        );
        let log = String::from_utf8(written.bytes()).expect("UTF-8");
        assert!(log.ends_with("first\\nsecond\n"), "{log:?}");
    }

    /// A value whose formatting fails, as a faulty `Display` can.
    struct Unformattable;

    impl std::fmt::Display for Unformattable {
        fn fmt(&self, _: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            Err(std::fmt::Error)
        }
    }

    #[test]
    #[ignore = "FS-287"]
    fn an_event_that_cannot_be_formatted_still_leaves_a_line() {
        let out = Recording::default();
        let writer = LogWriter::new(out.clone());
        log_through(&writer, || {
            tracing::info!(value = %Unformattable, "an event that cannot be formatted");
            tracing::info!("the next event");
        });
        let log = String::from_utf8(out.bytes()).expect("UTF-8");
        let lines: Vec<&str> = log.lines().collect();
        // The subscriber's own line in place of the event (log_internal_errors(true)), then
        // the next event.
        assert_eq!(lines.len(), 2, "{log:?}");
        assert!(lines[1].ends_with("INFO the next event"), "{log:?}");
        assert!(writer.take_first_error().is_none());
    }

    #[test]
    #[ignore = "FS-287"]
    fn a_failed_write_is_kept_and_the_later_events_are_still_written() {
        let (file, written) = Scripted::writes(&[Some("the disk is full")]);
        let writer = LogWriter::new(file);
        log_through(&writer, || {
            tracing::info!("the lost line");
            tracing::info!("the kept line");
        });
        let log = String::from_utf8(written.bytes()).expect("UTF-8");
        assert!(!log.contains("the lost line"), "{log:?}");
        assert!(log.contains("INFO the kept line"), "{log:?}");
        let error = writer.take_first_error().expect("the failed write is kept");
        assert_eq!(error.to_string(), "the disk is full");
        // Taken out: a second call gives nothing.
        assert!(writer.take_first_error().is_none());
        // The layer is told that a failed write succeeded, with the length of its own buffer.
        use tracing_subscriber::fmt::MakeWriter as _;
        let (file, _) = Scripted::writes(&[Some("the disk is full")]);
        let writer = LogWriter::new(file);
        assert_eq!(
            writer.make_writer().write(b"first\nsecond\n").ok(),
            Some(13)
        );
        assert!(writer.take_first_error().is_some());
    }

    #[test]
    #[ignore = "FS-287"]
    fn the_first_error_is_kept_not_a_later_one() {
        let (file, _) = Scripted::writes(&[Some("the first error"), Some("the second error")]);
        let writer = LogWriter::new(file);
        log_through(&writer, || {
            tracing::info!("one");
            tracing::info!("two");
            tracing::info!("three");
        });
        let error = writer.take_first_error().expect("an error is kept");
        assert_eq!(error.to_string(), "the first error");
        assert!(writer.take_first_error().is_none());
        // A clone shares the error: one kept after this is seen through the other.
        let (file, _) = Scripted::writes(&[Some("seen by the clone")]);
        let writer = LogWriter::new(file);
        let clone = writer.clone();
        log_through(&writer, || tracing::info!("one"));
        let error = clone.take_first_error().expect("the clone sees the error");
        assert_eq!(error.to_string(), "seen by the clone");
        assert!(writer.take_first_error().is_none());
        // After a take, the next failure is kept anew.
        let (file, _) = Scripted::writes(&[Some("before the take"), Some("after the take")]);
        let writer = LogWriter::new(file);
        log_through(&writer, || tracing::info!("one"));
        let error = writer
            .take_first_error()
            .expect("the first failure is kept");
        assert_eq!(error.to_string(), "before the take");
        log_through(&writer, || tracing::info!("two"));
        let error = writer
            .take_first_error()
            .expect("the failure after the take is kept");
        assert_eq!(error.to_string(), "after the take");
    }

    #[test]
    #[ignore = "FS-287"]
    fn a_failed_flush_is_kept_and_reported_as_a_success() {
        use tracing_subscriber::fmt::MakeWriter as _;
        let (file, _) = Scripted::flush_fails("the flush failed");
        let writer = LogWriter::new(file);
        assert!(writer.make_writer().flush().is_ok());
        let error = writer.take_first_error().expect("the failed flush is kept");
        assert_eq!(error.to_string(), "the flush failed");
        // A failed write before it stays the first error.
        let (file, _) =
            Scripted::flush_fails_after(&[Some("the write failed")], "the flush failed");
        let writer = LogWriter::new(file);
        assert_eq!(writer.make_writer().write(b"one line\n").ok(), Some(9));
        assert!(writer.make_writer().flush().is_ok());
        let error = writer.take_first_error().expect("an error is kept");
        assert_eq!(error.to_string(), "the write failed");
    }

    #[test]
    #[ignore = "FS-287"]
    fn a_poisoned_lock_neither_panics_nor_loses_an_event() {
        let out = Recording::default();
        let writer = LogWriter::new(out.clone());
        let clone = writer.clone();
        let poisoned = std::thread::spawn(move || {
            let _guard = clone.shared.lock();
            panic!("a thread that panics while it holds the log's lock");
        })
        .join();
        assert!(poisoned.is_err() && writer.shared.is_poisoned());
        log_through(&writer, || tracing::warn!("after the panic"));
        let log = String::from_utf8(out.bytes()).expect("UTF-8");
        assert!(log.contains("WARN after the panic"), "{log:?}");
        // A flush takes the poisoned lock as well.
        use tracing_subscriber::fmt::MakeWriter as _;
        assert!(writer.make_writer().flush().is_ok());
        assert!(writer.take_first_error().is_none());
    }

    #[test]
    #[ignore = "FS-287"]
    fn a_failed_log_write_gives_the_warning_with_its_cause_fix_and_log_file() {
        let log = PathBuf::from("runs")
            .join("20261225T101530Z")
            .join(LOG_FILE);
        let error = io::Error::other("the disk is full");
        assert_eq!(
            log_write_lines(&log, &error),
            [
                format!(
                    "warning [cli.log.write]: the log file {} is incomplete: writing to it \
                     failed: the disk is full. Fix: check that the disk has free space and that \
                     FormSim may write to the run folder; the results and the exit status do \
                     not depend on the log",
                    log.display()
                ),
                format!("  in {}", log.display()),
            ]
        );
    }

    #[test]
    #[ignore = "FS-287"]
    fn the_log_warning_is_printed_once_and_not_with_quiet() {
        let log = PathBuf::from("runs")
            .join("20261225T101530Z")
            .join(LOG_FILE);
        let warning = log_write_lines(&log, &io::Error::other("the disk is full"));
        let expected = format!("{}\n", warning.join("\n"));
        // A kept error: its warning, once.
        let (file, _) = Scripted::writes(&[Some("the disk is full")]);
        let writer = LogWriter::new(file);
        log_through(&writer, || tracing::info!("the lost line"));
        let mut err = Vec::new();
        print_log_warning(&writer, &log, false, &mut err);
        print_log_warning(&writer, &log, false, &mut err);
        assert_eq!(String::from_utf8(err).expect("UTF-8"), expected);
        // With --quiet, nothing, and the error is taken all the same.
        let (file, _) = Scripted::writes(&[Some("the disk is full")]);
        let writer = LogWriter::new(file);
        log_through(&writer, || tracing::info!("the lost line"));
        let mut err = Vec::new();
        print_log_warning(&writer, &log, true, &mut err);
        assert!(err.is_empty(), "{}", String::from_utf8_lossy(&err));
        assert!(writer.take_first_error().is_none());
        // No error kept: nothing.
        let writer = LogWriter::new(Recording::default());
        log_through(&writer, || tracing::info!("a written line"));
        let mut err = Vec::new();
        print_log_warning(&writer, &log, false, &mut err);
        assert!(err.is_empty(), "{}", String::from_utf8_lossy(&err));
    }

    // --------------------------------------------------------------------------------------
    // FS-288: a panic inside the run

    #[test]
    #[ignore = "FS-288"]
    fn catch_panic_gives_the_value_when_nothing_panics() {
        assert_eq!(catch_panic(|| 6 * 7), Ok(42));
    }

    #[test]
    #[ignore = "FS-288"]
    fn catch_panic_gives_the_message_of_a_panic() {
        // A literal message is a &str payload; a formatted one, a String.
        assert_eq!(
            catch_panic(|| -> u8 { panic!("index out of bounds") }),
            Err("index out of bounds".to_owned())
        );
        let (index, len) = (5, 3);
        assert_eq!(
            catch_panic(|| -> u8 { panic!("the index is {index} but the length is {len}") }),
            Err("the index is 5 but the length is 3".to_owned())
        );
        // An assertion's message has line breaks; they stay, for the log's writer to escape.
        let (left, right) = (1, 2);
        let message = catch_panic(|| assert_eq!(left, right)).expect_err("the assertion fails");
        assert!(
            message.starts_with("assertion `left == right` failed\n  left: 1"),
            "{message:?}"
        );
    }

    #[test]
    #[ignore = "FS-288"]
    fn catch_panic_gives_a_text_for_a_panic_without_a_message() {
        assert_eq!(
            catch_panic(|| -> u8 { std::panic::panic_any(42_u32) }),
            Err("a panic without a message".to_owned())
        );
    }

    #[test]
    #[ignore = "FS-288"]
    fn a_panic_gives_the_error_with_its_cause_fix_and_log_file() {
        let log = PathBuf::from("runs")
            .join("20261225T101530Z")
            .join(LOG_FILE);
        assert_eq!(
            panic_lines("index out of bounds", &log),
            [
                format!(
                    "error [cli.run.panic]: the run stopped at an internal error in FormSim: \
                     index out of bounds. Fix: report it as a bug in FormSim, with the log file \
                     {}; the results file is readable up to the last state written",
                    log.display()
                ),
                format!("  in {}", log.display()),
            ]
        );
        // On stderr, a message's line breaks are escaped, as every line from outside is.
        let lines = panic_lines("left\nright", &log);
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert!(lines[0].contains("FormSim: left\\nright. Fix"), "{lines:?}");
    }
}
