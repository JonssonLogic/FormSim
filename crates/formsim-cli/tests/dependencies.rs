//! FS-108, criterion 7: formsim-cli depends on formsim-api and on no other FormSim crate
//! (R-API-01), in every kind of dependency and on every target. And its sources keep nothing
//! of the scaffold, so that the dead-code lint shows any helper that the command line does not
//! use: the test that every entry of the CLI section is used relies on the helpers.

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

/// The tasks whose scaffold is in `src/` and not yet implemented: FS-280, FS-287 and FS-288
/// (their scaffold's pull request). Each implementer removes its own task from the list, in the
/// pull request that removes the last of its markers.
const OPEN_SCAFFOLDS: &[&str] = &["FS-280", "FS-287", "FS-288"];

/// The markers that a scaffold leaves in `src/`, each followed by the task it names: a
/// `todo!("FS-NNN: …")`, a `reason = "scaffold for FS-NNN"` and an `ignore = "FS-NNN"`.
const MARKERS: [(&str, &str); 3] = [
    ("todo!(", "\"FS-"),
    ("scaffold for ", "FS-"),
    ("ignore = ", "\"FS-"),
];

#[test]
fn the_sources_keep_nothing_of_the_scaffold() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let files = rust_files(&src);
    assert!(files.len() >= 4, "{files:?}");
    // Every marker names a task of OPEN_SCAFFOLDS, so FS-108's scaffold has left nothing, and
    // every task of OPEN_SCAFFOLDS still has a marker, so an implemented task leaves the list.
    let mut named = BTreeSet::new();
    for file in files {
        let text = fs::read_to_string(&file).expect("a source file reads");
        assert!(
            !text.contains("unimplemented!("),
            "{} holds \"unimplemented!(\"",
            file.display()
        );
        for (marker, prefix) in MARKERS {
            for (at, _) in text.match_indices(marker) {
                // rustfmt may move a long message onto the next line.
                let rest = text[at + marker.len()..].trim_start();
                let task = rest
                    .strip_prefix(prefix)
                    .and_then(|after| after.get(..3))
                    .map(|digits| format!("FS-{digits}"));
                match task {
                    Some(task) if OPEN_SCAFFOLDS.contains(&task.as_str()) => {
                        named.insert(task);
                    }
                    _ => panic!(
                        "{} holds {marker:?} followed by {:?}, which names no task of \
                         OPEN_SCAFFOLDS {OPEN_SCAFFOLDS:?}",
                        file.display(),
                        rest.chars().take(16).collect::<String>()
                    ),
                }
            }
        }
    }
    for task in OPEN_SCAFFOLDS {
        assert!(
            named.contains(*task),
            "src/ holds no marker of {task} any more: remove it from OPEN_SCAFFOLDS"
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
