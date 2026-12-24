//! FormSim development tasks, run as `cargo xtask <command>`.
//!
//! - `check`: the full local gate: fmt, clippy, tests, docs and cargo-deny. CI runs the same.
//! - `doctor`: checks that this machine is set up for FormSim development.
//! - `setup`: installs the git hooks that block private names, and creates
//!   `formsim.local.toml` from its template.
//! - `deny-scan`: scans staged changes, a file or all tracked files for private names.
//! - `status`: writes STATUS.md from the task board, the ADRs and the papers list.

mod check;
mod deny;
mod doctor;
mod local;
mod setup;
mod status;
mod util;

use std::io::{self, Write};
use std::process::ExitCode;

/// Result type of the commands: the error is a message for the user.
pub type Result<T = ()> = std::result::Result<T, String>;

const HELP: &str = "\
FormSim development tasks

Usage: cargo xtask <command>

Commands:
  check                 fmt, clippy (-D warnings), tests, docs and cargo-deny; CI runs the same
  check --quiet, -q     only a failing step prints its output; a passing one, one line
  doctor                check that this machine is set up for FormSim development
  setup                 install the private-name git hooks; create formsim.local.toml
  deny-scan --staged    scan the staged changes for private names (the pre-commit hook)
  deny-scan --file <F>  scan one file, such as a commit message or a pull-request body
  deny-scan --tracked   scan every tracked file in the working tree
  status                write STATUS.md from the task board, the ADRs and the papers list
  status --check        fail if STATUS.md is not current
  help                  show this text

The developer setup guide is docs/process/dev-setup.md.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((command, rest)) = args.split_first() else {
        eprintln!("{HELP}");
        return ExitCode::FAILURE;
    };
    let result = match command.as_str() {
        "check" => check::run(rest),
        "doctor" => doctor::run(rest),
        "setup" => setup::run(rest),
        "deny-scan" => deny::run(rest),
        "status" => status::run(rest),
        "help" | "-h" | "--help" => {
            println!("{HELP}");
            Ok(())
        }
        other => Err(format!(
            "unknown command `{other}`; `cargo xtask help` lists the commands"
        )),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            // Not `eprintln!`, which panics when standard error is a closed pipe.
            let _ = writeln!(io::stderr(), "error: {message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::HELP;

    #[test]
    fn help_lists_the_quiet_flag() {
        assert!(HELP.contains("check --quiet"), "{HELP}");
    }
}
