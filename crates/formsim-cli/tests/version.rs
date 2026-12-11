//! Integration tests: run the built `formsim` binary and check stdout, stderr and the exit code.

use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_formsim"))
        .args(args)
        .output()
        .expect("the formsim binary should start")
}

fn assert_version(args: &[&str]) {
    let out = run(args);
    let expected = format!("formsim {}\n", env!("CARGO_PKG_VERSION"));
    assert_eq!(String::from_utf8_lossy(&out.stdout), expected);
    assert!(out.stderr.is_empty(), "stderr should be empty");
    assert_eq!(out.status.code(), Some(0));
}

fn assert_not_implemented(args: &[&str]) {
    let out = run(args);
    let expected = format!(
        "formsim-cli {}: not implemented yet\n",
        env!("CARGO_PKG_VERSION")
    );
    assert!(out.stdout.is_empty(), "stdout should be empty");
    assert_eq!(String::from_utf8_lossy(&out.stderr), expected);
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn long_flag_prints_version() {
    assert_version(&["--version"]);
}

#[test]
fn short_flag_prints_version() {
    assert_version(&["-V"]);
}

#[test]
fn no_arguments_is_not_implemented() {
    assert_not_implemented(&[]);
}

#[test]
fn other_argument_is_not_implemented() {
    assert_not_implemented(&["run"]);
    assert_not_implemented(&["--help"]);
    assert_not_implemented(&["-v"]);
}

#[test]
fn version_flag_with_extra_arguments_is_not_implemented() {
    assert_not_implemented(&["--version", "extra"]);
    assert_not_implemented(&["-V", "--version"]);
    assert_not_implemented(&["run", "-V"]);
}
