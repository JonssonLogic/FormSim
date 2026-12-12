//! `cargo xtask status`: writes STATUS.md, the project status for reading on GitHub.
//!
//! STATUS.md is generated from:
//! - the Backlog.md files: `backlog/tasks/`, `backlog/completed/` and `backlog/milestones/`;
//! - the ADRs in `docs/decisions/`: their `- Status:` and `- Needs owner:` lines;
//! - `docs/research/papers-needed.md`: the table rows whose last cell is `needed`.
//!
//! The output depends only on those files, so it does not change when nothing on the board
//! changed. The orchestrator regenerates it before every board commit
//! (docs/process/workflow.md). `--check` reports whether STATUS.md is current.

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
/// The task branch named in a claim note, e.g. `Branch: task/FS-101-project-schema.`
static BRANCH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"Branch: `?(task/[A-Za-z0-9_./-]+)").expect("valid regex"));

/// One task, as far as STATUS.md needs it.
#[derive(Debug, Default, Clone, PartialEq)]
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
    /// The board order, if set. Backlog.md writes fractions such as `1062.5` when a task is
    /// moved between two others.
    pub ordinal: Option<f64>,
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
        if !is_current(read_optional(&path)?.as_deref(), &text) {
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

/// Whether the committed STATUS.md (`None` when it is missing) matches the generated text. Line
/// endings do not count, because git may check the file out with CRLF.
fn is_current(committed: Option<&str>, generated: &str) -> bool {
    committed.is_some_and(|text| text.replace("\r\n", "\n") == generated)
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
        let adr = parse_adr(&name, &text);
        if adr.status.is_empty() && !name.eq_ignore_ascii_case("README.md") {
            eprintln!("warning: docs/decisions/{name} has no `- Status:` line that xtask can read");
        }
        board.adrs.push(adr);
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
    let mut open_block: Option<(String, Block, Vec<&str>)> = None;
    for line in lines {
        if let Some((_, _, block_lines)) = &mut open_block {
            if line.starts_with(' ') || line.trim().is_empty() {
                block_lines.push(line.trim());
                continue;
            }
            if let Some((key, block, block_lines)) = open_block.take() {
                fields.insert(key, Value::Scalar(block.join(&block_lines)));
            }
        }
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
        } else if let Some(block) = Block::from_header(value) {
            open_block = Some((key, block, Vec::new()));
            continue;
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
    if let Some((key, block, block_lines)) = open_block {
        fields.insert(key, Value::Scalar(block.join(&block_lines)));
    }
    fields
}

/// A YAML block scalar. Backlog.md writes a title longer than 78 characters as `title: >-`
/// followed by indented lines.
#[derive(Debug, Clone, Copy)]
enum Block {
    /// `>`: single line breaks become spaces, and an empty line becomes a line break.
    Folded,
    /// `|`: line breaks are kept.
    Literal,
}

impl Block {
    /// Recognises a block header such as `>-`, `|` or `>2+`.
    fn from_header(value: &str) -> Option<Block> {
        let block = match value.chars().next()? {
            '>' => Block::Folded,
            '|' => Block::Literal,
            _ => return None,
        };
        value[1..]
            .chars()
            .all(|c| c.is_ascii_digit() || c == '-' || c == '+')
            .then_some(block)
    }

    /// Joins the block's lines, given without their indentation. Trailing line breaks are
    /// dropped whatever the header says, and deeper indentation is not kept: FormSim's files
    /// use blocks only for long one-line values.
    fn join(self, lines: &[&str]) -> String {
        let text = match self {
            Block::Literal => lines.join("\n"),
            Block::Folded => {
                let mut text = String::new();
                for line in lines {
                    if line.is_empty() {
                        text.push('\n');
                    } else {
                        if !text.is_empty() && !text.ends_with('\n') {
                            text.push(' ');
                        }
                        text.push_str(line);
                    }
                }
                text
            }
        };
        text.trim_end().to_string()
    }
}

/// Removes YAML quotes: `'it''s'` → `it's`, `"say \"hi\""` → `say "hi"`.
fn unquote(value: &str) -> String {
    if value.len() >= 2 {
        if let Some(inner) = value.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')) {
            return inner.replace("''", "'");
        }
        if let Some(inner) = value.strip_prefix('"').and_then(|v| v.strip_suffix('"')) {
            return unescape(inner);
        }
    }
    value.to_string()
}

/// Decodes the escapes of a YAML double-quoted string in one pass: `\"`, `\\`, `\t`, `\_` (a
/// non-breaking space, which Backlog.md writes), `\x41`, `\u00e9` and the others. An escape it
/// does not know is kept as written.
fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        let Some(escape) = chars.next() else {
            out.push('\\');
            break;
        };
        let simple = match escape {
            '0' => Some('\0'),
            'a' => Some('\u{7}'),
            'b' => Some('\u{8}'),
            't' | '\t' => Some('\t'),
            'n' => Some('\n'),
            'v' => Some('\u{b}'),
            'f' => Some('\u{c}'),
            'r' => Some('\r'),
            'e' => Some('\u{1b}'),
            ' ' => Some(' '),
            '"' => Some('"'),
            '/' => Some('/'),
            '\\' => Some('\\'),
            'N' => Some('\u{85}'),
            '_' => Some('\u{a0}'),
            'L' => Some('\u{2028}'),
            'P' => Some('\u{2029}'),
            _ => None,
        };
        if let Some(decoded) = simple {
            out.push(decoded);
            continue;
        }
        let digits = match escape {
            'x' => 2,
            'u' => 4,
            'U' => 8,
            _ => 0,
        };
        let hex: String = chars.clone().take(digits).collect();
        let decoded =
            (digits > 0 && hex.len() == digits && hex.chars().all(|c| c.is_ascii_hexdigit()))
                .then(|| u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32))
                .flatten();
        match decoded {
            Some(decoded) => {
                out.push(decoded);
                chars.nth(digits - 1);
            }
            None => {
                out.push('\\');
                out.push(escape);
            }
        }
    }
    out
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
    let ordinal = match scalar(&fields, "ordinal").as_str() {
        "" => None,
        text => Some(
            text.parse::<f64>()
                .ok()
                .filter(|value| value.is_finite())
                .ok_or_else(|| format!("the ordinal `{text}` is not a number"))?,
        ),
    };
    Ok(Task {
        id,
        title: scalar(&fields, "title"),
        status: scalar(&fields, "status"),
        assignees: list(&fields, "assignee"),
        labels: list(&fields, "labels"),
        milestone: scalar(&fields, "milestone"),
        updated,
        ordinal,
        notes: section(body, "NOTES").to_string(),
    })
}

