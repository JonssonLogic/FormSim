//! `cargo xtask status`: writes STATUS.md, the project status for reading on GitHub.
//!
//! STATUS.md is generated from:
//! - the Backlog.md files: `backlog/tasks/`, `backlog/completed/` and `backlog/milestones/`;
//! - the ADRs in `docs/decisions/`: their `- Status:` and `- Needs owner:` lines;
//! - `docs/research/papers-needed.md`: the table rows whose last cell is `needed`.
//!
//! The output depends only on those files, so it does not change when nothing on the board
//! changed. The orchestrator commits it with every Done and journal commit
//! (docs/process/orchestrator.md). `--check` reports whether STATUS.md is current.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

use crate::Result;
use crate::util::workspace_root;

/// The generated file, in the workspace root.
const STATUS_FILE: &str = "STATUS.md";
/// How many done tasks "Recently done" lists.
const RECENT_DONE: usize = 10;
/// Quoted notes are cut to this many characters.
const QUOTE_LEN: usize = 160;

/// The start of a note entry: a date and the separator, e.g. `2026-12-11 · `.
static NOTE_START: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\d{4}-\d{2}-\d{2} · ").expect("valid regex"));
/// The branch named in a claim note, e.g. `Branch: task/FS-101-project-schema.`
static BRANCH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"Branch: ([A-Za-z0-9_./-]+)").expect("valid regex"));

/// One task, as far as STATUS.md needs it.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Task {
    /// The task ID, e.g. `FS-101`.
    pub id: String,
    /// The title.
    pub title: String,
    /// The status, e.g. `In Progress`.
    pub status: String,
    /// The assignees, e.g. `@implementer-b`.
    pub assignees: Vec<String>,
    /// The labels, e.g. `tier-b`.
    pub labels: Vec<String>,
    /// The milestone ID, e.g. `m-1`; empty if none.
    pub milestone: String,
    /// When the task last changed (Backlog.md's `updated_date`, else `created_date`).
    pub updated: String,
    /// The board order, if set.
    pub ordinal: Option<u64>,
    /// The implementation notes.
    pub notes: String,
}

/// An architecture decision record, as far as STATUS.md needs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Adr {
    /// The file name in `docs/decisions/`.
    pub file: String,
    /// The first `# ` heading.
    pub title: String,
    /// The value of the `- Status:` line, e.g. `Proposed`.
    pub status: String,
    /// Whether the `- Needs owner:` line says `yes`.
    pub needs_owner: bool,
}

/// Everything STATUS.md is generated from.
#[derive(Debug, Default)]
pub struct Board {
    /// All tasks, in no particular order.
    pub tasks: Vec<Task>,
    /// Milestone IDs and titles, sorted by ID.
    pub milestones: Vec<(String, String)>,
    /// The ADRs.
    pub adrs: Vec<Adr>,
    /// The citations of the papers still to fetch.
    pub papers: Vec<String>,
}

/// Entry point of `cargo xtask status`.
pub fn run(args: &[String]) -> Result {
    let check = match args {
        [] => false,
        [flag] if flag == "--check" => true,
        _ => {
            return Err(format!(
                "usage: cargo xtask status [--check] (got `{}`)",
                args.join(" ")
            ));
        }
    };
    let root = workspace_root();
    let text = render(&load(&root)?);
    let path = root.join(STATUS_FILE);
    if check {
        let current = read_optional(&path)?.unwrap_or_default();
        if current.replace("\r\n", "\n") != text {
            return Err(format!(
                "{STATUS_FILE} is out of date: run `cargo xtask status` and commit it"
            ));
        }
        println!("{STATUS_FILE} is up to date");
        return Ok(());
    }
    std::fs::write(&path, &text).map_err(|e| format!("could not write {}: {e}", path.display()))?;
    println!("wrote {}", path.display());
    Ok(())
}

