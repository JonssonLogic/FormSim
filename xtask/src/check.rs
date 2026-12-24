//! `cargo xtask check`: the gate every change must pass, locally and in CI.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::time::Instant;

use crate::Result;
use crate::util::{cargo, workspace_root};

struct Step {
    name: &'static str,
    args: &'static [&'static str],
    env: &'static [(&'static str, &'static str)],
    fix: &'static str,
}

const STEPS: &[Step] = &[
    Step {
        name: "fmt",
        args: &["fmt", "--all", "--check"],
        env: &[],
        fix: "run `cargo fmt --all`",
    },
    Step {
        name: "clippy",
        args: &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--all-features",
            "--locked",
            "--",
            "-D",
            "warnings",
        ],
        env: &[],
        fix: "fix the warnings above; `--locked` also fails when Cargo.lock is out of date",
    },
    Step {
        name: "test",
        args: &["test", "--workspace", "--all-features", "--locked"],
        env: &[],
        fix: "fix the failing tests above",
    },
    Step {
        name: "doc",
        args: &[
            "doc",
            "--workspace",
            "--no-deps",
            "--all-features",
            "--locked",
        ],
        env: &[("RUSTDOCFLAGS", "-D warnings")],
        fix: "fix the documentation warnings above",
    },
    Step {
        name: "deny",
        args: &["deny", "--locked", "check"],
        env: &[],
        fix: "see deny.toml; a dependency with a licence outside the allowed list needs an ADR",
    },
];

/// Runs every step, even after a failure, so one run shows all the problems.
///
/// Without arguments each step's output streams as it runs. With `--quiet` (or `-q`) a passing
/// step prints one line and a failing step prints its output in full.
pub fn run(args: &[String]) -> Result {
    let mode = parse_args(args)?;
    run_steps(
        STEPS,
        mode,
        step_command,
        &log_folder(),
        &mut io::stdout(),
        &mut io::stderr(),
    )
}

/// Runs `steps` in order, every one even after a failure, and writes xtask's own lines to
/// `out` and `err`. `command` builds each step's process. In quiet mode each step's output
/// also goes to its two log files in `logs` as it arrives (FS-012).
///
/// `run` calls it after [`parse_args`], with [`STEPS`], [`step_command`], [`log_folder`] and
/// standard output and standard error.
///
/// For each step, in order:
///
/// 1. In [`Mode::Stream`], the header `\n== xtask check: <name> ==\n` on `out`.
/// 2. `out` and then `err` are flushed, in both modes. In stream mode the step writes to the
///    terminal directly, past `out` and `err`, so without the flush a header could appear after
///    the step's output.
/// 3. The step runs: in [`Mode::Stream`] with [`run_step`]; in [`Mode::Quiet`] with
///    [`run_logged_step`], given `logs` and the step's name.
/// 4. The step's lines, where `<t>` is the time from just before `command(step)` to the step's
///    end, in seconds, `as_secs_f32` written with `{:.1}`:
///    - a step that passed: `-- <name>: ok (<t> s)\n` on `out`;
///    - a step that ran and failed: first its [`Outcome::output`], on `err` in stream mode and on
///      `out` in quiet mode; then `-- <name>: FAILED (<t> s, <status>); <fix>\n` on `out`, where
///      `<status>` is [`Outcome::status`] as `Display` writes it: `exit code: 3` or
///      `exit code: 0xc0000005` on Windows, `exit status: 3` or `signal: 9 (SIGKILL)` on Unix,
///      which a text built from `ExitStatus::code` does not match;
///    - a step without a status, whose program could not start, whose log files could not be
///      created, or whose wait failed (the last case did start): first the reason, its
///      [`Outcome::output`], where the output of a step that ran would go; then
///      `-- <name>: FAILED (<t> s); it did not run: see the reason above\n` on `out`, with no fix
///      of its own, as nothing ran (the owner's decision of 2026-12-24).
///
/// So in quiet mode a passing step writes only its `ok` line, whatever it printed, and nothing
/// goes on `err`.
///
/// After the last step, stream mode writes an empty line, `\n`, on `out`. Then:
///
/// - if every step passed, `xtask check: all <n> steps passed\n` on `out`, with `<n>` the
///   number of `steps`, and the result is `Ok(())`;
/// - otherwise there is no summary line, and the result is
///   `Err("xtask check failed in: <names>")`, with the failed steps' names in the order they
///   ran, separated by `, `.
///
/// Last, `out` and then `err` are flushed once more, so that a line still held by a buffering
/// writer is written before the result is returned.
///
/// A write or flush on `out` or `err` that fails ends the run at once, with
/// `Err("could not write the output: <error>")`: no further step starts, and nothing more is
/// written.
///
/// `logs` is the folder of quiet mode's log files: [`log_folder`] in `run`, and a folder of
/// their own in the tests (FS-012's pitfalls say why). Stream mode leaves it alone: it creates
/// no folder and writes no file.
fn run_steps(
    steps: &[Step],
    mode: Mode,
    command: impl Fn(&Step) -> Command,
    logs: &Path,
    out: &mut impl Write,
    err: &mut impl Write,
) -> Result {
    let mut failed = Vec::new();
    for step in steps {
        if mode == Mode::Stream {
            writeln!(out, "\n== xtask check: {} ==", step.name).map_err(write_error)?;
        }
        out.flush().map_err(write_error)?;
        err.flush().map_err(write_error)?;
        let start = Instant::now();
        let outcome = match mode {
            Mode::Stream => run_step(&mut command(step), mode),
            Mode::Quiet => run_logged_step(&mut command(step), logs, step.name),
        };
        let seconds = start.elapsed().as_secs_f32();
        if outcome.passed {
            writeln!(out, "-- {}: ok ({seconds:.1} s)", step.name).map_err(write_error)?;
            continue;
        }
        match mode {
            Mode::Stream => err.write_all(outcome.output.as_bytes()),
            Mode::Quiet => out.write_all(outcome.output.as_bytes()),
        }
        .map_err(write_error)?;
        match outcome.status {
            Some(status) => writeln!(
                out,
                "-- {}: FAILED ({seconds:.1} s, {status}); {}",
                step.name, step.fix
            ),
            None => writeln!(
                out,
                "-- {}: FAILED ({seconds:.1} s); it did not run: see the reason above",
                step.name
            ),
        }
        .map_err(write_error)?;
        failed.push(step.name);
    }
    if mode == Mode::Stream {
        writeln!(out).map_err(write_error)?;
    }
    if failed.is_empty() {
        writeln!(out, "xtask check: all {} steps passed", steps.len()).map_err(write_error)?;
    }
    // The last lines may sit in a buffering writer: flush them, so that a failure shows here.
    out.flush().map_err(write_error)?;
    err.flush().map_err(write_error)?;
    if failed.is_empty() {
        Ok(())
    } else {
        Err(format!("xtask check failed in: {}", failed.join(", ")))
    }
}

/// The error of a write or flush on xtask's own output that failed.
fn write_error(e: io::Error) -> String {
    format!("could not write the output: {e}")
}

/// The process of one of [`STEPS`]: [`cargo`], which runs in the workspace root, with the step's
/// arguments in their order and its environment variables. `run` passes it to [`run_steps`]. The
/// doc step's `RUSTDOCFLAGS` is what makes documentation warnings fail.
fn step_command(step: &Step) -> Command {
    let mut command = cargo();
    command.args(step.args);
    for (key, value) in step.env {
        command.env(key, value);
    }
    command
}

