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
pub fn run(args: &[String]) -> Result {
    if let Some(arg) = args.first() {
        return Err(format!("`check` takes no arguments (got `{arg}`)"));
    }
    let mut failed = Vec::new();
    for step in STEPS {
        println!("\n== xtask check: {} ==", step.name);
        let start = Instant::now();
        let mut command = cargo();
        command.args(step.args);
        for (key, value) in step.env {
            command.env(key, value);
        }
        let ok = match command.status() {
            Ok(status) => status.success(),
            Err(e) => {
                eprintln!("could not start cargo: {e}");
                false
            }
        };
        let seconds = start.elapsed().as_secs_f32();
        if ok {
            println!("-- {}: ok ({seconds:.1} s)", step.name);
        } else {
            println!("-- {}: FAILED ({seconds:.1} s); {}", step.name, step.fix);
            failed.push(step.name);
        }
    }
    println!();
    if failed.is_empty() {
        println!("xtask check: all {} steps passed", STEPS.len());
        Ok(())
    } else {
        Err(format!("xtask check failed in: {}", failed.join(", ")))
    }
}

/// How `cargo xtask check` shows the output of its steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "scaffold: FS-010 wires it into `run`")
)]
enum Mode {
    /// Each step's output streams to the terminal as it runs: the default, and what CI uses.
    Stream,
    /// Each step's output is captured, and `run` prints it only if the step fails.
    Quiet,
}

/// What one step left behind.
#[derive(Debug)]
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "scaffold: FS-010 wires it into `run`")
)]
struct Outcome {
    /// Whether the step passed.
    passed: bool,
    /// In [`Mode::Quiet`], the step's standard output followed by its standard error. In both
    /// modes, the reason when the program could not be started. Otherwise empty.
    output: String,
}

/// Reads the arguments of `cargo xtask check`: none, `--quiet` or `-q`.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "scaffold: FS-010 wires it into `run`")
)]
fn parse_args(args: &[String]) -> Result<Mode> {
    todo!("FS-010: parse {args:?}")
}

/// Runs one step's command in the given mode and reports how it went.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "scaffold: FS-010 wires it into `run`")
)]
fn run_step(command: &mut Command, mode: Mode) -> Outcome {
    todo!("FS-010: run {command:?} in {mode:?}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(args: &[&str]) -> Vec<String> {
        args.iter().map(|arg| arg.to_string()).collect()
    }

    #[test]
    #[ignore = "FS-010"]
    fn no_arguments_stream() {
        assert_eq!(parse_args(&[]), Ok(Mode::Stream));
    }

    #[test]
    #[ignore = "FS-010"]
    fn quiet_flags() {
        assert_eq!(parse_args(&strings(&["--quiet"])), Ok(Mode::Quiet));
        assert_eq!(parse_args(&strings(&["-q"])), Ok(Mode::Quiet));
    }

    #[test]
    #[ignore = "FS-010"]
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
    #[ignore = "FS-010"]
    fn quiet_step_that_passes_is_captured() {
        let outcome = run_step(cargo().arg("--version"), Mode::Quiet);
        assert!(outcome.passed);
        assert!(outcome.output.contains("cargo "), "{}", outcome.output);
    }

    #[test]
    #[ignore = "FS-010"]
    fn quiet_step_that_fails_keeps_its_error() {
        let outcome = run_step(cargo().arg("no-such-subcommand"), Mode::Quiet);
        assert!(!outcome.passed);
        assert!(
            outcome.output.contains("no-such-subcommand"),
            "{}",
            outcome.output
        );
    }

    #[test]
    #[ignore = "FS-010"]
    fn stream_step_is_not_captured() {
        let outcome = run_step(cargo().arg("--version"), Mode::Stream);
        assert!(outcome.passed);
        assert_eq!(outcome.output, "");
    }

    #[test]
    #[ignore = "FS-010"]
    fn program_that_cannot_start_fails_with_the_reason() {
        for mode in [Mode::Stream, Mode::Quiet] {
            let outcome = run_step(&mut Command::new("formsim-no-such-program"), mode);
            assert!(!outcome.passed, "{mode:?}");
            assert!(
                outcome.output.contains("could not start"),
                "{mode:?}: {}",
                outcome.output
            );
        }
    }
}
