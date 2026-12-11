//! The machine-local configuration, `formsim.local.toml` (git-ignored).
//!
//! The committed template is `formsim.local.example.toml`; the guide is
//! docs/process/dev-setup.md.

use std::path::{Path, PathBuf};

use crate::Result;
use crate::util::{git, workspace_root};

/// The file name, in the root of the main working tree.
pub const FILE_NAME: &str = "formsim.local.toml";
/// The committed template.
pub const TEMPLATE_NAME: &str = "formsim.local.example.toml";
/// Environment variable that names the file explicitly; it overrides the search.
pub const ENV_VAR: &str = "FORMSIM_LOCAL_CONFIG";

/// The parsed machine-local configuration.
#[derive(Debug)]
pub struct LocalConfig {
    /// The file it was read from.
    pub file: PathBuf,
    /// The private folder (synced, never in the repo).
    pub private_dir: PathBuf,
    /// The deny-list of private names.
    pub deny_list: PathBuf,
    /// Optional local tools and data, sorted by key.
    pub paths: Vec<(String, PathBuf)>,
}

/// The places searched for the file, in order.
///
/// A git worktree made for an agent has no copy of the git-ignored file, so after the
/// current working tree the search falls back to the main working tree.
pub fn candidates() -> Vec<PathBuf> {
    if let Some(explicit) = std::env::var_os(ENV_VAR) {
        return vec![PathBuf::from(explicit)];
    }
    let mut list = vec![workspace_root().join(FILE_NAME)];
    if let Ok(common) = git(&["rev-parse", "--path-format=absolute", "--git-common-dir"])
        && let Some(main_root) = Path::new(&common).parent()
    {
        list.push(main_root.join(FILE_NAME));
    }
    list
}

/// Finds and reads the configuration.
pub fn load() -> Result<LocalConfig> {
    let places = candidates();
    let Some(file) = places.iter().find(|p| p.is_file()) else {
        let searched: Vec<String> = places.iter().map(|p| p.display().to_string()).collect();
        return Err(format!(
            "{FILE_NAME} not found (searched: {}). Run `cargo xtask setup`, then fill in the paths",
            searched.join(", ")
        ));
    };
    let text = std::fs::read_to_string(file)
        .map_err(|e| format!("could not read {}: {e}", file.display()))?;
    parse(&text, file)
}

/// Parses the configuration text; relative paths are resolved against the file's folder.
pub fn parse(text: &str, file: &Path) -> Result<LocalConfig> {
    let where_ = file.display();
    let table: toml::Table = text
        .parse()
        .map_err(|e| format!("{where_} is not valid TOML: {e}"))?;
    let base = file.parent().unwrap_or(Path::new("."));
    let resolve = |s: &str| {
        let p = PathBuf::from(s);
        if p.is_absolute() { p } else { base.join(p) }
    };

    let private = table
        .get("private")
        .and_then(|v| v.as_table())
        .ok_or_else(|| format!("{where_}: the [private] table is missing"))?;
    let dir = private
        .get("dir")
        .and_then(|v| v.as_str())
        .ok_or_else(|| format!("{where_}: `private.dir` is missing or not a string"))?;
    let private_dir = resolve(dir);
    let deny_list = match private.get("deny_list") {
        None => private_dir.join("deny-list.txt"),
        Some(v) => resolve(
            v.as_str()
                .ok_or_else(|| format!("{where_}: `private.deny_list` is not a string"))?,
        ),
    };

    let mut paths = Vec::new();
    if let Some(value) = table.get("paths") {
        let entries = value
            .as_table()
            .ok_or_else(|| format!("{where_}: `paths` must be a table"))?;
        for (key, v) in entries {
            let s = v
                .as_str()
                .ok_or_else(|| format!("{where_}: `paths.{key}` is not a string"))?;
            paths.push((key.clone(), resolve(s)));
        }
    }

    Ok(LocalConfig {
        file: file.to_path_buf(),
        private_dir,
        deny_list,
        paths,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file() -> PathBuf {
        PathBuf::from(if cfg!(windows) {
            r"C:\repo\formsim.local.toml"
        } else {
            "/repo/formsim.local.toml"
        })
    }

    #[test]
    fn deny_list_defaults_to_the_private_folder() {
        let text = "[private]\ndir = 'secret'\n";
        let config = parse(text, &file()).unwrap();
        assert_eq!(config.private_dir, file().parent().unwrap().join("secret"));
        assert_eq!(config.deny_list, config.private_dir.join("deny-list.txt"));
        assert!(config.paths.is_empty());
    }

    #[test]
    fn relative_paths_are_resolved_against_the_file() {
        let text = "[private]\ndir = 'p'\ndeny_list = 'names.txt'\n\n[paths]\nb = 'x'\na = 'y'\n";
        let config = parse(text, &file()).unwrap();
        let base = file().parent().unwrap().to_path_buf();
        assert_eq!(config.deny_list, base.join("names.txt"));
        let keys: Vec<&str> = config.paths.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys, ["a", "b"]);
        assert_eq!(config.paths[0].1, base.join("y"));
    }

    #[test]
    fn missing_private_dir_is_an_error() {
        let error = parse("[paths]\nx = 'y'\n", &file()).unwrap_err();
        assert!(error.contains("[private]"), "{error}");
        let error = parse("[private]\ndeny_list = 'x'\n", &file()).unwrap_err();
        assert!(error.contains("private.dir"), "{error}");
    }

    #[test]
    fn a_path_that_is_not_a_string_is_an_error() {
        let error = parse("[private]\ndir = 'p'\n[paths]\nx = 3\n", &file()).unwrap_err();
        assert!(error.contains("paths.x"), "{error}");
    }
}
