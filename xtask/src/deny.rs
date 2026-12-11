//! `cargo xtask deny-scan`: blocks private names from reaching the repository.
//!
//! The names are regular expressions in a deny-list that lives in the private folder,
//! never in the repo. The git hooks installed by `cargo xtask setup` run this scan on
//! every commit. Reports give the place and the deny-list line, never the matched text,
//! so the names do not spread through logs either.
//!
//! The scan fails closed: without the local configuration or the deny-list it refuses.

use std::path::Path;

use regex::{Regex, RegexBuilder};

use crate::util::git_bytes;
use crate::{Result, local};

/// The compiled deny-list.
#[derive(Debug)]
pub struct DenyList {
    /// Each rule with the line it came from in the deny-list file (1-based).
    rules: Vec<(usize, Regex)>,
}

/// One match: where it was found and which deny-list line matched.
#[derive(Debug, PartialEq, Eq)]
pub struct Hit {
    /// A file path, `<path> (file name)`, or a description of the scanned text.
    pub place: String,
    /// The line within the scanned text (1-based).
    pub line: usize,
    /// The deny-list line that matched (1-based).
    pub rule_line: usize,
}

impl DenyList {
    /// Reads the deny-list file.
    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path).map_err(|e| {
            format!(
                "could not read the deny-list {}: {e}. Check `private.deny_list` in {}",
                path.display(),
                local::FILE_NAME
            )
        })?;
        Self::parse(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// Parses deny-list text: one case-insensitive regular expression per line;
    /// empty lines and lines starting with `#` are skipped.
    pub fn parse(text: &str) -> Result<Self> {
        let mut rules = Vec::new();
        for (index, raw) in text.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let regex = RegexBuilder::new(line)
                .case_insensitive(true)
                .build()
                .map_err(|e| {
                    format!("line {} is not a valid regular expression: {e}", index + 1)
                })?;
            rules.push((index + 1, regex));
        }
        if rules.is_empty() {
            return Err("the deny-list has no rules".into());
        }
        Ok(Self { rules })
    }

    /// The number of rules.
    pub fn len(&self) -> usize {
        self.rules.len()
    }

    /// Scans text line by line.
    pub fn scan(&self, text: &str, place: &str) -> Vec<Hit> {
        let mut hits = Vec::new();
        for (index, line) in text.lines().enumerate() {
            for (rule_line, regex) in &self.rules {
                if regex.is_match(line) {
                    hits.push(Hit {
                        place: place.to_string(),
                        line: index + 1,
                        rule_line: *rule_line,
                    });
                }
            }
        }
        hits
    }

    /// Scans a path name and the file's bytes. Binary content is scanned as lossy UTF-8,
    /// which still finds names stored as plain text, for example in CAD metadata.
    pub fn scan_file_content(&self, path: &str, bytes: &[u8]) -> Vec<Hit> {
        let mut hits = self.scan(path, &format!("{path} (file name)"));
        hits.extend(self.scan(&String::from_utf8_lossy(bytes), path));
        hits
    }
}

/// Entry point of `cargo xtask deny-scan`.
pub fn run(args: &[String]) -> Result {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let mode = match args.as_slice() {
        ["--staged"] => Mode::Staged,
        ["--file", path] => Mode::File(path),
        ["--tracked"] => Mode::Tracked,
        _ => {
            return Err("usage: cargo xtask deny-scan --staged | --file <path> | --tracked".into());
        }
    };
    let config = local::load()
        .map_err(|e| format!("the private-name check cannot run, so it blocks: {e}"))?;
    let list = DenyList::load(&config.deny_list)?;
    let (scanned, hits) = match mode {
        Mode::Staged => scan_staged(&list)?,
        Mode::File(path) => {
            let bytes = std::fs::read(path).map_err(|e| format!("could not read {path}: {e}"))?;
            (1, list.scan(&String::from_utf8_lossy(&bytes), path))
        }
        Mode::Tracked => scan_tracked(&list)?,
    };
    report(&hits)?;
    if matches!(mode, Mode::Tracked) {
        println!("deny-scan: no private names in {scanned} tracked files");
    }
    Ok(())
}

enum Mode<'a> {
    Staged,
    File(&'a str),
    Tracked,
}