/// The folder of quiet mode's log files (FS-012): `target/xtask-check` in the workspace root.
/// It does not follow `CARGO_TARGET_DIR`, so each worktree has its own files. `run` passes it to
/// [`run_steps`], which passes it to [`run_logged_step`] in quiet mode.
fn log_folder() -> PathBuf {
    workspace_root().join("target").join("xtask-check")
}

/// How `cargo xtask check` shows the output of its steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Each step's output streams to the terminal as it runs: the default, and what CI uses.
    Stream,
    /// Each step's output is captured: a passing step shows as one line, and a failing step
    /// with its output in full. The output also goes to the step's two log files as it arrives.
    Quiet,
}

/// What one step left behind.
#[derive(Debug)]
struct Outcome {
    /// Whether the step passed.
    passed: bool,
    /// The step's exit status, or `None` when its status is unknown or it did not run: its program
    /// could not be started, its log files could not be created, or the wait for it failed.
    /// [`run_steps`] writes it on the FAILED line; without it, the line says that the step did not
    /// run.
    status: Option<ExitStatus>,
    /// In [`Mode::Quiet`], the step's standard output followed by its standard error. Instead,
    /// the reason when the step did not run or its output could not be read back:
    /// `could not start <program>: <error>` in both modes; in quiet mode also
    /// `could not create <path>: <error>`, `could not wait for <program>: <error>` or
    /// `could not read <path>: <error>`. Otherwise empty.
    /// Each non-empty part ends with a newline: one is added where it is missing, and an empty
    /// part adds nothing. The caller of [`run_step`] or [`run_logged_step`] writes `output`
    /// before the FAILED line whenever the step failed, in both modes.
    output: String,
}

/// Reads the arguments of `cargo xtask check`. No arguments give [`Mode::Stream`]; one
/// `--quiet` or `-q` gives [`Mode::Quiet`]. Anything else, a repeated flag included, fails with
/// ``"`check` accepts only `--quiet` or `-q` (got `<arg>`)"``, naming the first argument that is
/// not accepted.
fn parse_args(args: &[String]) -> Result<Mode> {
    let Some(first) = args.first() else {
        return Ok(Mode::Stream);
    };
    // The first argument may be the flag; whatever follows it is unexpected.
    let unexpected = if first == "--quiet" || first == "-q" {
        match args.get(1) {
            None => return Ok(Mode::Quiet),
            Some(extra) => extra,
        }
    } else {
        first
    };
    Err(format!(
        "`check` accepts only `--quiet` or `-q` (got `{unexpected}`)"
    ))
}

/// Runs `command` and returns its [`Outcome`]. It prints nothing itself: the timing and the `--`
/// lines belong to its caller.
///
/// - [`Mode::Stream`]: `Command::status`; the child inherits xtask's standard output and standard
///   error, so nothing is captured.
/// - [`Mode::Quiet`]: `Command::output`; standard output, then standard error, each decoded with
///   `String::from_utf8_lossy`.
///
/// A program that cannot be started is a failed step whose output is
/// `could not start <program>: <error>`, and which has no status.
fn run_step(command: &mut Command, mode: Mode) -> Outcome {
    let could_not_start = |command: &Command, e: std::io::Error| Outcome {
        passed: false,
        status: None,
        output: format!("could not start {}: {e}\n", command.get_program().display()),
    };
    match mode {
        Mode::Stream => match command.status() {
            Ok(status) => Outcome {
                passed: status.success(),
                status: Some(status),
                output: String::new(),
            },
            Err(e) => could_not_start(command, e),
        },
        Mode::Quiet => match command.output() {
            Ok(captured) => Outcome {
                passed: captured.status.success(),
                status: Some(captured.status),
                output: joined_output(&captured.stdout, &captured.stderr),
            },
            Err(e) => could_not_start(command, e),
        },
    }
}

/// Runs `command`, the process of the step named `step`, in [`Mode::Quiet`] with its standard
/// output and standard error going straight to `<logs>/<step>-stdout.txt` and
/// `<logs>/<step>-stderr.txt`, and returns its [`Outcome`] (FS-012). The operating system writes
/// the files as the output arrives, so after a hang or Ctrl+C they hold the output up to that
/// moment.
///
/// 1. Create `logs` with `std::fs::create_dir_all`, as it or its parents may be missing.
/// 2. Create the standard-output file, then the standard-error file, each empty: a file left
///    by an earlier run is truncated.
/// 3. Start `command` with the two files as its standard output and standard error, and with
///    `Stdio::null()` as its standard input, as `Command::output` gives in [`run_step`]. Wait
///    for it to exit.
/// 4. Only then read both files back as bytes, from their paths: not through a handle kept from
///    step 2, which still reads a file that has been deleted. Join them with [`joined_output`].
///    So the output is byte for byte what [`run_step`] gives in [`Mode::Quiet`], and output that
///    is not UTF-8 is decoded lossily, as there (`fs::read_to_string` would fail it). So is the
///    rest of the [`Outcome`]: `passed` from the exit status, and `status` the exit status.
///
/// A failure fails the step and ends it at once:
///
/// - The folder or a file cannot be created: the output is `could not create <path>: <error>\n`,
///   with the path as `Path::display` writes it (`logs` itself for the folder), and the status is
///   `None`, so the step's FAILED line says that it did not run. `command` does not start.
/// - The program cannot start: `could not start <program>: <error>\n` and `None`, as in
///   [`run_step`]. Its two files stay, empty.
/// - The wait for the program fails: `could not wait for <program>: <error>\n` and `None`. Its
///   status is unknown, so the FAILED line says that the step did not run, although it started.
///   Its output stays in its two files and is not read back.
/// - A file cannot be read back: `could not read <path>: <error>\n`, for the first such file
///   only, the standard-output file before the standard-error file. The step ran, so `status`
///   is its exit status, and `passed` is false even when it exited with 0: its FAILED line gives
///   the status, `exit code: 0` for example, and the step's fix. Never read such a file as
///   empty, which would report the step as passed.
///
/// FS-010's tests still call [`run_step`] with [`Mode::Quiet`], so its capture through pipes
/// stays as it is.
fn run_logged_step(command: &mut Command, logs: &Path, step: &str) -> Outcome {
    let failed = |output: String| Outcome {
        passed: false,
        status: None,
        output,
    };
    if let Err(e) = fs::create_dir_all(logs) {
        return failed(format!("could not create {}: {e}\n", logs.display()));
    }
    let stdout_path = logs.join(format!("{step}-stdout.txt"));
    let stderr_path = logs.join(format!("{step}-stderr.txt"));
    let stdout_file = match File::create(&stdout_path) {
        Ok(file) => file,
        Err(e) => return failed(format!("could not create {}: {e}\n", stdout_path.display())),
    };
    let stderr_file = match File::create(&stderr_path) {
        Ok(file) => file,
        Err(e) => return failed(format!("could not create {}: {e}\n", stderr_path.display())),
    };
    command
        .stdin(Stdio::null())
        .stdout(stdout_file)
        .stderr(stderr_file);
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(e) => {
            return failed(format!(
                "could not start {}: {e}\n",
                command.get_program().display()
            ));
        }
    };
    // Drop the parent's copies of the files, so that only the child holds them.
    command.stdout(Stdio::null()).stderr(Stdio::null());
    // The step started, but a failed wait leaves its status unknown: `None`, so its FAILED line
    // says that it did not run until FS-268 gives this case a line of its own.
    let status = match child.wait() {
        Ok(status) => status,
        Err(e) => {
            return failed(format!(
                "could not wait for {}: {e}\n",
                command.get_program().display()
            ));
        }
    };
    // Read back by path, after the child has exited; a file that cannot be read fails the step.
    let read_back = |path: &Path| {
        fs::read(path).map_err(|e| Outcome {
            passed: false,
            status: Some(status),
            output: format!("could not read {}: {e}\n", path.display()),
        })
    };
    let stdout = match read_back(&stdout_path) {
        Ok(bytes) => bytes,
        Err(outcome) => return outcome,
    };
    let stderr = match read_back(&stderr_path) {
        Ok(bytes) => bytes,
        Err(outcome) => return outcome,
    };
    Outcome {
        passed: status.success(),
        status: Some(status),
        output: joined_output(&stdout, &stderr),
    }
}

