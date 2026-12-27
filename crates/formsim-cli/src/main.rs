//! `formsim`, FormSim's headless runner: `formsim run <PROJECT> [--threads <N>] [--quiet]` runs
//! a project through formsim-api, the only FormSim crate it uses (R-API-01), and writes the
//! results and the log into a new run folder, `runs/<timestamp>/` in the project folder
//! (R-API-02).
//!
//! Where its output goes:
//!
//! - stdout: the run folder's path, once the run's log file is open and before the run starts,
//!   and nothing else, so that a script can read it; nothing when the log file cannot be
//!   created. clap's help and version also go there.
//! - stderr: the progress, the diagnostics, each with its message ID, cause and fix (R-UX-01),
//!   the line after the run, and clap's usage errors.
//! - `log.txt` in the run folder: the run's log, formsim-api's lines through `tracing`.
//!
//! The exit status, for scripts:
//!
//! - 0, [`SUCCESS`]: the run completed, or the help or the version was printed;
//! - 1, [`RUN_FAILED`]: the run started and did not complete; its results are readable up to
//!   where it stopped, unless the results file could not be created;
//! - 2, [`NOT_STARTED`]: no run started: a usage error, a project that the facade refused, or a
//!   log file that could not be created. No results file was written.

use std::ffi::OsString;
use std::io::Write;
use std::process::ExitCode;

mod args;
mod output;
mod run;

/// The exit status of a run that completed, and of `--help` and `--version`.
pub(crate) const SUCCESS: u8 = 0;

/// The exit status of a run that started and did not complete.
pub(crate) const RUN_FAILED: u8 = 1;

/// The exit status when no run started, the exit code of clap's usage errors too.
pub(crate) const NOT_STARTED: u8 = 2;

fn main() -> ExitCode {
    ExitCode::from(cli(
        std::env::args_os(),
        &mut std::io::stdout(),
        &mut std::io::stderr(),
    ))
}