/// Reads the board from the files under `root`.
pub fn load(root: &Path) -> Result<Board> {
    let mut board = Board::default();
    for dir in ["backlog/tasks", "backlog/completed"] {
        for (name, text) in read_markdown_files(&root.join(dir))? {
            board
                .tasks
                .push(parse_task(&text).map_err(|e| format!("{dir}/{name}: {e}"))?);
        }
    }
    for (name, text) in read_markdown_files(&root.join("backlog/milestones"))? {
        let (lines, _) = split_front_matter(&text)
            .ok_or_else(|| format!("backlog/milestones/{name}: no front matter"))?;
        let fields = parse_front_matter(&lines);
        board
            .milestones
            .push((scalar(&fields, "id"), scalar(&fields, "title")));
    }
    board.milestones.sort();
    for (name, text) in read_markdown_files(&root.join("docs/decisions"))? {
        board.adrs.push(parse_adr(&name, &text));
    }
    if let Some(text) = read_optional(&root.join("docs/research/papers-needed.md"))? {
        board.papers = papers_needed(&text);
    }
    Ok(board)
}

/// Reads a file; a missing file is `None`, any other error is an error.
fn read_optional(path: &Path) -> Result<Option<String>> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("could not read {}: {e}", path.display())),
    }
}

/// The `.md` files of a folder as (file name, text), sorted by name; a missing folder is empty.
fn read_markdown_files(dir: &Path) -> Result<Vec<(String, String)>> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("could not read {}: {e}", dir.display())),
    };
    let mut files = Vec::new();
    for entry in entries {
        let path = entry
            .map_err(|e| format!("could not read {}: {e}", dir.display()))?
            .path();
        if path.extension().is_some_and(|ext| ext == "md") {
            let text = std::fs::read_to_string(&path)
                .map_err(|e| format!("could not read {}: {e}", path.display()))?;
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            files.push((name, text));
        }
    }
    files.sort();
    Ok(files)
}

/// A front-matter value: a scalar or a list.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Value {
    Scalar(String),
    List(Vec<String>),
}

/// Splits a Markdown file into its front-matter lines (between `---` lines) and its body.
fn split_front_matter(text: &str) -> Option<(Vec<&str>, &str)> {
    let rest = text.strip_prefix("---")?;
    let rest = rest
        .strip_prefix("\r\n")
        .or_else(|| rest.strip_prefix('\n'))?;
    let mut lines = Vec::new();
    let mut offset = 0;
    for line in rest.split_inclusive('\n') {
        offset += line.len();
        let line = line.trim_end_matches(['\r', '\n']);
        if line == "---" {
            return Some((lines, &rest[offset..]));
        }
        lines.push(line);
    }
    None
}

/// Parses the simple YAML that Backlog.md writes: `key: value`, `key: []`, `key: [a, b]`, and
/// `key:` followed by `  - item` lines. Values may be single- or double-quoted.
fn parse_front_matter(lines: &[&str]) -> BTreeMap<String, Value> {
    let mut fields = BTreeMap::new();
    let mut open_list: Option<String> = None;
    for line in lines {
        if let Some(item) = line.trim_start().strip_prefix("- ") {
            if let Some(key) = &open_list
                && let Some(Value::List(items)) = fields.get_mut(key)
            {
                items.push(unquote(item.trim()));
            }
            continue;
        }
        open_list = None;
        if line.starts_with(' ') {
            continue;
        }
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let key = key.trim().to_string();
        let value = value.trim();
        let parsed = if value.is_empty() {
            open_list = Some(key.clone());
            Value::List(Vec::new())
        } else if let Some(inner) = value.strip_prefix('[').and_then(|v| v.strip_suffix(']')) {
            Value::List(
                inner
                    .split(',')
                    .map(|item| unquote(item.trim()))
                    .filter(|item| !item.is_empty())
                    .collect(),
            )
        } else {
            Value::Scalar(unquote(value))
        };
        fields.insert(key, parsed);
    }
    fields
}

