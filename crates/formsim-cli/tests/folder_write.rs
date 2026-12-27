//! FS-280: a run folder whose path cannot be written to stdout stops `formsim run` before the
//! run starts, with status 2: the error `cli.folder.write`, with its cause and fix, on stderr
//! and as an ERROR line in `log.txt`, and a run folder that holds the log and nothing else.
//!
//! Windows only. The test gives `formsim` a stdout that it cannot write to: a handle of an
//! existing file, opened for reading only, so that every write fails with
//! ERROR_ACCESS_DENIED (os error 5). On Unix such a descriptor fails with EBADF, which Rust's
//! stdout takes as a success, so the test would not see a failure there.

#![cfg(windows)]

mod common;

use std::fs::{self, File};
use std::process::{Command, Stdio};

use common::{fixture, log_messages, names, text};

/// The fix of `cli.folder.write`, as both the error's line and the log's line end.
const FIX: &str = ". Fix: let stdout go to a terminal, to a file that can be written or to a \
                   program that reads it, and run the project again";

#[test]
#[ignore = "FS-280"]
fn a_stdout_that_cannot_be_written_stops_the_run_before_it_starts_with_status_2() {
    let file = fixture("folder-write");
    let project_folder = file.parent().expect("the project folder").to_path_buf();
    let runs = project_folder.join("runs");
    let read_only = project_folder.join("stdout.txt");
    fs::write(&read_only, "").expect("the stdout file can be made");

    for quiet in [false, true] {
        let before = if runs.exists() {
            names(&runs)
        } else {
            Vec::new()
        };
        let mut command = Command::new(env!("CARGO_BIN_EXE_formsim"));
        command.arg("run").arg(&file);
        if quiet {
            command.arg("--quiet");
        }
        let stdout = File::open(&read_only).expect("the stdout file opens for reading");
        let output = command
            .stdin(Stdio::null())
            .stdout(Stdio::from(stdout))
            .stderr(Stdio::piped())
            .output()
            .expect("the formsim binary starts");
        let stderr = text(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "quiet {quiet}: {stderr}");
        // Nothing reached the file. That holds by construction, since the handle is read-only;
        // it shows that the test gave the stdout it meant to.
        assert_eq!(
            fs::read(&read_only).expect("the stdout file reads"),
            b"",
            "quiet {quiet}"
        );

        // The run folder that the facade made before the write failed.
        let new_name = names(&runs)
            .into_iter()
            .find(|name| !before.contains(name))
            .unwrap_or_else(|| panic!("quiet {quiet}: the run folder was made: {stderr}"));
        let folder = runs.join(new_name);

        // Two lines, with --quiet too: the error, with its cause and fix, and the run folder.
        // The I/O error's text depends on the system's language, so only its code is checked.
        let lines: Vec<&str> = stderr.lines().collect();
        assert_eq!(lines.len(), 2, "quiet {quiet}: {stderr}");
        let cause = format!(
            "cannot write the run folder's path {} to stdout: ",
            folder.display()
        );
        assert!(
            lines[0].starts_with(&format!("error [cli.folder.write]: {cause}"))
                && lines[0].ends_with(FIX),
            "quiet {quiet}: {stderr}"
        );
        assert!(lines[0].contains("(os error 5)"), "quiet {quiet}: {stderr}");
        assert_eq!(
            lines[1],
            format!("  in {}", folder.display()),
            "quiet {quiet}"
        );

        // No run started: the folder holds the log, and no results file.
        assert_eq!(names(&folder), ["log.txt"], "quiet {quiet}");
        // The log says why, in one ERROR line: the error's message, without the ID. Neither
        // line holds a control character, so stderr's escaping changes nothing in it.
        let log = fs::read_to_string(folder.join("log.txt")).expect("the log reads");
        let messages = log_messages(&log);
        assert_eq!(messages.len(), 1, "quiet {quiet}: {log}");
        let (level, message) = &messages[0];
        assert_eq!(level, "ERROR", "quiet {quiet}: {log}");
        assert_eq!(
            Some(message.as_str()),
            lines[0].strip_prefix("error [cli.folder.write]: "),
            "quiet {quiet}: {log}"
        );
    }
}
