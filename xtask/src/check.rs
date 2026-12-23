//! `cargo xtask check`: the gate every change must pass, locally and in CI.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};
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
    let mut failed = Vec::new();
    for step in STEPS {
        if mode == Mode::Stream {
            println!("\n== xtask check: {} ==", step.name);
        }
        let start = Instant::now();
        let mut command = cargo();
        command.args(step.args);
        for (key, value) in step.env {
            command.env(key, value);
        }
        let outcome = run_step(&mut command, mode);
        let seconds = start.elapsed().as_secs_f32();
        if outcome.passed {
            println!("-- {}: ok ({seconds:.1} s)", step.name);
        } else {
            // As before FS-010, "could not start" goes to standard error in the default mode.
            match mode {
                Mode::Stream => eprint!("{}", outcome.output),
                Mode::Quiet => print!("{}", outcome.output),
            }
            println!("-- {}: FAILED ({seconds:.1} s); {}", step.name, step.fix);
            failed.push(step.name);
        }
    }
    if mode == Mode::Stream {
        println!();
    }
    if failed.is_empty() {
        println!("xtask check: all {} steps passed", STEPS.len());
        Ok(())
    } else {
        Err(format!("xtask check failed in: {}", failed.join(", ")))
    }
}

/// Runs `steps` in order, every one even after a failure, and writes xtask's own lines to
/// `out` and `err`. `command` builds each step's process (FS-011). In quiet mode each step's
/// output also goes to its two log files in `logs` as it arrives (FS-012).
///
/// `run` becomes [`parse_args`], then
/// `run_steps(STEPS, mode, step_command, &log_folder(), &mut io::stdout(), &mut io::stderr())`.
///
/// For each step, in order:
///
/// 1. In [`Mode::Stream`], the header `\n== xtask check: <name> ==\n` on `out`.
/// 2. `out` and then `err` are flushed, in both modes. In stream mode the step writes to the
///    terminal directly, past `out` and `err`, so without the flush a header could appear after
///    the step's output.
/// 3. The step runs: in [`Mode::Stream`] with [`run_step`]; in [`Mode::Quiet`] with
///    [`run_step`] until FS-012, then with [`run_logged_step`], given `logs` and the step's name.
/// 4. The step's line on `out`, where `<t>` is the time from just before `command(step)` to the
///    step's end, in seconds, `as_secs_f32` written with `{:.1}`:
///    - a step that passed: `-- <name>: ok (<t> s)\n`;
///    - a step that failed: first its [`Outcome::output`], on `err` in stream mode and on `out`
///      in quiet mode; then `-- <name>: FAILED (<t> s, <status>); <fix>\n`, where `<status>` is
///      [`Outcome::status`] as `Display` writes it: `exit code: 3` on Windows, `exit status: 3`
///      or `signal: 9 (SIGKILL)` on Unix. A step without a status, one that did not start,
///      gets `-- <name>: FAILED (<t> s); <fix>\n`.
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
/// A write or flush on `out` or `err` that fails ends the run at once, with
/// `Err("could not write the output: <error>")`.
///
/// `logs` is the folder of quiet mode's log files: [`log_folder`] in `run`, and a folder of
/// their own in the tests (FS-012's pitfalls say why). Stream mode leaves it alone: it creates
/// no folder and writes no file. FS-011 does not use `logs` (`let _ = logs;`); FS-012 passes it
/// to [`run_logged_step`].
#[cfg_attr(not(test), expect(dead_code, reason = "scaffold for FS-011"))]
fn run_steps(
    steps: &[Step],
    mode: Mode,
    command: impl Fn(&Step) -> Command,
    logs: &Path,
    out: &mut impl Write,
    err: &mut impl Write,
) -> Result {
    let _ = (command, out, err);
    todo!(
        "FS-011: {} steps in {mode:?}; FS-012: their log files in {}",
        steps.len(),
        logs.display()
    )
}

/// The process of one of [`STEPS`] (FS-011): [`cargo`], which runs in the workspace root, with
/// the step's arguments in their order and its environment variables. `run` passes it to
/// [`run_steps`]. The doc step's `RUSTDOCFLAGS` is what makes documentation warnings fail.
#[cfg_attr(not(test), expect(dead_code, reason = "scaffold for FS-011"))]
fn step_command(step: &Step) -> Command {
    todo!("FS-011: cargo {}", step.args.join(" "))
}

/// The folder of quiet mode's log files (FS-012): `target/xtask-check` in the workspace root.
/// It does not follow `CARGO_TARGET_DIR`, so each worktree has its own files. `run` passes it to
/// [`run_steps`] from FS-011 on, though only FS-012 writes the files.
#[cfg_attr(not(test), expect(dead_code, reason = "scaffold for FS-011"))]
fn log_folder() -> PathBuf {
    workspace_root().join("target").join("xtask-check")
}

/// How `cargo xtask check` shows the output of its steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Each step's output streams to the terminal as it runs: the default, and what CI uses.
    Stream,
    /// Each step's output is captured. `run` prints a passing step as one line, and a failing
    /// step's output in full.
    Quiet,
}

