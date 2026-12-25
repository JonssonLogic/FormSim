//! The app's sources and tests keep nothing of the scaffold (FS-113, criterion 8). It matters
//! here more than elsewhere: no test reaches the eframe glue (`app::run`, `App` and
//! `show_native`), so an unfinished body left there would fail no other test, and an ignored
//! test left in `tests/` would never run.

use std::fs;
use std::path::{Path, PathBuf};

/// The marks of the scaffold: its unfinished bodies, its ignored tests and its expectations.
/// Each is built with `concat!`, so that this file does not hold the marks it looks for.
const MARKS: [&str; 4] = [
    concat!("todo", "!("),
    concat!("unimplemented", "!("),
    concat!("ignore = \"FS-", "113\""),
    concat!("scaffold for FS-", "113"),
];

/// Every `.rs` file under `folder`, in its subfolders too, sorted.
fn rust_files(folder: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(folder) = folders.pop() {
        let entries = fs::read_dir(&folder)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", folder.display()));
        for entry in entries {
            let path = entry.expect("an entry of the folder").path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

#[test]
#[ignore = "FS-113"]
fn the_sources_keep_nothing_of_the_scaffold() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for (folder, file) in [("src", "app.rs"), ("tests", "sources.rs")] {
        let found = rust_files(&crate_dir.join(folder));
        assert!(
            found.iter().any(|f| f.ends_with(file)),
            "the check found no {file} in {}",
            crate_dir.join(folder).display()
        );
        files.extend(found);
    }
    let mut left = Vec::new();
    for file in &files {
        let text = fs::read_to_string(file)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", file.display()));
        for (n, line) in text.lines().enumerate() {
            if MARKS.iter().any(|mark| line.contains(mark)) {
                left.push(format!("{}:{}: {}", file.display(), n + 1, line.trim()));
            }
        }
    }
    assert!(
        left.is_empty(),
        "the scaffold's marks are still in the sources:\n{}",
        left.join("\n")
    );
}
