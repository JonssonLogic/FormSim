//! FS-108, criterion 7: formsim-cli depends on formsim-api and on no other FormSim crate
//! (R-API-01), in every kind of dependency and on every target.

use std::collections::BTreeSet;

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