/// The captured standard output followed by the standard error, each decoded with
/// `String::from_utf8_lossy`. A non-empty part that lacks a final newline gets one; an empty part
/// adds nothing.
fn joined_output(stdout: &[u8], stderr: &[u8]) -> String {
    let mut output = String::new();
    for part in [stdout, stderr] {
        if part.is_empty() {
            continue;
        }
        output.push_str(&String::from_utf8_lossy(part));
        if !output.ends_with('\n') {
            output.push('\n');
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::cell::RefCell;
    use std::ffi::OsStr;
    use std::fs::{self, File, OpenOptions};
    use std::process::Stdio;
    use std::rc::Rc;
    use std::thread::{self, JoinHandle};
    use std::time::Duration;

    use regex::Regex;

    fn strings(args: &[&str]) -> Vec<String> {
        args.iter().map(|arg| arg.to_string()).collect()
    }

    /// A command that runs `script` in the platform's shell.
    fn shell(script: &str) -> Command {
        let (program, flag) = if cfg!(windows) {
            ("cmd", "/C")
        } else {
            ("sh", "-c")
        };
        let mut command = Command::new(program);
        command.args([flag, script]);
        command
    }

    #[test]
    fn no_arguments_stream() {
        assert_eq!(parse_args(&[]), Ok(Mode::Stream));
    }

    #[test]
    fn quiet_flags() {
        assert_eq!(parse_args(&strings(&["--quiet"])), Ok(Mode::Quiet));
        assert_eq!(parse_args(&strings(&["-q"])), Ok(Mode::Quiet));
    }

    #[test]
    fn other_arguments_are_rejected_by_name() {
        let cases: [(&[&str], &str); 4] = [
            (&["--loud"], "--loud"),
            (&["--quiet", "--quiet"], "--quiet"),
            (&["-q", "extra"], "extra"),
            (&[""], ""),
        ];
        for (args, unexpected) in cases {
            assert_eq!(
                parse_args(&strings(args)),
                Err(format!(
                    "`check` accepts only `--quiet` or `-q` (got `{unexpected}`)"
                )),
                "arguments {args:?}"
            );
        }
    }

    #[test]
    fn quiet_step_that_passes_is_captured() {
        let outcome = run_step(cargo().arg("--version"), Mode::Quiet);
        assert!(outcome.passed, "{outcome:?}");
        assert!(outcome.output.contains("cargo "), "{}", outcome.output);
    }

    #[test]
    fn quiet_step_that_fails_keeps_its_error() {
        let outcome = run_step(cargo().arg("no-such-subcommand"), Mode::Quiet);
        assert!(!outcome.passed, "{outcome:?}");
        assert!(
            outcome.output.contains("no-such-subcommand"),
            "{}",
            outcome.output
        );
    }

    #[test]
    fn quiet_step_that_fails_shows_stdout_then_stderr() {
        // The script writes standard error first, so a swapped or merged capture fails.
        let script = if cfg!(windows) {
            ">&2 echo err-text& echo out-text& exit 1"
        } else {
            "echo err-text >&2; echo out-text; exit 1"
        };
        let outcome = run_step(&mut shell(script), Mode::Quiet);
        assert!(!outcome.passed, "{outcome:?}");
        let out = outcome
            .output
            .find("out-text")
            .expect("standard output kept");
        let err = outcome
            .output
            .find("err-text")
            .expect("standard error kept");
        assert!(out < err, "{}", outcome.output);
        assert!(outcome.output.ends_with('\n'), "{:?}", outcome.output);
    }

    #[test]
    fn quiet_output_without_final_newline_gets_one_per_part() {
        // Standard output and standard error both lack a final newline.
        let script = if cfg!(windows) {
            "<nul set /p=out-text& <nul set /p=err-text>&2& exit 1"
        } else {
            "printf out-text; printf err-text >&2; exit 1"
        };
        let outcome = run_step(&mut shell(script), Mode::Quiet);
        assert!(!outcome.passed, "{outcome:?}");
        assert_eq!(outcome.output, "out-text\nerr-text\n");
    }

    #[test]
    fn quiet_empty_standard_error_adds_no_blank_line() {
        let script = if cfg!(windows) {
            "<nul set /p=out-text& exit 0"
        } else {
            "printf out-text"
        };
        let outcome = run_step(&mut shell(script), Mode::Quiet);
        assert!(outcome.passed, "{outcome:?}");
        assert_eq!(outcome.output, "out-text\n");
    }

    #[test]
    fn joined_output_decodes_invalid_utf8_lossily() {
        assert_eq!(joined_output(b"\xffbad\n", b""), "\u{fffd}bad\n");
        assert_eq!(joined_output(b"", b"bad\xfe"), "bad\u{fffd}\n");
    }

    #[test]
    fn joined_output_puts_stdout_first_and_ends_each_part_with_a_newline() {
        assert_eq!(joined_output(b"out", b"err"), "out\nerr\n");
        assert_eq!(joined_output(b"out\n", b"err\n"), "out\nerr\n");
        assert_eq!(joined_output(b"out", b""), "out\n");
        assert_eq!(joined_output(b"", b"err"), "err\n");
        assert_eq!(joined_output(b"", b""), "");
    }

    #[test]
    fn stream_step_that_fails_is_a_failure() {
        let outcome = run_step(&mut shell("exit 1"), Mode::Stream);
        assert!(!outcome.passed, "{outcome:?}");
        assert_eq!(outcome.output, "");
    }

    #[test]
    fn stream_step_is_not_captured() {
        let outcome = run_step(cargo().arg("--version"), Mode::Stream);
        assert!(outcome.passed, "{outcome:?}");
        assert_eq!(outcome.output, "");
    }

    #[test]
    fn program_that_cannot_start_fails_with_the_reason() {
        for mode in [Mode::Stream, Mode::Quiet] {
            let outcome = run_step(&mut Command::new("formsim-no-such-program"), mode);
            assert!(!outcome.passed, "{mode:?}");
            assert!(
                outcome.output.contains("could not start"),
                "{mode:?}: {}",
                outcome.output
            );
            let reason = Command::new("formsim-no-such-program")
                .status()
                .unwrap_err()
                .to_string();
            assert!(
                outcome.output.contains(&reason),
                "{mode:?}: {}",
                outcome.output
            );
        }
    }

    // FS-011 and FS-012: `run_steps` with fake steps, and the log files.

    /// A program that does not exist: the fake step that cannot start.
    const NO_SUCH_PROGRAM: &str = "formsim-no-such-program";

    /// The end of a line that `echo` writes.
    const NL: &str = if cfg!(windows) { "\r\n" } else { "\n" };

    /// Passes, writing `pass-err` on standard error, then `pass-out` on standard output.
    const PASS_SCRIPT: &str = if cfg!(windows) {
        ">&2 echo pass-err& echo pass-out& exit 0"
    } else {
        "echo pass-err >&2; echo pass-out"
    };

    /// Fails with exit code 3, writing `fail-err` on standard error, then `fail-out` on standard
    /// output: the reverse of the order in which quiet mode prints them, so a swap shows.
    const FAIL_SCRIPT: &str = if cfg!(windows) {
        ">&2 echo fail-err& echo fail-out& exit 3"
    } else {
        "echo fail-err >&2; echo fail-out; exit 3"
    };

    const PASS: Step = fake("pass", &[PASS_SCRIPT], "fix-pass");
    const FAIL: Step = fake("fail", &[FAIL_SCRIPT], "fix-fail");
    const MISSING: Step = fake("missing", &[], "fix-missing");

    /// The end of the FAILED line of a step that did not run, in place of its fix (the owner's
    /// decision of 2026-12-24).
    const DID_NOT_RUN: &str = "it did not run: see the reason above";

    /// A fake step for [`fake_command`]. Its one argument is a script for the platform's shell;
    /// without one, it stands for a program that does not exist.
    const fn fake(name: &'static str, args: &'static [&'static str], fix: &'static str) -> Step {
        Step {
            name,
            args,
            env: &[],
            fix,
        }
    }

    /// The process of a fake step.
    fn fake_command(step: &Step) -> Command {
        match step.args {
            [script] => shell(script),
            _ => Command::new(NO_SUCH_PROGRAM),
        }
    }

    /// The process of a fake step, run in `folder`.
    fn fake_command_in(folder: &Path) -> impl Fn(&Step) -> Command + '_ {
        move |step| {
            let mut command = fake_command(step);
            command.current_dir(folder);
            command
        }
    }

    /// The exit status that `script` gives. The expected FAILED lines take their status from
    /// it, as its text differs between Windows and Unix.
    fn status_of(script: &str) -> ExitStatus {
        shell(script)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("the shell starts")
    }

    /// What `run_steps` writes for the fake step that cannot start.
    fn could_not_start() -> String {
        let error = Command::new(NO_SUCH_PROGRAM).status().unwrap_err();
        format!("could not start {NO_SUCH_PROGRAM}: {error}\n")
    }

    /// `bytes` as text, with each `(<seconds> s` written as `(<t> s`. Only one decimal matches,
    /// as `run_steps` writes the seconds with `{:.1}`.
    fn masked(bytes: &[u8]) -> String {
        let text = String::from_utf8(bytes.to_vec()).expect("UTF-8 output");
        Regex::new(r"\(\d+\.\d s")
            .expect("a valid pattern")
            .replace_all(&text, "(<t> s")
            .into_owned()
    }

    /// The text of the file at `path`.
    fn read(path: &Path) -> String {
        fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    /// The names of the entries of `folder`, sorted.
    fn names_in(folder: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(folder)
            .unwrap_or_else(|e| panic!("{}: {e}", folder.display()))
            .map(|entry| {
                entry
                    .expect("an entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        names.sort();
        names
    }

    /// A folder of the test's own under the system's temporary folder, removed when dropped.
    /// The tests never use `target/xtask-check` (FS-012's pitfalls), and the process ID in the
    /// name keeps apart the runs of other worktrees.
    struct TestFolder(PathBuf);

    impl TestFolder {
        fn new(test: &str) -> Self {
            let name = format!("formsim-xtask-{}-{test}", std::process::id());
            let path = std::env::temp_dir().join(name);
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("the test's folder");
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }

        fn join(&self, name: &str) -> PathBuf {
            self.0.join(name)
        }
    }

    impl Drop for TestFolder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// What `run_steps` wrote on `out` and `err`, with the seconds masked, and its result.
    struct Ran {
        out: String,
        err: String,
        result: Result,
    }

    /// Runs `steps`, each one's process from `command`, with `logs` as the log folder.
    fn run_with(
        steps: &[Step],
        mode: Mode,
        command: impl Fn(&Step) -> Command,
        logs: &Path,
    ) -> Ran {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let result = run_steps(steps, mode, command, logs, &mut out, &mut err);
        Ran {
            out: masked(&out),
            err: masked(&err),
            result,
        }
    }

    /// Runs the fake `steps` with `logs` as the log folder.
    fn run_fake(steps: &[Step], mode: Mode, logs: &Path) -> Ran {
        run_with(steps, mode, fake_command, logs)
    }

    #[test]
    fn stream_mode_writes_the_headers_the_result_lines_and_a_final_empty_line() {
        let folder = TestFolder::new("stream-mode");
        let fail = status_of(FAIL_SCRIPT);
        assert_eq!(fail.code(), Some(3));
        let ran = run_fake(&[PASS, FAIL, MISSING], Mode::Stream, &folder.join("logs"));
        assert_eq!(
            ran.out,
            format!(
                "\n== xtask check: pass ==\n\
                 -- pass: ok (<t> s)\n\
                 \n== xtask check: fail ==\n\
                 -- fail: FAILED (<t> s, {fail}); fix-fail\n\
                 \n== xtask check: missing ==\n\
                 -- missing: FAILED (<t> s); {DID_NOT_RUN}\n\
                 \n"
            )
        );
        assert_eq!(ran.err, could_not_start());
        assert_eq!(
            ran.result,
            Err("xtask check failed in: fail, missing".to_string())
        );
    }

    #[test]
    fn quiet_mode_writes_a_failing_steps_output_and_nothing_on_err() {
        let folder = TestFolder::new("quiet-mode");
        let fail = status_of(FAIL_SCRIPT);
        let ran = run_fake(&[PASS, FAIL, MISSING], Mode::Quiet, &folder.join("logs"));
        // The passing step printed output too, and none of it shows.
        assert_eq!(
            ran.out,
            format!(
                "-- pass: ok (<t> s)\n\
                 fail-out{NL}fail-err{NL}\
                 -- fail: FAILED (<t> s, {fail}); fix-fail\n\
                 {}\
                 -- missing: FAILED (<t> s); {DID_NOT_RUN}\n",
                could_not_start()
            )
        );
        assert_eq!(ran.err, "");
        assert_eq!(
            ran.result,
            Err("xtask check failed in: fail, missing".to_string())
        );
    }

    #[test]
    fn when_every_step_passes_the_summary_comes_last_and_the_result_is_ok() {
        let folder = TestFolder::new("all-pass");
        let steps = [
            fake("one", &["exit 0"], "fix-one"),
            fake("two", &["exit 0"], "fix-two"),
            fake("three", &["exit 0"], "fix-three"),
        ];
        let stream = run_fake(&steps, Mode::Stream, &folder.join("logs"));
        assert_eq!(
            stream.out,
            "\n== xtask check: one ==\n-- one: ok (<t> s)\n\
             \n== xtask check: two ==\n-- two: ok (<t> s)\n\
             \n== xtask check: three ==\n-- three: ok (<t> s)\n\
             \nxtask check: all 3 steps passed\n"
        );
        let quiet = run_fake(&steps, Mode::Quiet, &folder.join("logs"));
        assert_eq!(
            quiet.out,
            "-- one: ok (<t> s)\n-- two: ok (<t> s)\n-- three: ok (<t> s)\n\
             xtask check: all 3 steps passed\n"
        );
        for ran in [stream, quiet] {
            assert_eq!(ran.err, "");
            assert_eq!(ran.result, Ok(()));
        }
    }

    #[test]
    fn a_step_that_crashes_without_output_shows_its_exit_status_in_both_modes() {
        // A crash: `Display` writes it as `exit code: 0xc0000005` on Windows and as
        // `signal: 9 (SIGKILL)` on Unix, so a status written by hand from `code()` fails.
        const CRASH: &str = if cfg!(windows) {
            "exit -1073741819"
        } else {
            "kill -9 $$"
        };
        let folder = TestFolder::new("exit-status");
        let status = status_of(CRASH);
        let crashed = if cfg!(windows) {
            Some(0xc000_0005_u32.cast_signed())
        } else {
            None
        };
        assert_eq!(status.code(), crashed, "{status}");
        let steps = [fake("crash", &[CRASH], "fix-crash")];
        let stream = run_fake(&steps, Mode::Stream, &folder.join("logs"));
        assert_eq!(
            stream.out,
            format!(
                "\n== xtask check: crash ==\n\
                 -- crash: FAILED (<t> s, {status}); fix-crash\n\
                 \n"
            )
        );
        let quiet = run_fake(&steps, Mode::Quiet, &folder.join("logs"));
        assert_eq!(
            quiet.out,
            format!("-- crash: FAILED (<t> s, {status}); fix-crash\n")
        );
        for ran in [stream, quiet] {
            assert_eq!(ran.err, "");
            assert_eq!(ran.result, Err("xtask check failed in: crash".to_string()));
        }
    }

    #[test]
    fn every_step_runs_after_a_failure_and_the_error_names_the_failed_steps_in_order() {
        // Not in alphabetical order, so that sorted names would show.
        let folder = TestFolder::new("order");
        let steps = [
            fake("zeta", &["exit 3"], "fix-zeta"),
            fake("alpha", &["exit 0"], "fix-alpha"),
            fake("mid", &[], "fix-mid"),
            fake("beta", &["exit 1"], "fix-beta"),
        ];
        let (three, one) = (status_of("exit 3"), status_of("exit 1"));
        let stream = run_fake(&steps, Mode::Stream, &folder.join("logs"));
        assert_eq!(
            stream.out,
            format!(
                "\n== xtask check: zeta ==\n-- zeta: FAILED (<t> s, {three}); fix-zeta\n\
                 \n== xtask check: alpha ==\n-- alpha: ok (<t> s)\n\
                 \n== xtask check: mid ==\n-- mid: FAILED (<t> s); {DID_NOT_RUN}\n\
                 \n== xtask check: beta ==\n-- beta: FAILED (<t> s, {one}); fix-beta\n\
                 \n"
            )
        );
        assert_eq!(stream.err, could_not_start());
        let quiet = run_fake(&steps, Mode::Quiet, &folder.join("logs"));
        assert_eq!(
            quiet.out,
            format!(
                "-- zeta: FAILED (<t> s, {three}); fix-zeta\n\
                 -- alpha: ok (<t> s)\n\
                 {}-- mid: FAILED (<t> s); {DID_NOT_RUN}\n\
                 -- beta: FAILED (<t> s, {one}); fix-beta\n",
                could_not_start()
            )
        );
        for ran in [stream, quiet] {
            assert_eq!(
                ran.result,
                Err("xtask check failed in: zeta, mid, beta".to_string())
            );
        }
    }

    #[test]
    fn step_command_runs_cargo_in_the_workspace_root_with_the_steps_arguments_and_environment() {
        let expected = cargo();
        for step in STEPS {
            let command = step_command(step);
            assert_eq!(
                command.get_program(),
                expected.get_program(),
                "{}",
                step.name
            );
            assert_eq!(
                command.get_current_dir(),
                Some(workspace_root().as_path()),
                "{}",
                step.name
            );
            let args: Vec<&OsStr> = command.get_args().collect();
            let expected_args: Vec<&OsStr> = step.args.iter().map(OsStr::new).collect();
            assert_eq!(args, expected_args, "{}", step.name);
            let mut envs: Vec<(&OsStr, Option<&OsStr>)> = command.get_envs().collect();
            envs.sort();
            let mut expected_envs: Vec<(&OsStr, Option<&OsStr>)> = step
                .env
                .iter()
                .map(|(key, value)| (OsStr::new(key), Some(OsStr::new(value))))
                .collect();
            expected_envs.sort();
            assert_eq!(envs, expected_envs, "{}", step.name);
        }
        assert!(
            STEPS.iter().any(|step| !step.env.is_empty()),
            "a step sets an environment variable"
        );
    }

    /// A writer that keeps what it is given until it is flushed, then appends it to a file: a
    /// terminal that shows xtask's output only once it is flushed.
    struct Terminal {
        file: PathBuf,
        pending: Vec<u8>,
    }

    impl Write for Terminal {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.pending.extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            appending(&self.file).write_all(&self.pending)?;
            self.pending.clear();
            Ok(())
        }
    }

    /// The file at `path`, opened for appending and created when missing.
    fn appending(path: &Path) -> File {
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    #[test]
    fn stream_mode_flushes_out_and_err_before_each_step_starts() {
        // xtask's lines and the steps' own output meet in one file per stream, as on a terminal,
        // so the files show whether xtask's lines were flushed before the next step wrote.
        const A: &str = if cfg!(windows) {
            "echo a-out& exit 0"
        } else {
            "echo a-out"
        };
        const C: &str = if cfg!(windows) {
            ">&2 echo c-err& echo c-out& exit 3"
        } else {
            "echo c-err >&2; echo c-out; exit 3"
        };
        let folder = TestFolder::new("flush");
        let (out_file, err_file) = (folder.join("out.txt"), folder.join("err.txt"));
        let steps = [
            fake("a", &[A], "fix-a"),
            fake("b", &[], "fix-b"),
            fake("c", &[C], "fix-c"),
        ];
        let command = |step: &Step| {
            let mut command = fake_command(step);
            command
                .stdout(appending(&out_file))
                .stderr(appending(&err_file));
            command
        };
        let mut out = Terminal {
            file: out_file.clone(),
            pending: Vec::new(),
        };
        let mut err = Terminal {
            file: err_file.clone(),
            pending: Vec::new(),
        };
        let logs = folder.join("logs");
        let result = run_steps(&steps, Mode::Stream, command, &logs, &mut out, &mut err);
        out.flush().expect("the rest of out");
        err.flush().expect("the rest of err");
        let failed = status_of(C);
        assert_eq!(
            masked(&fs::read(&out_file).expect("out.txt")),
            format!(
                "\n== xtask check: a ==\na-out{NL}-- a: ok (<t> s)\n\
                 \n== xtask check: b ==\n-- b: FAILED (<t> s); {DID_NOT_RUN}\n\
                 \n== xtask check: c ==\nc-out{NL}-- c: FAILED (<t> s, {failed}); fix-c\n\
                 \n"
            )
        );
        assert_eq!(read(&err_file), format!("{}c-err{NL}", could_not_start()));
        assert_eq!(result, Err("xtask check failed in: b, c".to_string()));
    }

    /// A writer whose every write and flush fails.
    struct Broken;

    impl Write for Broken {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::other("the reader went away"))
        }

        fn flush(&mut self) -> io::Result<()> {
            Err(io::Error::other("the reader went away"))
        }
    }

    #[test]
    fn a_write_that_fails_ends_the_run_at_once_with_the_reason() {
        // The step, if it ran, would leave a file in the test's folder.
        const MARK: &str = if cfg!(windows) {
            "type nul >ran.txt& exit 0"
        } else {
            ": >ran.txt"
        };
        let folder = TestFolder::new("broken-writer");
        let (logs, ran) = (folder.join("logs"), folder.join("ran.txt"));
        let steps = [fake("mark", &[MARK], "fix-mark")];
        let command = fake_command_in(folder.path());
        for mode in [Mode::Stream, Mode::Quiet] {
            for broken in ["out", "err"] {
                let result = if broken == "out" {
                    run_steps(&steps, mode, &command, &logs, &mut Broken, &mut io::sink())
                } else {
                    run_steps(&steps, mode, &command, &logs, &mut io::sink(), &mut Broken)
                };
                assert_eq!(
                    result,
                    Err("could not write the output: the reader went away".to_string()),
                    "{mode:?}, {broken} broken"
                );
                assert!(!ran.exists(), "{mode:?}, {broken} broken: the step ran");
            }
        }
    }

    /// A writer that takes `lines` complete lines and fails every write after them. Its flushes
    /// succeed.
    struct FullAfter {
        lines: usize,
        taken: usize,
    }

    impl Write for FullAfter {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.taken >= self.lines {
                return Err(io::Error::other("the disk is full"));
            }
            self.taken += bytes.iter().filter(|&&byte| byte == b'\n').count();
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// A writer that takes every write and `flushes` flushes, then fails every flush.
    struct FlushFailsAfter {
        flushes: usize,
    }

    impl Write for FlushFailsAfter {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            if self.flushes == 0 {
                return Err(io::Error::other("the reader went away"));
            }
            self.flushes -= 1;
            Ok(())
        }
    }

    const WRITE_ERROR: &str = "could not write the output: the disk is full";

    #[test]
    fn a_write_that_fails_after_any_number_of_lines_fails_the_run() {
        let folder = TestFolder::new("full-writer");
        let logs = folder.join("logs");
        let steps = [
            fake("one", &["exit 0"], "fix-one"),
            fake("two", &["exit 0"], "fix-two"),
        ];
        for mode in [Mode::Stream, Mode::Quiet] {
            // The lines a run that passes writes on `out`: every shorter prefix must fail.
            let all = run_fake(&steps, mode, &logs).out.matches('\n').count();
            assert!(all >= 3, "{mode:?}: {all} lines");
            for lines in 0..all {
                let mut out = FullAfter { lines, taken: 0 };
                let result =
                    run_steps(&steps, mode, fake_command, &logs, &mut out, &mut io::sink());
                assert_eq!(
                    result,
                    Err(WRITE_ERROR.to_string()),
                    "{mode:?}, out full after {lines} of {all} lines"
                );
            }
        }
    }

    #[test]
    fn a_write_on_err_that_fails_fails_the_run_in_stream_mode() {
        // In stream mode the reason a step could not start goes on `err`.
        let folder = TestFolder::new("full-err");
        let mut err = FullAfter { lines: 0, taken: 0 };
        let result = run_steps(
            &[MISSING],
            Mode::Stream,
            fake_command,
            &folder.join("logs"),
            &mut io::sink(),
            &mut err,
        );
        assert_eq!(result, Err(WRITE_ERROR.to_string()));
    }

    #[test]
    fn a_flush_that_fails_after_the_last_line_fails_the_run() {
        // One step: the flush before it succeeds, and the flush after the last line fails.
        let folder = TestFolder::new("last-flush");
        let logs = folder.join("logs");
        let steps = [fake("one", &["exit 0"], "fix-one")];
        for mode in [Mode::Stream, Mode::Quiet] {
            let result = run_steps(
                &steps,
                mode,
                fake_command,
                &logs,
                &mut FlushFailsAfter { flushes: 1 },
                &mut io::sink(),
            );
            assert_eq!(
                result,
                Err("could not write the output: the reader went away".to_string()),
                "{mode:?}, out"
            );
            let result = run_steps(
                &steps,
                mode,
                fake_command,
                &logs,
                &mut io::sink(),
                &mut FlushFailsAfter { flushes: 1 },
            );
            assert_eq!(
                result,
                Err("could not write the output: the reader went away".to_string()),
                "{mode:?}, err"
            );
        }
    }

    /// A writer whose clones share one buffer. Given as both `out` and `err`, it keeps their
    /// lines in the order they were written, as a terminal shows them.
    #[derive(Clone, Default)]
    struct Shared(Rc<RefCell<Vec<u8>>>);

    impl Write for Shared {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.borrow_mut().extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn stream_mode_writes_the_reason_a_step_did_not_run_before_its_failed_line() {
        let folder = TestFolder::new("reason-first");
        let terminal = Shared::default();
        let result = run_steps(
            &[MISSING],
            Mode::Stream,
            fake_command,
            &folder.join("logs"),
            &mut terminal.clone(),
            &mut terminal.clone(),
        );
        assert_eq!(
            masked(&terminal.0.borrow()),
            format!(
                "\n== xtask check: missing ==\n\
                 {}-- missing: FAILED (<t> s); {DID_NOT_RUN}\n\
                 \n",
                could_not_start()
            )
        );
        assert_eq!(result, Err("xtask check failed in: missing".to_string()));
    }

    #[test]
    fn run_step_gives_the_exit_status_and_none_for_a_program_that_cannot_start() {
        let expected = status_of("exit 3");
        for mode in [Mode::Stream, Mode::Quiet] {
            let ran = run_step(&mut shell("exit 3"), mode);
            assert_eq!(ran.status, Some(expected), "{mode:?}");
            let missing = run_step(&mut Command::new(NO_SUCH_PROGRAM), mode);
            assert_eq!(missing.status, None, "{mode:?}");
        }
    }

    #[test]
    fn the_log_folder_is_target_xtask_check_in_the_workspace_root() {
        assert_eq!(
            log_folder(),
            workspace_root().join("target").join("xtask-check")
        );
    }

    #[test]
    fn quiet_mode_writes_each_steps_output_to_its_two_files_creating_the_folder() {
        let folder = TestFolder::new("log-files");
        // Neither folder exists yet.
        let logs = folder.join("missing").join("logs");
        let fail = status_of(FAIL_SCRIPT);
        let ran = run_fake(&[FAIL, PASS], Mode::Quiet, &logs);
        assert_eq!(
            names_in(&logs),
            [
                "fail-stderr.txt",
                "fail-stdout.txt",
                "pass-stderr.txt",
                "pass-stdout.txt"
            ]
        );
        assert_eq!(read(&logs.join("fail-stdout.txt")), format!("fail-out{NL}"));
        assert_eq!(read(&logs.join("fail-stderr.txt")), format!("fail-err{NL}"));
        assert_eq!(read(&logs.join("pass-stdout.txt")), format!("pass-out{NL}"));
        assert_eq!(read(&logs.join("pass-stderr.txt")), format!("pass-err{NL}"));
        // What quiet mode prints stays as it was.
        assert_eq!(
            ran.out,
            format!(
                "fail-out{NL}fail-err{NL}-- fail: FAILED (<t> s, {fail}); fix-fail\n\
                 -- pass: ok (<t> s)\n"
            )
        );
        assert_eq!(ran.err, "");
        assert_eq!(ran.result, Err("xtask check failed in: fail".to_string()));
    }

    /// A process that runs this test binary's test `name` alone, its output not captured: how
    /// the tests start the helpers below.
    fn helper(name: &str) -> Command {
        let module = module_path!().split_once("::").expect("crate::module").1;
        let mut command = Command::new(std::env::current_exe().expect("the test binary"));
        command.args([
            format!("{module}::{name}").as_str(),
            "--exact",
            "--nocapture",
        ]);
        command
    }

    /// The environment variable that turns [`helper_step_that_waits_for_its_release`] into a
    /// step that hangs: its value is the path of the release file.
    const RELEASE_FILE: &str = "FORMSIM_XTASK_TEST_RELEASE_FILE";

    /// Not a test of its own, but the fake step of
    /// `quiet_mode_writes_a_steps_output_to_its_files_while_the_step_runs`, which runs this test
    /// binary with this test's name, `--exact` and `--nocapture`. Without [`RELEASE_FILE`] it
    /// returns at once. With it, it prints `waiting-on-stderr` on standard error, then
    /// `waiting-for-release` on standard output, then waits until the release file exists, at
    /// most 60 s.
    #[test]
    fn helper_step_that_waits_for_its_release() {
        let Some(release) = std::env::var_os(RELEASE_FILE) else {
            return;
        };
        eprintln!("waiting-on-stderr");
        println!("waiting-for-release");
        io::stdout().flush().expect("standard output");
        let deadline = Instant::now() + Duration::from_secs(60);
        while !Path::new(&release).exists() {
            assert!(Instant::now() < deadline, "not released within 60 s");
            thread::sleep(Duration::from_millis(10));
        }
    }

    /// The thread that runs the hanging step, and the release file that ends the step.
    ///
    /// Dropped before [`Hanging::release`], as when the test fails, it creates the file and then
    /// waits for the thread, at most 10 s. Declared after the test's folder, it is dropped
    /// first, so the helper sees the file before the folder and the file in it go. Otherwise the
    /// helper would wait out its limit, and on Windows a rebuild could not replace the test
    /// binary while it runs.
    struct Hanging {
        release: PathBuf,
        thread: Option<JoinHandle<Ran>>,
    }

    impl Hanging {
        /// Whether `run_steps` has returned.
        fn is_finished(&self) -> bool {
            self.thread.as_ref().is_none_or(JoinHandle::is_finished)
        }

        /// Creates the release file, then waits for `run_steps` to return.
        fn release(mut self) -> Ran {
            fs::write(&self.release, "").expect("the release file");
            let running = self.thread.take().expect("not yet released");
            running.join().expect("run_steps returns")
        }
    }

    impl Drop for Hanging {
        fn drop(&mut self) {
            let Some(running) = self.thread.take() else {
                return;
            };
            let _ = fs::write(&self.release, "");
            let deadline = Instant::now() + Duration::from_secs(10);
            while !running.is_finished() && Instant::now() < deadline {
                thread::sleep(Duration::from_millis(10));
            }
        }
    }

    #[test]
    fn quiet_mode_writes_a_steps_output_to_its_files_while_the_step_runs() {
        let folder = TestFolder::new("hang");
        let logs = folder.join("logs");
        let release = folder.join("release");
        let hanging = Hanging {
            release: release.clone(),
            thread: Some({
                let logs = logs.clone();
                thread::spawn(move || {
                    let command = |_: &Step| {
                        let mut command = helper("helper_step_that_waits_for_its_release");
                        command.env(RELEASE_FILE, &release);
                        command
                    };
                    run_with(
                        &[fake("hang", &[], "fix-hang")],
                        Mode::Quiet,
                        command,
                        &logs,
                    )
                })
            }),
        };
        // The step's lines, read from its files while it waits for its release. It writes on
        // standard error first, so its line there is in place once the other one is.
        let stdout = logs.join("hang-stdout.txt");
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let text = fs::read_to_string(&stdout);
            if text
                .as_ref()
                .is_ok_and(|text| text.contains("waiting-for-release"))
            {
                break;
            }
            assert!(!hanging.is_finished(), "the step ended before its release");
            assert!(
                Instant::now() < deadline,
                "after 30 s, {} lacks the step's line: {text:?}",
                stdout.display()
            );
            thread::sleep(Duration::from_millis(10));
        }
        let stderr = logs.join("hang-stderr.txt");
        let text = read(&stderr);
        assert!(
            text.contains("waiting-on-stderr"),
            "while the step runs, {} lacks its line: {text:?}",
            stderr.display()
        );
        assert!(!hanging.is_finished(), "the step ended before its release");
        let ran = hanging.release();
        assert_eq!(ran.result, Ok(()));
        assert_eq!(
            ran.out,
            "-- hang: ok (<t> s)\nxtask check: all 1 steps passed\n"
        );
        assert_eq!(ran.err, "");
    }

    /// The environment variable that turns on
    /// [`helper_quiet_step_that_copies_its_standard_input`]: its value is the log folder.
    const STDIN_LOGS: &str = "FORMSIM_XTASK_TEST_STDIN_LOGS";

    /// Not a test of its own, but run by `a_quiet_step_gets_no_standard_input`, with a pipe as
    /// its standard input. Without [`STDIN_LOGS`] it returns at once. With it, it runs one step
    /// in quiet mode, which copies its standard input to its standard output.
    #[test]
    fn helper_quiet_step_that_copies_its_standard_input() {
        const COPY: &str = if cfg!(windows) {
            "findstr /r .& exit 0"
        } else {
            "cat"
        };
        let Some(logs) = std::env::var_os(STDIN_LOGS) else {
            return;
        };
        let steps = [fake("copy", &[COPY], "fix-copy")];
        let (mut out, mut err) = (io::sink(), io::sink());
        let result = run_steps(
            &steps,
            Mode::Quiet,
            fake_command,
            Path::new(&logs),
            &mut out,
            &mut err,
        );
        assert_eq!(result, Ok(()));
    }

    #[test]
    fn a_quiet_step_gets_no_standard_input() {
        // xtask's own standard input is a pipe that holds a line. `Command::output` never
        // passed it on, so a step that inherited it would copy the line into its log file.
        let folder = TestFolder::new("stdin");
        let logs = folder.join("logs");
        let mut child = helper("helper_quiet_step_that_copies_its_standard_input")
            .env(STDIN_LOGS, &logs)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the test binary starts");
        // A step that inherited the pipe holds it open until the line comes, so the write fails
        // only when the helper has already ended, and then no step could have read the line.
        let _ = child
            .stdin
            .take()
            .expect("a pipe")
            .write_all(b"from-the-parent\n");
        let ended = child.wait_with_output().expect("the helper ends");
        assert!(
            ended.status.success(),
            "{}{}",
            String::from_utf8_lossy(&ended.stdout),
            String::from_utf8_lossy(&ended.stderr)
        );
        assert_eq!(read(&logs.join("copy-stdout.txt")), "");
    }

    #[test]
    fn each_file_is_created_empty_when_its_step_starts() {
        let folder = TestFolder::new("stale-files");
        let logs = folder.join("logs");
        fs::create_dir_all(&logs).expect("the log folder");
        // The files of an earlier run, longer than this run's output.
        for name in ["silent", "missing", "fail"] {
            for stream in ["stdout", "stderr"] {
                let file = logs.join(format!("{name}-{stream}.txt"));
                fs::write(file, "stale output of an earlier run\n").expect("a stale file");
            }
        }
        let (one, fail) = (status_of("exit 1"), status_of(FAIL_SCRIPT));
        let steps = [fake("silent", &["exit 1"], "fix-silent"), MISSING, FAIL];
        let ran = run_fake(&steps, Mode::Quiet, &logs);
        assert_eq!(
            ran.out,
            format!(
                "-- silent: FAILED (<t> s, {one}); fix-silent\n\
                 {}-- missing: FAILED (<t> s); {DID_NOT_RUN}\n\
                 fail-out{NL}fail-err{NL}-- fail: FAILED (<t> s, {fail}); fix-fail\n",
                could_not_start()
            )
        );
        for name in [
            "silent-stdout.txt",
            "silent-stderr.txt",
            "missing-stdout.txt",
            "missing-stderr.txt",
        ] {
            assert_eq!(read(&logs.join(name)), "", "{name}");
        }
        assert_eq!(read(&logs.join("fail-stdout.txt")), format!("fail-out{NL}"));
        assert_eq!(read(&logs.join("fail-stderr.txt")), format!("fail-err{NL}"));
    }

    #[test]
    fn a_file_that_cannot_be_created_fails_its_step_and_the_later_steps_run() {
        // Each of the two steps, if it ran, would leave a file in the test's folder.
        const FIRST: &str = if cfg!(windows) {
            "type nul >first-ran.txt"
        } else {
            ": >first-ran.txt"
        };
        const SECOND: &str = if cfg!(windows) {
            "type nul >second-ran.txt"
        } else {
            ": >second-ran.txt"
        };
        let folder = TestFolder::new("blocked-files");
        let logs = folder.join("logs");
        // Folders where the first step's standard-output file and the second step's
        // standard-error file should be.
        let (first, second) = (
            logs.join("first-stdout.txt"),
            logs.join("second-stderr.txt"),
        );
        for path in [&first, &second] {
            fs::create_dir_all(path).expect("a folder in the way");
        }
        let reason = |path: &Path| File::create(path).unwrap_err().to_string();
        let steps = [
            fake("first", &[FIRST], "fix-first"),
            fake("second", &[SECOND], "fix-second"),
            PASS,
        ];
        let ran = run_with(&steps, Mode::Quiet, fake_command_in(folder.path()), &logs);
        assert_eq!(
            ran.out,
            format!(
                "could not create {}: {}\n-- first: FAILED (<t> s); {DID_NOT_RUN}\n\
                 could not create {}: {}\n-- second: FAILED (<t> s); {DID_NOT_RUN}\n\
                 -- pass: ok (<t> s)\n",
                first.display(),
                reason(&first),
                second.display(),
                reason(&second)
            )
        );
        assert_eq!(ran.err, "");
        assert_eq!(
            ran.result,
            Err("xtask check failed in: first, second".to_string())
        );
        assert!(
            !logs.join("first-stderr.txt").exists(),
            "the first step went on to its standard-error file"
        );
        assert!(!folder.join("first-ran.txt").exists(), "the first step ran");
        assert!(
            !folder.join("second-ran.txt").exists(),
            "the second step ran"
        );
        assert_eq!(read(&logs.join("pass-stdout.txt")), format!("pass-out{NL}"));
    }

    #[test]
    fn a_log_folder_that_cannot_be_created_fails_each_quiet_step_with_the_reason() {
        let folder = TestFolder::new("blocked-folder");
        let file = folder.join("file");
        fs::write(&file, "a file, not a folder").expect("the file in the way");
        let logs = file.join("logs");
        let reason = fs::create_dir_all(&logs).unwrap_err();
        let line = format!("could not create {}: {reason}\n", logs.display());
        let steps = [
            fake("one", &["exit 0"], "fix-one"),
            fake("two", &["exit 0"], "fix-two"),
        ];
        let ran = run_fake(&steps, Mode::Quiet, &logs);
        assert_eq!(
            ran.out,
            format!(
                "{line}-- one: FAILED (<t> s); {DID_NOT_RUN}\n\
                 {line}-- two: FAILED (<t> s); {DID_NOT_RUN}\n"
            )
        );
        assert_eq!(ran.err, "");
        assert_eq!(
            ran.result,
            Err("xtask check failed in: one, two".to_string())
        );
    }

    #[test]
    fn stream_mode_writes_no_log_files() {
        let folder = TestFolder::new("stream-no-files");
        let logs = folder.join("logs");
        let steps = [
            fake("one", &["exit 0"], "fix-one"),
            fake("two", &["exit 1"], "fix-two"),
            MISSING,
        ];
        let ran = run_fake(&steps, Mode::Stream, &logs);
        assert_eq!(
            ran.result,
            Err("xtask check failed in: two, missing".to_string())
        );
        assert!(!logs.exists(), "stream mode created {}", logs.display());
    }

    #[test]
    fn output_read_back_from_the_files_is_decoded_as_before() {
        // Neither part ends with a newline, and the second step writes no standard error.
        const BOTH: &str = if cfg!(windows) {
            ">&2 <nul set /p=err-text& <nul set /p=out-text& exit 1"
        } else {
            "printf err-text >&2; printf out-text; exit 1"
        };
        const ONLY_OUT: &str = if cfg!(windows) {
            "<nul set /p=only-out& exit 1"
        } else {
            "printf only-out; exit 1"
        };
        // Prints bytes that are not UTF-8, as a localized tool may.
        const NOT_UTF8: &str = if cfg!(windows) {
            "type not-utf8.bin& exit 1"
        } else {
            "cat not-utf8.bin; exit 1"
        };
        let folder = TestFolder::new("decoded");
        fs::write(folder.join("not-utf8.bin"), b"\xffbad").expect("not-utf8.bin");
        let logs = folder.join("logs");
        let one = status_of("exit 1");
        let steps = [
            fake("both", &[BOTH], "fix-both"),
            fake("only", &[ONLY_OUT], "fix-only"),
            fake("bad", &[NOT_UTF8], "fix-bad"),
        ];
        let ran = run_with(&steps, Mode::Quiet, fake_command_in(folder.path()), &logs);
        assert_eq!(
            ran.out,
            format!(
                "out-text\nerr-text\n-- both: FAILED (<t> s, {one}); fix-both\n\
                 only-out\n-- only: FAILED (<t> s, {one}); fix-only\n\
                 \u{fffd}bad\n-- bad: FAILED (<t> s, {one}); fix-bad\n"
            )
        );
        assert_eq!(ran.err, "");
        assert_eq!(read(&logs.join("both-stdout.txt")), "out-text");
        assert_eq!(read(&logs.join("both-stderr.txt")), "err-text");
        let bad = fs::read(logs.join("bad-stdout.txt")).expect("bad-stdout.txt");
        assert_eq!(bad, b"\xffbad");
    }

    #[test]
    fn a_file_that_cannot_be_read_back_fails_its_step_with_its_exit_status_and_fix() {
        // Each step runs in the log folder, deletes log files of its own and exits with 0. The
        // first deletes both of its files, so only the standard-output file is named.
        const GONE: &str = if cfg!(windows) {
            "del /q gone-stdout.txt gone-stderr.txt& exit 0"
        } else {
            "rm gone-stdout.txt gone-stderr.txt; exit 0"
        };
        const LOST: &str = if cfg!(windows) {
            "del /q lost-stderr.txt& exit 0"
        } else {
            "rm lost-stderr.txt; exit 0"
        };
        let folder = TestFolder::new("unreadable");
        let logs = folder.join("logs");
        let zero = status_of("exit 0");
        let steps = [
            fake("gone", &[GONE], "fix-gone"),
            fake("lost", &[LOST], "fix-lost"),
        ];
        let ran = run_with(&steps, Mode::Quiet, fake_command_in(&logs), &logs);
        // The operating system's reason varies, so a `could not read` line is compared up to it.
        let lines: Vec<&str> = ran.out.split_inclusive('\n').collect();
        assert_eq!(lines.len(), 4, "{}", ran.out);
        // The operating system's reason ends each line, as `io::Error` writes it.
        let os_reason = Regex::new(r"\(os error \d+\)\n$").expect("a valid pattern");
        for (line, file) in [(lines[0], "gone-stdout.txt"), (lines[2], "lost-stderr.txt")] {
            let start = format!("could not read {}: ", logs.join(file).display());
            assert!(line.starts_with(&start), "{line:?} lacks {start:?}");
            assert!(os_reason.is_match(line), "{line:?} lacks the reason");
        }
        assert_eq!(
            lines[1],
            format!("-- gone: FAILED (<t> s, {zero}); fix-gone\n")
        );
        assert_eq!(
            lines[3],
            format!("-- lost: FAILED (<t> s, {zero}); fix-lost\n")
        );
        assert_eq!(ran.err, "");
        assert_eq!(
            ran.result,
            Err("xtask check failed in: gone, lost".to_string())
        );
    }
}