/// Removes YAML quotes: `'it''s'` → `it's`, `"say \"hi\""` → `say "hi"`.
fn unquote(value: &str) -> String {
    if value.len() >= 2 {
        if let Some(inner) = value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')) {
            return inner.replace("''", "'");
        }
        if let Some(inner) = value.strip_prefix('"').and_then(|v| v.strip_suffix('"')) {
            return inner.replace("\\\"", "\"").replace("\\\\", "\\");
        }
    }
    value.to_string()
}

/// A scalar field, or an empty string.
fn scalar(fields: &BTreeMap<String, Value>, key: &str) -> String {
    match fields.get(key) {
        Some(Value::Scalar(value)) => value.clone(),
        _ => String::new(),
    }
}

/// A list field; a scalar counts as a list of one.
fn list(fields: &BTreeMap<String, Value>, key: &str) -> Vec<String> {
    match fields.get(key) {
        Some(Value::List(items)) => items.clone(),
        Some(Value::Scalar(value)) => vec![value.clone()],
        None => Vec::new(),
    }
}

/// The text of a Backlog.md section such as `NOTES`, between its BEGIN and END markers.
fn section<'a>(body: &'a str, name: &str) -> &'a str {
    let begin = format!("<!-- SECTION:{name}:BEGIN -->");
    let end = format!("<!-- SECTION:{name}:END -->");
    body.split_once(begin.as_str())
        .and_then(|(_, rest)| rest.split_once(end.as_str()))
        .map_or("", |(inside, _)| inside.trim())
}

/// Parses one Backlog.md task file.
pub fn parse_task(text: &str) -> Result<Task> {
    let (lines, body) = split_front_matter(text).ok_or("no front matter")?;
    let fields = parse_front_matter(&lines);
    let id = scalar(&fields, "id");
    if id.is_empty() {
        return Err("the front matter has no `id`".to_string());
    }
    let mut updated = scalar(&fields, "updated_date");
    if updated.is_empty() {
        updated = scalar(&fields, "created_date");
    }
    Ok(Task {
        id,
        title: scalar(&fields, "title"),
        status: scalar(&fields, "status"),
        assignees: list(&fields, "assignee"),
        labels: list(&fields, "labels"),
        milestone: scalar(&fields, "milestone"),
        updated,
        ordinal: scalar(&fields, "ordinal").parse().ok(),
        notes: section(body, "NOTES").to_string(),
    })
}

/// Parses an ADR: its `# ` title and its `- Status:` and `- Needs owner:` lines.
pub fn parse_adr(file: &str, text: &str) -> Adr {
    let title = text
        .lines()
        .find_map(|line| line.strip_prefix("# "))
        .unwrap_or(file)
        .trim()
        .to_string();
    let field = |name: &str| {
        text.lines()
            .find_map(|line| line.trim().strip_prefix("- ")?.strip_prefix(name))
            .map(|value| value.trim().to_string())
            .unwrap_or_default()
    };
    Adr {
        file: file.to_string(),
        title,
        status: field("Status:"),
        needs_owner: field("Needs owner:").eq_ignore_ascii_case("yes"),
    }
}

/// The first cell of every table row whose last cell is `needed`.
pub fn papers_needed(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            let inner = line.trim().strip_prefix('|')?.strip_suffix('|')?;
            let cells: Vec<&str> = inner.split('|').map(str::trim).collect();
            let last = cells.last()?;
            (cells.len() >= 2 && last.eq_ignore_ascii_case("needed")).then(|| cells[0].to_string())
        })
        .collect()
}

/// Splits implementation notes into entries. An entry starts with a line such as
/// `2026-12-11 · Opus 5.5 · …`; each entry is returned on one line.
fn note_entries(notes: &str) -> Vec<String> {
    let mut entries = Vec::new();
    let mut current = String::new();
    for line in notes.lines() {
        if NOTE_START.is_match(line) && !current.trim().is_empty() {
            entries.push(collapse(&current));
            current.clear();
        }
        current.push_str(line);
        current.push('\n');
    }
    if !current.trim().is_empty() {
        entries.push(collapse(&current));
    }
    entries
}

