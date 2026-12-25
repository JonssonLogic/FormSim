//! Integration tests: run the built `formsim` binary and check stdout, stderr and the exit code.
//!
//! FS-009's `long_flag_prints_version` and `short_flag_prints_version` stay as they were; FS-108
//! replaced FS-009's four placeholder tests, which pinned "not implemented yet", with tests of
//! clap's behaviour for the same inputs (FS-108, criterion 6).

mod common;

use std::ffi::{OsStr, OsString};
use std::process::{Command, Output};

use common::words;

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

/// A usage error: status 2, nothing on stdout, and clap's message on stderr.
#[track_caller]
fn assert_usage_error<S: AsRef<OsStr>>(args: &[S]) {
    let out = run(args);
    assert!(
        out.stdout.is_empty(),
        "stdout should be empty, got: {}",
        String::from_utf8_lossy(&out.stdout)
    );
    assert!(!out.stderr.is_empty(), "stderr should say what is wrong");
    assert_eq!(
        out.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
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
#[ignore = "FS-108"]
fn no_arguments_is_a_usage_error() {
    assert_usage_error::<&str>(&[]);
}

#[test]
#[ignore = "FS-108"]
fn help_prints_the_help_and_other_arguments_are_usage_errors() {
    for flag in ["--help", "-h"] {
        let out = run(&[flag]);
        let help = String::from_utf8_lossy(&out.stdout);
        assert_eq!(out.status.code(), Some(0), "{flag}");
        assert!(out.stderr.is_empty(), "{flag}");
        assert!(
            words(&help).contains(&words(formsim_api::strings::cli::ABOUT.text)),
            "{flag}: {help}"
        );
        assert!(words(&help).contains(" run "), "{flag}: {help}");
        // The usage line names the program `formsim`, not its file, formsim.exe on Windows.
        assert!(words(&help).contains(" formsim "), "{flag}: {help}");
        assert!(!help.contains("formsim.exe"), "{flag}: {help}");
        // clap's lines stay lines: the help is not escaped as one line, which would write its
        // newlines as `\n`.
        assert!(
            help.lines().count() > 3 && !help.contains("\\n"),
            "{flag}: {help}"
        );
    }
    assert_usage_error(&["run"]);
    assert_usage_error(&["-v"]);
}

#[test]
#[ignore = "FS-108"]
fn the_version_flag_ends_the_parsing() {
    assert_version(&["--version", "extra"]);
    assert_version(&["-V", "--version"]);
    // The subcommand has no version flag.
    assert_usage_error(&["run", "-V"]);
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
#[ignore = "FS-108"]
fn a_non_unicode_argument_is_a_usage_error_unless_the_version_comes_first() {
    assert_usage_error(&[non_unicode_argument()]);
    assert_version(&[OsString::from("--version"), non_unicode_argument()]);
}
