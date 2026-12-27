//! FS-108, criterion 7: formsim-cli depends on formsim-api and on no other FormSim crate
//! (R-API-01), in every kind of dependency and on every target. And its sources and tests keep
//! nothing of the scaffold of a finished task: an unfinished body fails only when it runs, an
//! ignored test never runs, and a scaffold's expectation of dead code hides from the lint a
//! helper that the command line does not use, while the test that every entry of the CLI
//! section is used relies on the helpers.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// The crates that a dependency table names: each key, or the `package` it renames.
fn crates(table: Option<&toml::Value>) -> Vec<String> {
    let Some(table) = table.and_then(toml::Value::as_table) else {
        return Vec::new();
    };
    table
        .iter()
        .map(|(key, value)| {
            value
                .get("package")
                .and_then(toml::Value::as_str)
                .unwrap_or(key)
                .to_owned()
        })
        .collect()
}

/// The crates of `manifest`'s dependencies, dev-dependencies and build-dependencies, also
/// those of each `[target.'cfg(…)'.…]` table, with the kind of each.
fn dependencies(manifest: &toml::Value) -> Vec<(String, String)> {
    const KINDS: [&str; 5] = [
        "dependencies",
        "dev-dependencies",
        "dev_dependencies",
        "build-dependencies",
        "build_dependencies",
    ];
    let mut found = Vec::new();
    let mut tables = vec![(String::new(), manifest)];
    if let Some(targets) = manifest.get("target").and_then(toml::Value::as_table) {
        tables.extend(
            targets
                .iter()
                .map(|(cfg, table)| (format!("target {cfg} "), table)),
        );
    }
    for (place, table) in tables {
        for kind in KINDS {
            for name in crates(table.get(kind)) {
                found.push((format!("{place}{kind}"), name));
            }
        }
    }
    found
}

#[test]
fn formsim_cli_depends_on_formsim_api_and_no_other_formsim_crate() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml");
    let text = std::fs::read_to_string(path).expect("the manifest reads");
    let manifest: toml::Value = toml::from_str(&text).expect("the manifest parses");
    let found = dependencies(&manifest);
    let formsim: BTreeSet<&str> = found
        .iter()
        .map(|(_, name)| name.as_str())
        .filter(|name| name.starts_with("formsim"))
        .collect();
    assert_eq!(formsim, BTreeSet::from(["formsim-api"]), "{found:?}");
    assert!(
        found.contains(&("dependencies".to_owned(), "formsim-api".to_owned())),
        "{found:?}"
    );
}

/// The Rust files in `folder` and its subfolders.
fn rust_files(folder: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(folder) = folders.pop() {
        let entries = fs::read_dir(&folder)
            .unwrap_or_else(|error| panic!("{} reads: {error}", folder.display()));
        for entry in entries {
            let path = entry.expect("an entry reads").path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                files.push(path);
            }
        }
    }
    files
}

/// The tasks whose scaffold marks may still be in the sources or the tests. Each implementer
/// removes their own task, in the pull request that removes the last of its marks. An empty
/// list keeps the check, which then allows no mark at all.
const OPEN_SCAFFOLDS: &[&str] = &["FS-280", "FS-287", "FS-288"];

/// The marks of a scaffold, each followed by the number of the task it names, and what must
/// come between the two:
///
/// - the macro `todo` and its parenthesis, which open an unfinished body's message: a quote and
///   `FS-` must follow, also on the next line, where rustfmt may move a long message, so that
///   every unfinished body is a listed task's;
/// - `ignore`, its equals sign, a quote and `FS-`, which begin an ignored test's reason;
/// - the words `scaffold` and `for`, then `FS-`, in an expectation's reason.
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

#[test]
fn the_sources_keep_nothing_of_the_scaffold() {
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for (folder, file) in [("src", "run.rs"), ("tests", "folder_write.rs")] {
        let found = rust_files(&crate_dir.join(folder));
        assert!(
            found.iter().any(|path| path.ends_with(file)),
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
            .unwrap_or_else(|error| panic!("{} reads: {error}", file.display()));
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
            "the sources and tests hold no mark of {task} any more: remove it from \
             OPEN_SCAFFOLDS"
        );
    }
}

#[test]
fn the_check_sees_renamed_and_target_specific_dependencies() {
    let manifest: toml::Value = toml::from_str(
        r#"
        [dependencies]
        api = { package = "formsim-api", path = "../formsim-api" }
        clap = "4"

        [target.'cfg(windows)'.dev-dependencies]
        formsim-core = { path = "../formsim-core" }

        [build-dependencies]
        renamed = { package = "formsim-results", path = "../formsim-results" }
        "#,
    )
    .expect("the example parses");
    let names: BTreeSet<String> = dependencies(&manifest)
        .into_iter()
        .map(|(_, name)| name)
        .collect();
    assert_eq!(
        names,
        BTreeSet::from(
            ["clap", "formsim-api", "formsim-core", "formsim-results"].map(str::to_owned)
        )
    );
}