/// Joins the words of a text with single spaces.
fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Cuts a text to `QUOTE_LEN` characters, ending with `…` when it was longer.
fn shorten(text: &str) -> String {
    if text.chars().count() <= QUOTE_LEN {
        return text.to_string();
    }
    let cut: String = text.chars().take(QUOTE_LEN - 1).collect();
    format!("{}…", cut.trim_end())
}

/// Makes text safe inside a Markdown table cell.
fn cell(text: &str) -> String {
    text.replace('|', "\\|")
}

/// The reason in the last note that says `Blocked:`.
fn blocked_reason(task: &Task) -> String {
    note_entries(&task.notes)
        .iter()
        .rev()
        .find_map(|entry| {
            entry
                .split_once("Blocked:")
                .map(|(_, reason)| shorten(reason.trim()))
        })
        .unwrap_or_else(|| "no reason recorded (add a note that says `Blocked:` and why)".into())
}

/// The branch named in the last claim note, or an empty string.
fn branch(task: &Task) -> String {
    BRANCH
        .captures_iter(&task.notes)
        .last()
        .map(|caps| caps[1].trim_end_matches('.').to_string())
        .unwrap_or_default()
}

/// The first label with a prefix, without the prefix, e.g. `tier-b` → `b`.
fn label_value<'a>(task: &'a Task, prefix: &str) -> &'a str {
    task.labels
        .iter()
        .find_map(|label| label.strip_prefix(prefix))
        .unwrap_or("")
}

/// Sort key for IDs such as `FS-009` and `FS-101`: the prefix, then the number.
fn id_key(id: &str) -> (String, u64) {
    let (prefix, number) = id.rsplit_once('-').unwrap_or((id, ""));
    (prefix.to_string(), number.parse().unwrap_or(u64::MAX))
}

/// The date part of a timestamp such as `2026-12-11T20:26:18Z` or `2026-12-11 20:26`.
fn date(timestamp: &str) -> &str {
    timestamp.get(..10).unwrap_or(timestamp)
}

