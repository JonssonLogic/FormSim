//! The app's sources keep nothing of the scaffold (FS-113, criterion 8). It matters here more
//! than elsewhere: no test reaches the eframe glue (`app::run`, `App` and `show_native`), so a
//! `todo!()` left there would fail no other test.

use std::fs;
use std::path::{Path, PathBuf};

/// The marks of the scaffold: its unfinished bodies, its ignored tests and its expectations.
const MARKS: [&str; 4] = [
    "todo!(",
    "unimplemented!(",
    "ignore = \"FS-113\"",
    "scaffold for FS-113",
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
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let files = rust_files(&src);
    assert!(
        files.iter().any(|f| f.ends_with("app.rs")),
        "the check found no sources in {}",
        src.display()
    );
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