/// What one step left behind.
#[derive(Debug)]
struct Outcome {
    /// Whether the step passed.
    passed: bool,
    /// The step's exit status, or `None` when it did not start: its program could not be
    /// started, or (FS-012) its log files could not be created. [`run_steps`] writes it on the
    /// FAILED line (FS-011).
    #[cfg_attr(not(test), expect(dead_code, reason = "scaffold for FS-011"))]
    status: Option<ExitStatus>,
    /// In [`Mode::Quiet`], the step's standard output followed by its standard error. In both
    /// modes, `could not start <program>: <error>` when the program could not be started.
    /// Otherwise empty. Each non-empty part ends with a newline: one is added where it is
    /// missing, and an empty part adds nothing. `run` prints `output` before the FAILED line
    /// whenever the step failed, in both modes.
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
/// lines belong to `run`.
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
/// 4. Only then read both files back as bytes, and join them with [`joined_output`]. So the
///    output is byte for byte what [`run_step`] gives in [`Mode::Quiet`], and so is the rest of
///    the [`Outcome`]: `passed` from the exit status, and `status` the exit status.
///
/// A failure fails the step and ends it at once:
///
/// - The folder or a file cannot be created: the output is `could not create <path>: <error>\n`,
///   with the path as `Path::display` writes it (`logs` itself for the folder), and the status is
///   `None`. `command` does not start.
/// - The program cannot start: `could not start <program>: <error>\n` and `None`, as in
///   [`run_step`]. Its two files stay, empty.
/// - A file cannot be read back: `could not read <path>: <error>\n`, for the first such file,
///   with the step's exit status.
///
/// FS-010's tests still call [`run_step`] with [`Mode::Quiet`], so its capture through pipes
/// stays as it is.
#[expect(dead_code, reason = "scaffold for FS-012")]
fn run_logged_step(command: &mut Command, logs: &Path, step: &str) -> Outcome {
    let _ = command;
    todo!("FS-012: the output of {step} in {}", logs.display())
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

    use std::ffi::OsStr;
    use std::fs::{self, File, OpenOptions};
    use std::io;
    use std::process::Stdio;
    use std::thread;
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
            "echo err-text 1>&2& echo out-text& exit 1"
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

    /// Runs the fake `steps` with `logs` as the log folder.
    fn run_fake(steps: &[Step], mode: Mode, logs: &Path) -> Ran {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let result = run_steps(steps, mode, fake_command, logs, &mut out, &mut err);
        Ran {
            out: masked(&out),
            err: masked(&err),
            result,
        }
    }

    #[test]
    #[ignore = "FS-011"]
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
                 -- missing: FAILED (<t> s); fix-missing\n\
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
    #[ignore = "FS-011"]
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
                 -- missing: FAILED (<t> s); fix-missing\n",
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
    #[ignore = "FS-011"]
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
    #[ignore = "FS-011"]
    fn a_step_that_fails_without_output_shows_its_exit_status_in_both_modes() {
        let folder = TestFolder::new("exit-status");
        let status = status_of("exit 7");
        assert_eq!(status.code(), Some(7));
        let steps = [fake("silent", &["exit 7"], "fix-silent")];
        let stream = run_fake(&steps, Mode::Stream, &folder.join("logs"));
        assert_eq!(
            stream.out,
            format!(
                "\n== xtask check: silent ==\n\
                 -- silent: FAILED (<t> s, {status}); fix-silent\n\
                 \n"
            )
        );
        let quiet = run_fake(&steps, Mode::Quiet, &folder.join("logs"));
        assert_eq!(
            quiet.out,
            format!("-- silent: FAILED (<t> s, {status}); fix-silent\n")
        );
        for ran in [stream, quiet] {
            assert_eq!(ran.err, "");
            assert_eq!(ran.result, Err("xtask check failed in: silent".to_string()));
        }
    }

    #[test]
    #[ignore = "FS-011"]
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
                 \n== xtask check: mid ==\n-- mid: FAILED (<t> s); fix-mid\n\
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
                 {}-- mid: FAILED (<t> s); fix-mid\n\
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
    #[ignore = "FS-011"]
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
    #[ignore = "FS-011"]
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
                 \n== xtask check: b ==\n-- b: FAILED (<t> s); fix-b\n\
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
    #[ignore = "FS-011"]
    fn a_write_that_fails_ends_the_run_with_the_reason() {
        let folder = TestFolder::new("broken-out");
        let steps = [fake("one", &["exit 0"], "fix-one")];
        for mode in [Mode::Stream, Mode::Quiet] {
            let logs = folder.join("logs");
            let result = run_steps(
                &steps,
                mode,
                fake_command,
                &logs,
                &mut Broken,
                &mut io::sink(),
            );
            assert_eq!(
                result,
                Err("could not write the output: the reader went away".to_string()),
                "{mode:?}"
            );
        }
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
    #[ignore = "FS-012"]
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
    /// `quiet_mode_writes_a_steps_output_to_its_file_while_the_step_runs`, which runs this test
    /// binary with this test's name, `--exact` and `--nocapture`. Without [`RELEASE_FILE`] it
    /// returns at once. With it, it prints `waiting-for-release`, then waits until the release
    /// file exists, at most 60 s.
    #[test]
    fn helper_step_that_waits_for_its_release() {
        let Some(release) = std::env::var_os(RELEASE_FILE) else {
            return;
        };
        println!("waiting-for-release");
        io::stdout().flush().expect("standard output");
        let deadline = Instant::now() + Duration::from_secs(60);
        while !Path::new(&release).exists() {
            assert!(Instant::now() < deadline, "not released within 60 s");
            thread::sleep(Duration::from_millis(10));
        }
    }

    /// Creates the release file when dropped, so that the helper step ends even when the test
    /// fails.
    struct Release(PathBuf);

    impl Drop for Release {
        fn drop(&mut self) {
            let _ = fs::write(&self.0, "");
        }
    }

    #[test]
    #[ignore = "FS-012"]
    fn quiet_mode_writes_a_steps_output_to_its_file_while_the_step_runs() {
        let folder = TestFolder::new("hang");
        let logs = folder.join("logs");
        let release = Release(folder.join("release"));
        let running = {
            let (logs, release) = (logs.clone(), release.0.clone());
            thread::spawn(move || {
                let command = |_: &Step| {
                    let mut command = helper("helper_step_that_waits_for_its_release");
                    command.env(RELEASE_FILE, &release);
                    command
                };
                let steps = [fake("hang", &[], "fix-hang")];
                let (mut out, mut err) = (Vec::new(), Vec::new());
                let result = run_steps(&steps, Mode::Quiet, command, &logs, &mut out, &mut err);
                (result, masked(&out), masked(&err))
            })
        };
        // The step's first line, read from its file while the step waits for its release.
        let file = logs.join("hang-stdout.txt");
        let deadline = Instant::now() + Duration::from_secs(30);
        while !fs::read_to_string(&file).is_ok_and(|text| text.contains("waiting-for-release")) {
            assert!(!running.is_finished(), "the step ended before its release");
            assert!(
                Instant::now() < deadline,
                "{} lacks the step's line after 30 s",
                file.display()
            );
            thread::sleep(Duration::from_millis(10));
        }
        assert!(!running.is_finished(), "the step ended before its release");
        drop(release);
        let (result, out, err) = running.join().expect("run_steps returns");
        assert_eq!(result, Ok(()));
        assert_eq!(
            out,
            "-- hang: ok (<t> s)\nxtask check: all 1 steps passed\n"
        );
        assert_eq!(err, "");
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
    #[ignore = "FS-012"]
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
    #[ignore = "FS-012"]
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
                 {}-- missing: FAILED (<t> s); fix-missing\n\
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
    #[ignore = "FS-012"]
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
        let command = |step: &Step| {
            let mut command = fake_command(step);
            command.current_dir(folder.path());
            command
        };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let result = run_steps(&steps, Mode::Quiet, command, &logs, &mut out, &mut err);
        assert_eq!(
            masked(&out),
            format!(
                "could not create {}: {}\n-- first: FAILED (<t> s); fix-first\n\
                 could not create {}: {}\n-- second: FAILED (<t> s); fix-second\n\
                 -- pass: ok (<t> s)\n",
                first.display(),
                reason(&first),
                second.display(),
                reason(&second)
            )
        );
        assert_eq!(masked(&err), "");
        assert_eq!(
            result,
            Err("xtask check failed in: first, second".to_string())
        );
        assert!(!folder.join("first-ran.txt").exists(), "the first step ran");
        assert!(
            !folder.join("second-ran.txt").exists(),
            "the second step ran"
        );
        assert_eq!(read(&logs.join("pass-stdout.txt")), format!("pass-out{NL}"));
    }

    #[test]
    #[ignore = "FS-012"]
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
                "{line}-- one: FAILED (<t> s); fix-one\n\
                 {line}-- two: FAILED (<t> s); fix-two\n"
            )
        );
        assert_eq!(
            ran.result,
            Err("xtask check failed in: one, two".to_string())
        );
    }

    #[test]
    #[ignore = "FS-012"]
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
    #[ignore = "FS-012"]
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
        let folder = TestFolder::new("decoded");
        let logs = folder.join("logs");
        let one = status_of("exit 1");
        let steps = [
            fake("both", &[BOTH], "fix-both"),
            fake("only", &[ONLY_OUT], "fix-only"),
        ];
        let ran = run_fake(&steps, Mode::Quiet, &logs);
        assert_eq!(
            ran.out,
            format!(
                "out-text\nerr-text\n-- both: FAILED (<t> s, {one}); fix-both\n\
                 only-out\n-- only: FAILED (<t> s, {one}); fix-only\n"
            )
        );
        assert_eq!(read(&logs.join("both-stdout.txt")), "out-text");
        assert_eq!(read(&logs.join("both-stderr.txt")), "err-text");
    }
}
