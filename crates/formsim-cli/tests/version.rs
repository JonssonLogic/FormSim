//! Integration tests: run the built `formsim` binary and check stdout, stderr and the exit code.

use std::ffi::{OsStr, OsString};
use std::process::{Command, Output};

#[track_caller]
fn run<S: AsRef<OsStr>>(args: &[S]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_formsim"))
        .args(args)
        .output()
        .expect("the formsim binary should start")
}

#[track_caller]
fn assert_version<S: AsRef<OsStr>>(args: &[S]) {
    let out = run(args);
    let expected = format!("formsim {}\n", env!("CARGO_PKG_VERSION"));
    assert_eq!(String::from_utf8_lossy(&out.stdout), expected);
    assert!(
        out.stderr.is_empty(),
        "stderr should be empty, got: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(out.status.code(), Some(0));
}

#[track_caller]
fn assert_not_implemented<S: AsRef<OsStr>>(args: &[S]) {
    let out = run(args);
    let expected = format!(
        "formsim-cli {}: not implemented yet\n",
        env!("CARGO_PKG_VERSION")
    );
    assert!(
        out.stdout.is_empty(),
        "stdout should be empty, got: {}",
        String::from_utf8_lossy(&out.stdout)
    );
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
    assert_not_implemented::<&str>(&[]);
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

/// An argument that is not valid Unicode: a lone surrogate on Windows, a lone 0xFF byte on Unix.
fn non_unicode_argument() -> OsString {
    #[cfg(windows)]
    {
        std::os::windows::ffi::OsStringExt::from_wide(&[0xD800])
    }
    #[cfg(unix)]
    {
        std::os::unix::ffi::OsStringExt::from_vec(vec![0xFF])
    }
}

#[test]
fn non_unicode_argument_is_not_implemented() {
    assert_not_implemented(&[non_unicode_argument()]);
    assert_not_implemented(&[OsString::from("--version"), non_unicode_argument()]);
}
