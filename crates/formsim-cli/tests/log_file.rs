//! FS-108, the pitfall of `run`'s step 3: a `log.txt` that cannot be created gives status 2,
//! not 1; nothing is written to stdout; the error has its cause, its fix and the log file's
//! place; and the run folder that the facade made stays, empty.
//!
//! Windows only. The test denies file creation in `runs/` with icacls, for Everyone by its SID
//! `*S-1-1-0`, which works in any system language. The deny is inherited by the children, and
//! it is not applied to `runs/` itself, so the facade can still make the run folder, but not
//! `log.txt` in it. The deny is removed when the test ends, also when it fails.

#![cfg(windows)]

mod common;

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use common::{fixture, formsim, names, text};

/// Everyone, by its well-known SID, so that the test does not depend on the system's language.
const EVERYONE: &str = "*S-1-1-0";

/// The deny of adding files to `runs/`, removed when it is dropped.
struct DenyAddFile {
    folder: PathBuf,
}

impl DenyAddFile {
    /// Denies Everyone adding files to `folder` and its children, but not to `folder` itself.
    #[track_caller]
    fn new(folder: &Path) -> Self {
        // Made before icacls runs, so that a failed icacls still removes what it may have set.
        let deny = Self {
            folder: folder.to_path_buf(),
        };
        let status = Command::new("icacls")
            .arg(folder)
            .arg("/deny")
            .arg(format!("{EVERYONE}:(CI)(IO)(WD)"))
            .status()
            .expect("icacls starts");
        assert!(status.success(), "icacls denies the folder: {status}");
        deny
    }
}

impl Drop for DenyAddFile {
    fn drop(&mut self) {
        // The status is not checked: a drop must not fail the test.
        let _ = Command::new("icacls")
            .arg(&self.folder)
            .arg("/remove:d")
            .arg(EVERYONE)
            .status();
    }
}

#[test]
fn a_log_that_cannot_be_created_exits_with_status_2_and_leaves_the_run_folder_empty() {
    let file = fixture("log-file-denied");
    let project_folder = file.parent().expect("the project folder").to_path_buf();
    let runs = project_folder.join("runs");
    fs::create_dir(&runs).expect("the runs folder can be made");
    let _deny = DenyAddFile::new(&runs);

    for quiet in [false, true] {
        let before = names(&runs);
        let mut args = vec![OsStr::new("run"), file.as_os_str()];
        if quiet {
            args.push(OsStr::new("--quiet"));
        }
        let output = formsim(args.as_slice());
        let stderr = text(&output.stderr);
        assert_eq!(output.status.code(), Some(2), "quiet {quiet}: {stderr}");
        // The folder's line comes only once log.txt is open, so nothing is on stdout.
        assert_eq!(text(&output.stdout), "", "quiet {quiet}");

        // The run folder that the facade made before the log failed.
        let new_name = names(&runs)
            .into_iter()
            .find(|name| !before.contains(name))
            .unwrap_or_else(|| panic!("the run folder was made: {stderr}"));
        let folder = runs.join(new_name);
        let log = folder.join("log.txt");

        // Two lines, with --quiet too: the error, cause and fix, and the log file's place. The
        // I/O error's text depends on the system's language, so only its code is checked.
        let lines: Vec<&str> = stderr.lines().collect();
        assert_eq!(lines.len(), 2, "quiet {quiet}: {stderr}");
        let head = format!(
            "error [cli.log.create]: cannot create the log file {}: ",
            log.display()
        );
        let fix = ". Fix: check that FormSim may write to the run folder and that the disk is not \
                   full";
        assert!(
            lines[0].starts_with(&head) && lines[0].ends_with(fix),
            "quiet {quiet}: {stderr}"
        );
        assert!(lines[0].contains("(os error 5)"), "quiet {quiet}: {stderr}");
        assert_eq!(lines[1], format!("  in {}", log.display()), "quiet {quiet}");

        // The folder stays, and it is empty: no log, no results.
        assert_eq!(
            names(&folder),
            Vec::<String>::new(),
            "quiet {quiet}: the run folder stays, empty"
        );
    }
}
