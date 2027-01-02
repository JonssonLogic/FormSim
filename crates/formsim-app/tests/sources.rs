//! The app's sources and tests keep nothing of a scaffold once its task is done (FS-113,
//! criterion 8). It matters here more than elsewhere: no test reaches the eframe glue
//! (`app::run`, `App` and `show_native`), so an unfinished body left there would fail no other
//! test, and an ignored test left in `tests/` would never run.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// The tasks whose scaffold marks may still be in the app's sources or tests. Each implementer
/// removes their own task, in the pull request that removes the last of its marks. An empty
/// list keeps the check, which then allows no mark at all.
const OPEN_SCAFFOLDS: &[&str] = &["FS-284", "FS-286"];

/// The marks of a scaffold, each followed by the number of the task it names, and what must
/// come between the two:
///
/// - the macro `todo` and its parenthesis, which open an unfinished body's message: a quote and
///   `FS-` must follow, also on the next line, where rustfmt may move a long message, so that
///   every unfinished body is a listed task's;
/// - `ignore`, its equals sign, a quote and `FS-`, which begin an ignored test's reason;
/// - the words `scaffold` and `for`, then `FS-`, in an expectation's reason or a stand-in's
///   comment.
///
/// An ignored test or an expectation for any other reason is no scaffold's, and the check
/// leaves it alone. Each mark is built with `concat!`, so that this file holds none of them.
const MARKS: [(&str, &str); 3] = [
    (concat!("todo", "!("), "\"FS-"),
    (concat!("ignore", " = \"FS-"), ""),
    (concat!("scaffold", " for FS-"), ""),
];

/// What no scaffold leaves and no finished code holds, built in the same way: the macro
/// `unimplemented` and its parenthesis, and an `ignore` attribute without a reason.
const FORBIDDEN: [&str; 2] = [concat!("unimplemented", "!("), concat!("#[ignore", "]")];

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
        for forbidden in FORBIDDEN {
            for (at, _) in text.match_indices(forbidden) {
                left.push(format!("{}:{}: {forbidden}", file.display(), line(at)));
            }
        }
        for (mark, between) in MARKS {
            for (at, _) in text.match_indices(mark) {
                let rest = text[at + mark.len()..].trim_start();
                let task = rest.strip_prefix(between).map(|after| {
                    let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
                    format!("FS-{digits}")
                });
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
