//! The app's sources and tests keep nothing of a scaffold once its task is done (FS-113,
//! criterion 8). It matters here more than elsewhere: no test reaches the eframe glue
//! (`app::run`, `App` and `show_native`), so an unfinished body left there would fail no other
//! test, and an ignored test left in `tests/` would never run.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// The tasks whose scaffold is in the app's sources or tests and not yet implemented: FS-286
/// (its scaffold's pull request). Each implementer removes their own task from the list, and
/// from this comment, in the pull request that removes the last of its marks.
const OPEN_SCAFFOLDS: &[&str] = &["FS-286"];

/// The marks of a scaffold, each followed by the task it names, with or without a quote
/// before it: the macro `todo` and its parenthesis, which open an unfinished body's message;
/// `ignore` and its equals sign, which give an ignored test's reason; and the words `scaffold`
/// and `for`, which an expectation's reason holds. Each mark is built with `concat!`, so that
/// this file does not hold the marks it looks for.
const MARKS: [(&str, &str); 3] = [
    (concat!("todo", "!("), "\"FS-"),
    (concat!("ignore", " = "), "\"FS-"),
    (concat!("scaffold", " for "), "FS-"),
];

/// A mark that no scaffold leaves, built in the same way.
const FORBIDDEN: &str = concat!("unimplemented", "!(");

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
    // Every mark names a task of OPEN_SCAFFOLDS, so a finished task's scaffold has left
    // nothing, and every task of OPEN_SCAFFOLDS still has a mark, so a finished task leaves the
    // list.
    let mut left = Vec::new();
    let mut named = BTreeSet::new();
    for file in &files {
        let text = fs::read_to_string(file)
            .unwrap_or_else(|e| panic!("cannot read {}: {e}", file.display()));
        let line = |at: usize| text[..at].matches('\n').count() + 1;
        for (at, _) in text.match_indices(FORBIDDEN) {
            left.push(format!("{}:{}: {FORBIDDEN}", file.display(), line(at)));
        }
        for (mark, prefix) in MARKS {
            for (at, _) in text.match_indices(mark) {
                // rustfmt may move a long message onto the next line.
                let rest = text[at + mark.len()..].trim_start();
                let task = rest
                    .strip_prefix(prefix)
                    .and_then(|after| after.get(..3))
                    .map(|digits| format!("FS-{digits}"));
                match task {
                    Some(task) if OPEN_SCAFFOLDS.contains(&task.as_str()) => {
                        named.insert(task);
                    }
                    _ => left.push(format!(
                        "{}:{}: {mark}{}",
                        file.display(),
                        line(at),
                        rest.chars().take(16).collect::<String>()
                    )),
                }
            }
        }
    }
    assert!(
        left.is_empty(),
        "marks of a scaffold whose task is not in OPEN_SCAFFOLDS {OPEN_SCAFFOLDS:?}:\n{}",
        left.join("\n")
    );
    for task in OPEN_SCAFFOLDS {
        assert!(
            named.contains(*task),
            "the sources hold no mark of {task} any more: remove it from OPEN_SCAFFOLDS"
        );
    }
}
