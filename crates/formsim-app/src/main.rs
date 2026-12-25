//! `formsim-app [results file]`: the FormSim desktop app, version 0, a results viewer (FS-113).
//! Everything but this function is in the library, so that the tests reach it.

use std::process::ExitCode;

fn main() -> ExitCode {
    formsim_app::app::run(std::env::args_os())
}
