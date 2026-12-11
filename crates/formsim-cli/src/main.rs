//! Headless command-line runner for single runs, batch runs and benchmarks.
//!
//! Part of FormSim. Only `--version` works so far: the rest arrives with this crate's tasks.

use std::process::ExitCode;

fn main() -> ExitCode {
    // Temporary hand-made parsing; FS-108 replaces it with clap.
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if let [flag] = args.as_slice()
        && (flag == "--version" || flag == "-V")
    {
        println!("formsim {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    eprintln!(
        "{} {}: not implemented yet",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION")
    );
    ExitCode::FAILURE
}
