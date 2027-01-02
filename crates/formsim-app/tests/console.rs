//! A release build of the app has no console window (FS-284, the owner's decision of
//! 2026-12-26): started from the file manager, it opens only its own window. Debug builds keep
//! the console, where Rust prints a panic's message. No test can start a release build, so
//! this one reads `main.rs`.

#[test]
#[ignore = "FS-284"]
fn a_release_build_has_no_console_window() {
    let main = include_str!("../src/main.rs");
    let attribute = r#"#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]"#;
    assert!(
        main.lines().any(|line| line == attribute),
        "main.rs must hold the line {attribute}"
    );
}
