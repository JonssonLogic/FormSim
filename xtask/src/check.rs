//! `cargo xtask check`: the gate every change must pass, locally and in CI.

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