/// The command line: parses `args`, the program's name first ([`args::parse`]), runs the
/// command ([`run::run`]) with `stdout` and `stderr`, and returns the exit status.
///
/// When clap returns an error, `--help` and `--version` among them, its message
/// (`clap::Error::render`, plain text: the crate has no colours) goes line by line, each line
/// with its control characters escaped ([`output::escape_controls`]), to stdout if the error's
/// `use_stderr()` is false (the help and the version) and to stderr otherwise (the usage
/// errors, which repeat the arguments); the status is the error's `exit_code()`, 0 or 2.
///
/// Errors in writing to stdout or stderr are ignored.
pub(crate) fn cli<I, T>(
    args: I,
    stdout: &mut (dyn Write + Send),
    stderr: &mut (dyn Write + Send),
) -> u8
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    match args::parse(args) {
        Ok(args::Command::Run(run_args)) => run::run(&run_args, stdout, stderr),
        Err(error) => {
            // clap's help and version go to stdout, its usage errors to stderr.
            let out: &mut (dyn Write + Send) = if error.use_stderr() { stderr } else { stdout };
            for line in error.render().to_string().lines() {
                let _ = writeln!(out, "{}", output::escape_controls(line));
            }
            u8::try_from(error.exit_code()).unwrap_or(NOT_STARTED)
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};

    use formsim_api::strings::cli;
    use formsim_api::{Location, Severity};

    use super::*;

    /// `text` with every run of whitespace made one space, as in `args`'s tests.
    fn words(text: &str) -> String {
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// The status, stdout and stderr of the command line `args`.
    fn call(args: &[&str]) -> (u8, String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = cli(args.iter().copied(), &mut out, &mut err);
        let text = |bytes: Vec<u8>| String::from_utf8(bytes).expect("the output is UTF-8");
        (status, text(out), text(err))
    }

    /// Whether `help` keeps clap's lines: several, and no newline written as `\n`, which a
    /// message escaped as one line would show.
    fn has_its_lines(help: &str) -> bool {
        help.lines().count() > 3 && !help.contains("\\n")
    }

    /// A writer whose every write and flush fails, as a closed pipe or a full disk does.
    struct Failing;

    impl Write for Failing {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("the reader is gone"))
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Err(std::io::Error::other("the reader is gone"))
        }
    }

    #[test]
    fn clap_messages_go_to_stdout_or_stderr_with_their_status() {
        let (status, out, err) = call(&["formsim", "--help"]);
        assert_eq!(status, SUCCESS);
        assert!(words(&out).contains(&words(cli::ABOUT.text)), "{out}");
        assert!(has_its_lines(&out), "{out}");
        assert_eq!(err, "");

        let (status, out, err) = call(&["formsim", "--version"]);
        assert_eq!(status, SUCCESS);
        assert_eq!(out, format!("formsim {}\n", env!("CARGO_PKG_VERSION")));
        assert_eq!(err, "");

        // No arguments: the help, on stderr, as a usage error.
        let (status, out, err) = call(&["formsim"]);
        assert_eq!(status, NOT_STARTED);
        assert_eq!(out, "");
        assert!(words(&err).contains(&words(cli::ABOUT.text)), "{err}");
        assert!(has_its_lines(&err), "{err}");

        // A usage error repeats the argument, with its control characters escaped.
        let (status, out, err) = call(&["formsim", "run", "dome", "--threads", "\u{1b}[31m"]);
        assert_eq!(status, NOT_STARTED);
        assert_eq!(out, "");
        assert!(!err.contains('\u{1b}'), "{err:?}");
        assert!(err.contains("\\u{1b}[31m"), "{err}");
    }

    #[test]
    fn errors_in_writing_the_output_are_ignored() {
        // The version on stdout, a usage error on stderr, and a project that is refused before
        // the run: the statuses are those of the commands, whatever the writes give.
        assert_eq!(
            cli(["formsim", "--version"], &mut Failing, &mut Failing),
            SUCCESS
        );
        assert_eq!(
            cli(["formsim", "run"], &mut Failing, &mut Failing),
            NOT_STARTED
        );
        let missing = std::env::temp_dir()
            .join("formsim-cli-unit")
            .join(format!("no-such-project-{}", std::process::id()));
        assert!(!missing.exists());
        let args = [
            OsString::from("formsim"),
            OsString::from("run"),
            missing.into(),
        ];
        assert_eq!(cli(args, &mut Failing, &mut Failing), NOT_STARTED);
    }

    #[test]
    fn every_entry_of_the_cli_section_is_used() {
        // Every way the command line shows something: the help's descriptions, a diagnostic's
        // lines with each kind of location, its own error, a progress line and the lines after
        // a run. The recording is shared by the whole test process, so that a test that runs
        // at the same time only adds IDs.
        let _ = args::command();
        let mut location = Location::default();
        location.file = Some(PathBuf::from("formsim-project.json"));
        location.line = Some(3);
        location.column = Some(7);
        let message = "a cause. Fix: a fix";
        let _ = output::lines(Severity::Error, "api.read.syntax", message, &location);
        location.column = None;
        let _ = output::lines(Severity::Warning, "api.read.syntax", message, &location);
        location.line = None;
        let _ = output::lines(Severity::Error, "api.stl.not_found", message, &location);
        let file = Path::new("runs/20261225T101530Z/log.txt");
        let _ = output::error_lines(
            cli::LOG_CREATE,
            &[("file", &file.display()), ("error", &"access denied")],
            Some(file),
        );
        let _ = output::ProgressLines::default().line(0.0, 1.0);
        let _ = output::completed_line(840, 0.00035, 21, 2.85e-4);
        let _ = output::cancelled_line(120, 0.0012, 7);
        // The entries of FS-280, FS-287 and FS-288, rendered here directly: the tests of their
        // helpers compare those helpers' lines with the tasks' texts.
        let folder = Path::new("runs/20261225T101530Z");
        let _ = output::error_lines(
            cli::FOLDER_WRITE,
            &[
                ("folder", &folder.display()),
                ("error", &"the pipe is closed"),
            ],
            Some(folder),
        );
        let _ = output::text(
            cli::LOG_WRITE,
            &[("file", &file.display()), ("error", &"the disk is full")],
        );
        let _ = output::fix(cli::LOG_WRITE, &[]);
        let _ = output::error_lines(
            cli::RUN_PANIC,
            &[("message", &"a panic"), ("file", &file.display())],
            Some(file),
        );
        let _ = output::text(cli::RUN_PANIC_NO_MESSAGE, &[]);

        let used = output::take_used();
        let section: BTreeSet<&str> = cli::ENTRIES.iter().map(|entry| entry.id).collect();
        let unused: Vec<&str> = section.difference(&used).copied().collect();
        assert!(
            unused.is_empty(),
            "entries of the CLI section that formsim-cli does not render: {unused:?}"
        );
        let foreign: Vec<&str> = used.difference(&section).copied().collect();
        assert!(
            foreign.is_empty(),
            "rendered entries that are not in the CLI section: {foreign:?}"
        );
    }
}