/// Renders STATUS.md.
pub fn render(board: &Board) -> String {
    let mut tasks: Vec<&Task> = board.tasks.iter().collect();
    tasks.sort_by_key(|task| id_key(&task.id));
    let with_status = |status: &str| -> Vec<&Task> {
        tasks
            .iter()
            .copied()
            .filter(|task| task.status.eq_ignore_ascii_case(status))
            .collect()
    };
    let is_done = |task: &Task| task.status.eq_ignore_ascii_case("Done");

    let as_of = board
        .tasks
        .iter()
        .map(|task| task.updated.as_str())
        .max()
        .unwrap_or("");
    let as_of = as_of.get(..16).unwrap_or(as_of).replace('T', " ");

    let mut out = vec![
        "# FormSim status".to_string(),
        String::new(),
        "Generated by `cargo xtask status` from the task board (`backlog/`), the ADRs and".into(),
        "`docs/research/papers-needed.md`. Do not edit it by hand; docs/process/workflow.md".into(),
        format!("explains the process. Board state as of {as_of} UTC."),
        String::new(),
        "## Waiting for you".to_string(),
        String::new(),
    ];
    let mut waiting = Vec::new();
    for task in tasks
        .iter()
        .filter(|task| !is_done(task) && task.labels.iter().any(|l| l == "needs-owner"))
    {
        let last = note_entries(&task.notes).pop().unwrap_or_default();
        waiting.push(format!(
            "- **{}** {} ({}): {}",
            task.id,
            task.title,
            task.status,
            shorten(&last)
        ));
    }
    for adr in board
        .adrs
        .iter()
        .filter(|adr| adr.needs_owner && adr.status.eq_ignore_ascii_case("Proposed"))
    {
        waiting.push(format!(
            "- **Decision:** {} (`docs/decisions/{}`)",
            adr.title, adr.file
        ));
    }
    for paper in &board.papers {
        waiting.push(format!(
            "- **Paper to fetch:** {paper} (`docs/research/papers-needed.md`)"
        ));
    }
    if waiting.is_empty() {
        waiting.push("Nothing is waiting for you.".into());
    }
    out.extend(waiting);

    out.extend([String::new(), "## Blocked".into(), String::new()]);
    let blocked = with_status("Blocked");
    if blocked.is_empty() {
        out.push("No task is blocked.".into());
    }
    for task in blocked {
        out.push(format!(
            "- **{}** {}: {}",
            task.id,
            task.title,
            blocked_reason(task)
        ));
    }

    out.extend([String::new(), "## In progress".into(), String::new()]);
    let active: Vec<&Task> = tasks
        .iter()
        .copied()
        .filter(|task| {
            task.status.eq_ignore_ascii_case("In Progress")
                || task.status.eq_ignore_ascii_case("Review")
        })
        .collect();
    if active.is_empty() {
        out.push("No task is in progress.".into());
    } else {
        out.push("| Task | Title | Status | Assignee | Branch |".into());
        out.push("|---|---|---|---|---|".into());
        for task in active {
            out.push(format!(
                "| {} | {} | {} | {} | {} |",
                task.id,
                cell(&task.title),
                task.status,
                cell(&task.assignees.join(", ")),
                cell(&branch(task))
            ));
        }
    }

    out.extend([String::new(), "## Ready queue".into(), String::new()]);
    let mut ready = with_status("Ready");
    ready.sort_by_key(|task| (task.ordinal.unwrap_or(u64::MAX), id_key(&task.id)));
    if ready.is_empty() {
        out.push("No task is ready.".into());
    } else {
        out.push("| Task | Title | Tier | Lane |".into());
        out.push("|---|---|---|---|".into());
        for task in ready {
            out.push(format!(
                "| {} | {} | {} | {} |",
                task.id,
                cell(&task.title),
                label_value(task, "tier-").to_uppercase(),
                label_value(task, "lane-")
            ));
        }
    }

    out.extend([
        String::new(),
        "## Milestone progress".into(),
        String::new(),
        "| Milestone | Done | Tasks |".into(),
        "|---|---|---|".into(),
    ]);
    let mut counts: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for task in &tasks {
        let entry = counts.entry(task.milestone.as_str()).or_default();
        entry.1 += 1;
        if is_done(task) {
            entry.0 += 1;
        }
    }
    for (id, title) in &board.milestones {
        let (done, total) = counts.remove(id.as_str()).unwrap_or_default();
        let name = if title.is_empty() { id } else { title };
        out.push(format!("| {} | {done} | {total} |", cell(name)));
    }
    for (id, (done, total)) in counts {
        let name = if id.is_empty() { "(no milestone)" } else { id };
        out.push(format!("| {} | {done} | {total} |", cell(name)));
    }

    out.extend([String::new(), "## Recently done".into(), String::new()]);
    let mut done: Vec<&Task> = tasks.iter().copied().filter(|t| is_done(t)).collect();
    done.sort_by(|a, b| {
        b.updated
            .cmp(&a.updated)
            .then_with(|| id_key(&a.id).cmp(&id_key(&b.id)))
    });
    if done.is_empty() {
        out.push("No task is done yet.".into());
    } else {
        out.push("| Task | Title | Done |".into());
        out.push("|---|---|---|".into());
        for task in done.into_iter().take(RECENT_DONE) {
            out.push(format!(
                "| {} | {} | {} |",
                task.id,
                cell(&task.title),
                date(&task.updated)
            ));
        }
    }

    let mut text = out.join("\n");
    text.push('\n');
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    const TASK: &str = "---
id: FS-009
title: 'formsim --version prints the version, it''s tiny'
status: In Progress
assignee:
  - '@implementer-b'
created_date: '2026-12-11T20:26:18Z'
updated_date: '2026-12-11T20:41:30Z'
labels:
  - tier-b
  - lane-core
milestone: m-0
dependencies: []
ordinal: 9000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Toy task.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-11 · Opus 5.5 (orchestrator) · Claimed. Branch: task/FS-009-cli-version. Agent: implementer-b.

2026-12-12 · Opus 5.5 (orchestrator) · Blocked: the
specification contradicts itself.
<!-- SECTION:NOTES:END -->
";

    fn task(id: &str, status: &str, labels: &[&str], updated: &str) -> Task {
        Task {
            id: id.into(),
            title: format!("Title of {id}"),
            status: status.into(),
            labels: labels.iter().map(|l| l.to_string()).collect(),
            milestone: "m-1".into(),
            updated: updated.into(),
            ..Task::default()
        }
    }

    #[test]
    fn a_task_file_is_parsed() {
        let task = parse_task(TASK).unwrap();
        assert_eq!(task.id, "FS-009");
        assert_eq!(
            task.title,
            "formsim --version prints the version, it's tiny"
        );
        assert_eq!(task.status, "In Progress");
        assert_eq!(task.assignees, ["@implementer-b"]);
        assert_eq!(task.labels, ["tier-b", "lane-core"]);
        assert_eq!(task.milestone, "m-0");
        assert_eq!(task.updated, "2026-12-11T20:41:30Z");
        assert_eq!(task.ordinal, Some(9000));
        assert!(task.notes.starts_with("2026-12-11 · Opus 5.5"));
        assert!(task.notes.ends_with("contradicts itself."));
    }

    #[test]
    fn crlf_files_and_inline_lists_are_parsed() {
        let text =
            "---\r\nid: FS-1\r\nlabels: [tier-a, \"lane-core\"]\r\nassignee: []\r\n---\r\nbody\r\n";
        let task = parse_task(text).unwrap();
        assert_eq!(task.id, "FS-1");
        assert_eq!(task.labels, ["tier-a", "lane-core"]);
        assert!(task.assignees.is_empty());
        assert_eq!(task.updated, "");
    }

    #[test]
    fn a_file_without_front_matter_or_id_is_an_error() {
        assert!(parse_task("no front matter").is_err());
        assert!(parse_task("---\ntitle: x\n---\n").is_err());
        assert!(parse_task("---\nid: FS-1\n").is_err());
    }

    #[test]
    fn quotes_are_removed() {
        assert_eq!(unquote("'it''s'"), "it's");
        assert_eq!(unquote(r#""say \"hi\"""#), r#"say "hi""#);
        assert_eq!(unquote("'"), "'");
        assert_eq!(unquote("plain: text"), "plain: text");
    }

    #[test]
    fn notes_give_the_branch_and_the_blocked_reason() {
        let task = parse_task(TASK).unwrap();
        assert_eq!(branch(&task), "task/FS-009-cli-version");
        assert_eq!(
            blocked_reason(&task),
            "the specification contradicts itself."
        );
        let entries = note_entries(&task.notes);
        assert_eq!(entries.len(), 2);
        assert!(entries[1].starts_with("2026-12-12 · "));
    }

    #[test]
    fn a_blocked_task_without_a_reason_says_so() {
        let task = task("FS-5", "Blocked", &[], "2026-12-11");
        assert!(blocked_reason(&task).starts_with("no reason recorded"));
    }

    #[test]
    fn long_quotes_are_shortened() {
        let long = "x".repeat(QUOTE_LEN + 10);
        let short = shorten(&long);
        assert_eq!(short.chars().count(), QUOTE_LEN);
        assert!(short.ends_with('…'));
        assert_eq!(shorten("short"), "short");
    }

    #[test]
    fn adrs_are_parsed() {
        let text = "# ADR-0003: Contact search\n\n- Status: Proposed\n- Date: 2026-12-11\n- Needs owner: yes\n";
        let adr = parse_adr("0003-contact-search.md", text);
        assert_eq!(adr.title, "ADR-0003: Contact search");
        assert_eq!(adr.status, "Proposed");
        assert!(adr.needs_owner);
        let index = parse_adr("README.md", "Decisions index\n");
        assert_eq!(index.title, "README.md");
        assert_eq!(index.status, "");
        assert!(!index.needs_owner);
    }

    #[test]
    fn papers_marked_needed_are_listed() {
        let text = "\
| Citation | DOI | Why | Task | Status |
|---|---|---|---|---|
| Lee et al. 1996, NUMISHEET'96 | – | S-rail data | FS-252 | needed |
| Keeler 1965 | – | FLC | FS-405 | fetched |
| not a row
";
        assert_eq!(papers_needed(text), ["Lee et al. 1996, NUMISHEET'96"]);
    }

    #[test]
    fn ids_sort_by_number() {
        let mut ids = vec!["FS-101", "FS-009", "FS-010"];
        ids.sort_by_key(|id| id_key(id));
        assert_eq!(ids, ["FS-009", "FS-010", "FS-101"]);
    }

    #[test]
    fn an_empty_board_renders_every_section() {
        let text = render(&Board::default());
        for heading in [
            "## Waiting for you",
            "## Blocked",
            "## In progress",
            "## Ready queue",
            "## Milestone progress",
            "## Recently done",
        ] {
            assert!(text.contains(heading), "missing {heading}");
        }
        assert!(text.contains("Nothing is waiting for you."));
        assert!(text.ends_with('\n'));
    }

    #[test]
    fn the_board_is_rendered_into_its_sections() {
        let mut claimed = task("FS-102", "In Progress", &["tier-a"], "2026-12-12T09:00:00Z");
        claimed.assignees = vec!["@implementer-a".into()];
        claimed.notes = "2026-12-12 · Opus 5.5 · Claimed. Branch: task/FS-102-results.".into();
        let mut owner = task("FS-103", "To Do", &["needs-owner"], "2026-12-11");
        owner.notes = "2026-12-11 · Opus 5.5 · Which mesher?".into();
        let board = Board {
            tasks: vec![
                task("FS-101", "Ready", &["tier-b", "lane-core"], "2026-12-11"),
                claimed,
                owner,
                task("FS-001", "Done", &[], "2026-12-10T08:00:00Z"),
                task("FS-002", "Done", &[], "2026-12-11T08:00:00Z"),
            ],
            milestones: vec![("m-1".into(), "M1 Walking skeleton".into())],
            adrs: vec![Adr {
                file: "0001-x.md".into(),
                title: "ADR-0001: X".into(),
                status: "Proposed".into(),
                needs_owner: true,
            }],
            papers: vec!["Keeler 1965".into()],
        };
        let text = render(&board);
        assert!(text.contains(
            "- **FS-103** Title of FS-103 (To Do): 2026-12-11 · Opus 5.5 · Which mesher?"
        ));
        assert!(text.contains("- **Decision:** ADR-0001: X (`docs/decisions/0001-x.md`)"));
        assert!(text.contains("- **Paper to fetch:** Keeler 1965"));
        assert!(text.contains(
            "| FS-102 | Title of FS-102 | In Progress | @implementer-a | task/FS-102-results |"
        ));
        assert!(text.contains("| FS-101 | Title of FS-101 | B | core |"));
        assert!(text.contains("| M1 Walking skeleton | 2 | 5 |"));
        assert!(text.contains("Board state as of 2026-12-12 09:00 UTC."));
        let recent = text.split("## Recently done").nth(1).unwrap();
        assert!(recent.find("FS-002").unwrap() < recent.find("FS-001").unwrap());
        assert_eq!(text, render(&board), "rendering must be deterministic");
    }

    #[test]
    fn the_repository_board_loads() {
        let board = load(&workspace_root()).unwrap();
        assert!(board.tasks.iter().any(|task| task.id == "FS-001"));
        assert!(!board.milestones.is_empty());
    }
}
