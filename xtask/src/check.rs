//! `cargo xtask check`: the gate every change must pass, locally and in CI.

use std::process::Command;
use std::time::Instant;

use crate::Result;
use crate::util::cargo;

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
/// `could not start <program>: <error>`.
fn run_step(command: &mut Command, mode: Mode) -> Outcome {
    let could_not_start = |command: &Command, e: std::io::Error| Outcome {
        passed: false,
        output: format!("could not start {}: {e}\n", command.get_program().display()),
    };
    match mode {
        Mode::Stream => match command.status() {
            Ok(status) => Outcome {
                passed: status.success(),
                output: String::new(),
            },
            Err(e) => could_not_start(command, e),
        },
        Mode::Quiet => match command.output() {
            Ok(captured) => Outcome {
                passed: captured.status.success(),
                output: joined_output(&captured.stdout, &captured.stderr),
            },
            Err(e) => could_not_start(command, e),
        },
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
}