/// Scans what the next commit would contain: added, copied, modified and renamed files.
fn scan_staged(list: &DenyList) -> Result<(usize, Vec<Hit>)> {
    let names = git_bytes(&[
        "diff",
        "--cached",
        "--name-only",
        "-z",
        "--diff-filter=ACMR",
    ])?;
    let mut hits = Vec::new();
    let mut scanned = 0;
    for path in split_nul(&names) {
        let blob = git_bytes(&["show", &format!(":{path}")])?;
        hits.extend(list.scan_file_content(&path, &blob));
        scanned += 1;
    }
    Ok((scanned, hits))
}

/// Scans every tracked file as it is in the working tree; returns the file count and hits.
pub fn scan_tracked(list: &DenyList) -> Result<(usize, Vec<Hit>)> {
    let root = crate::util::workspace_root();
    let names = git_bytes(&["ls-files", "-z"])?;
    let mut hits = Vec::new();
    let mut scanned = 0;
    for path in split_nul(&names) {
        // A tracked file deleted in the working tree has nothing to scan but its name.
        let bytes = std::fs::read(root.join(&path)).unwrap_or_default();
        hits.extend(list.scan_file_content(&path, &bytes));
        scanned += 1;
    }
    Ok((scanned, hits))
}

fn split_nul(bytes: &[u8]) -> Vec<String> {
    bytes
        .split(|b| *b == 0)
        .filter(|part| !part.is_empty())
        .map(|part| String::from_utf8_lossy(part).into_owned())
        .collect()
}

/// Prints the hits, if any, and turns them into an error.
pub fn report(hits: &[Hit]) -> Result {
    if hits.is_empty() {
        return Ok(());
    }
    eprintln!("Private names found. The matched text is not shown; the deny-list line is:");
    for hit in hits {
        eprintln!(
            "  {}:{}  (deny-list line {})",
            hit.place, hit.line, hit.rule_line
        );
    }
    eprintln!(
        "Remove them before committing. In tracked text, a private model is called only \
         \"a private model\" (CLAUDE.md, Confidentiality)."
    );
    Err(format!("blocked: {} private-name matches", hits.len()))
}

#[cfg(test)]
mod tests {
    use super::*;

    // Made-up names: the real deny-list never appears in the repository.
    const LIST: &str = "# comment\n\nalpha.?widget\n  # indented comment\nzeta\n";

    #[test]
    fn comments_and_empty_lines_are_skipped() {
        let list = DenyList::parse(LIST).unwrap();
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn matches_are_case_insensitive_and_report_lines() {
        let list = DenyList::parse(LIST).unwrap();
        let hits = list.scan(
            "fine\nAn Alpha-Widget here\nZETA and alphawidget\n",
            "notes.md",
        );
        assert_eq!(
            hits,
            vec![
                Hit {
                    place: "notes.md".into(),
                    line: 2,
                    rule_line: 3
                },
                Hit {
                    place: "notes.md".into(),
                    line: 3,
                    rule_line: 3
                },
                Hit {
                    place: "notes.md".into(),
                    line: 3,
                    rule_line: 5
                },
            ]
        );
    }

    #[test]
    fn clean_text_has_no_hits() {
        let list = DenyList::parse(LIST).unwrap();
        assert!(list.scan("the private multi-punch model", "x").is_empty());
    }

    #[test]
    fn file_names_and_binary_content_are_scanned() {
        let list = DenyList::parse(LIST).unwrap();
        let bytes = [0xff, 0x00, b'z', b'e', b't', b'a', 0x80];
        let hits = list.scan_file_content("models/alpha_widget.step", &bytes);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].place, "models/alpha_widget.step (file name)");
        assert_eq!(hits[1].place, "models/alpha_widget.step");
    }

    #[test]
    fn an_empty_or_invalid_list_is_an_error() {
        assert!(DenyList::parse("# only comments\n\n").is_err());
        let error = DenyList::parse("ok\n(unclosed\n").unwrap_err();
        assert!(error.contains("line 2"), "{error}");
    }

    #[test]
    fn nul_separated_names_are_split() {
        assert_eq!(split_nul(b"a.rs\0dir/b c.md\0"), vec!["a.rs", "dir/b c.md"]);
        assert!(split_nul(b"").is_empty());
    }
}