/// Parses an ADR: its `# ` title and its `- Status:` and `- Needs owner:` lines. The names may
/// be bold (`- **Status:** Proposed`), and `Needs owner` counts as yes when its value starts
/// with `yes`, as in `yes (contract change)`.
pub fn parse_adr(file: &str, text: &str) -> Adr {
    let title = text
        .lines()
        .find_map(|line| line.strip_prefix("# "))
        .unwrap_or(file)
        .trim()
        .to_string();
    let field = |name: &str| {
        text.lines()
            .find_map(|line| {
                let line = line.trim().strip_prefix("- ")?.replace('*', "");
                line.strip_prefix(name)
                    .map(|value| value.trim().to_string())
            })
            .unwrap_or_default()
    };
    let needs_owner = field("Needs owner:");
    Adr {
        file: file.to_string(),
        title,
        status: field("Status:"),
        needs_owner: needs_owner
            .get(..3)
            .is_some_and(|start| start.eq_ignore_ascii_case("yes")),
    }
}

/// The first cell of every table row whose last cell is `needed`. The outer pipes of a row are
/// optional, as in GitHub Markdown.
pub fn papers_needed(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            let line = line.trim();
            if !line.contains('|') {
                return None;
            }
            let inner = line.strip_prefix('|').unwrap_or(line);
            let inner = inner.strip_suffix('|').unwrap_or(inner);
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

/// The task branch named in the last claim note, or an empty string.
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
    let as_of = match as_of.get(..16).unwrap_or(as_of).replace('T', " ") {
        stamp if stamp.is_empty() => "The board has no tasks yet.".to_string(),
        stamp => format!("Board state as of {stamp} UTC."),
    };

    let mut out = vec![
        "# FormSim status".to_string(),
        String::new(),
        "Generated by `cargo xtask status` from the task board (`backlog/`), the ADRs and".into(),
        "`docs/research/papers-needed.md`. Do not edit it by hand; docs/process/workflow.md".into(),
        format!("explains the process. {as_of}"),
        String::new(),
        "## Waiting for you".to_string(),
        String::new(),
    ];
    let mut waiting = Vec::new();
    for task in tasks
        .iter()
        .filter(|task| !is_done(task) && task.labels.iter().any(|l| l == "needs-owner"))
    {
        let last = note_entries(&task.notes)
            .pop()
            .unwrap_or_else(|| "(no note)".into());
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
    ready.sort_by(|a, b| {
        let order = |task: &Task| task.ordinal.unwrap_or(f64::INFINITY);
        order(a)
            .total_cmp(&order(b))
            .then_with(|| id_key(&a.id).cmp(&id_key(&b.id)))
    });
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
        out.push("| Task | Title | Last updated |".into());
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
        assert_eq!(task.ordinal, Some(9000.0));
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
    fn folded_and_literal_values_are_joined() {
        // Backlog.md folds a title longer than 78 characters into a `>-` block.
        let text = "---\nid: FS-1\ntitle: >-\n  cargo xtask doctor checks that the Claude Code\n  plugins are installed for this repository\nlabels:\n  - tier-b\n---\n";
        let task = parse_task(text).unwrap();
        assert_eq!(
            task.title,
            "cargo xtask doctor checks that the Claude Code plugins are installed for this repository"
        );
        assert_eq!(task.labels, ["tier-b"]);

        let fields = parse_front_matter(&[
            "literal: |-",
            "  line one",
            "  - not a list item",
            "",
            "  line three",
            "folded: >2+",
            "  first",
            "  line",
            "",
            "  second paragraph",
            "",
        ]);
        assert_eq!(
            fields["literal"],
            Value::Scalar("line one\n- not a list item\n\nline three".into())
        );
        assert_eq!(
            fields["folded"],
            Value::Scalar("first line\nsecond paragraph".into())
        );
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
        // Backlog.md writes a non-breaking space as `\_`.
        assert_eq!(unquote(r#""Hill 1948\_yield""#), "Hill 1948\u{a0}yield");
        assert_eq!(unquote(r#""a\tb\\c\/d""#), "a\tb\\c/d");
        assert_eq!(unquote(r#""\x41\u00e9\U0001F600""#), "A\u{e9}\u{1F600}");
        // Unknown, short or signed escapes stay as written.
        assert_eq!(unquote(r#""\q \x4 \x+1 \""#), r#"\q \x4 \x+1 \"#);
    }

    #[test]
    fn fractional_ordinals_order_the_ready_queue() {
        let task_text = "---\nid: FS-1\nordinal: 1062.5\n---\n";
        assert_eq!(parse_task(task_text).unwrap().ordinal, Some(1062.5));
        assert!(parse_task("---\nid: FS-1\nordinal: soon\n---\n").is_err());
        assert!(parse_task("---\nid: FS-1\nordinal: NaN\n---\n").is_err());

        let ready = |id: &str, ordinal: Option<f64>| Task {
            ordinal,
            ..task(id, "Ready", &[], "2026-12-11")
        };
        let board = Board {
            tasks: vec![
                ready("FS-1", Some(2000.0)),
                ready("FS-2", None),
                ready("FS-3", Some(1062.5)),
                ready("FS-4", Some(3000.0)),
            ],
            ..Board::default()
        };
        let text = render(&board);
        let queue = text.split("## Ready queue").nth(1).unwrap();
        let position = |id: &str| queue.find(&format!("| {id} |")).unwrap();
        assert!(position("FS-3") < position("FS-1"));
        assert!(position("FS-1") < position("FS-4"));
        assert!(position("FS-4") < position("FS-2"));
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
    fn only_task_branches_count() {
        // Only task branches count, also in backticks; a verifier branch is not the task's.
        let mut claimed = task("FS-5", "In Progress", &[], "2026-12-11");
        claimed.notes = "2026-12-11 · Opus 5.5 · Claimed. Branch: `task/FS-5-x`.\n\
                      2026-12-12 · Opus 5.5 · Verifier started. Branch: verify/FS-5-x."
            .into();
        assert_eq!(branch(&claimed), "task/FS-5-x");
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

        let bold = "# ADR-0004: X\n\n- **Status:** Proposed\n- **Needs owner:** yes (contract)\n";
        let adr = parse_adr("0004-x.md", bold);
        assert_eq!(adr.status, "Proposed");
        assert!(adr.needs_owner);
        assert!(!parse_adr("0005-x.md", "- Needs owner: no\n").needs_owner);
    }

    #[test]
    fn papers_marked_needed_are_listed() {
        let text = "\
| Citation | DOI | Why | Task | Status |
|---|---|---|---|---|
| Lee et al. 1996, NUMISHEET'96 | – | S-rail data | FS-252 | needed |
| Keeler 1965 | – | FLC | FS-405 | fetched |
| not a row
Hill 1948 | – | yield function | FS-201 | needed
";
        assert_eq!(
            papers_needed(text),
            ["Lee et al. 1996, NUMISHEET'96", "Hill 1948"]
        );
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
        assert!(text.contains("explains the process. The board has no tasks yet.\n"));
        assert!(text.ends_with('\n'));

        let silent = Board {
            tasks: vec![task("FS-1", "To Do", &["needs-owner"], "2026-12-11")],
            ..Board::default()
        };
        assert!(render(&silent).contains("- **FS-1** Title of FS-1 (To Do): (no note)"));
    }

    #[test]
    fn check_compares_without_line_endings() {
        assert!(is_current(Some("a\nb\n"), "a\nb\n"));
        assert!(is_current(Some("a\r\nb\r\n"), "a\nb\n"));
        assert!(!is_current(Some("a\n"), "a\nb\n"));
        assert!(!is_current(None, "a\n"));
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
        let mut reversed = board;
        reversed.tasks.reverse();
        reversed.adrs.reverse();
        assert_eq!(text, render(&reversed), "the input order must not matter");
    }

    #[test]
    fn the_repository_board_loads() {
        let board = load(&workspace_root()).unwrap();
        assert!(board.tasks.iter().any(|task| task.id == "FS-001"));
        assert!(!board.milestones.is_empty());
    }
}
