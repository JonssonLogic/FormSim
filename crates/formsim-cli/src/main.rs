//! Headless command-line runner for single runs, batch runs and benchmarks.
//!
//! Part of FormSim. Nothing is implemented yet: the code arrives with this crate's tasks.

use std::process::ExitCode;

fn main() -> ExitCode {
    eprintln!(
        "{} {}: not implemented yet",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION")
    );
    ExitCode::FAILURE
}
