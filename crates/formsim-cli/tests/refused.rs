//! FS-108, criterion 2: a project that the facade refuses exits with status 2, prints each
//! diagnostic with its message ID, cause and fix, and where it is, on stderr, and makes no run
//! folder.

mod common;

use std::ffi::OsStr;
use std::fs;
use std::path::Path;

use formsim_api::{Diagnostic, Project, Severity};

use common::{
    escaped, fixture_with, formsim, project_folder, punch_stl, replace_once, text, write_project,
};

/// The lines that show `diagnostic`, as the command line prints them: its severity, its ID
/// and its display; then, if it has a file, where it is.
fn expected_lines(diagnostic: &Diagnostic) -> Vec<String> {
    let severity = match diagnostic.severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
    };
    let mut lines = vec![escaped(&format!(
        "{severity} [{}]: {diagnostic}",
        diagnostic.id
    ))];
    let location = &diagnostic.location;
    if let Some(file) = &location.file {
        let at = match (location.line, location.column) {
            (Some(line), Some(column)) => format!(", line {line}, column {column}"),
            (Some(line), None) => format!(", line {line}"),
            _ => String::new(),
        };
        lines.push(escaped(&format!("  in {}{at}", file.display())));
    }
    lines
}

/// Runs `formsim run` on `project`, with `options` after it, and checks what a refused project
/// gives: status 2, nothing on stdout, no `runs` folder in `folder`. Returns stderr's lines.
#[track_caller]
fn refused(project: &Path, folder: &Path, options: &[&str]) -> Vec<String> {
    let mut args = vec![OsStr::new("run"), project.as_os_str()];
    args.extend(options.iter().map(OsStr::new));
    let output = formsim(&args);
    let stderr = text(&output.stderr);
    assert_eq!(output.status.code(), Some(2), "{stderr}");
    assert_eq!(text(&output.stdout), "", "{stderr}");
    assert!(!folder.join("runs").exists(), "{stderr}");
    stderr.lines().map(str::to_owned).collect()
}

#[test]
#[ignore = "FS-108"]
fn every_error_of_an_invalid_project_is_printed_in_the_facades_order() {
    // Two errors: the blank's thickness is 0, and the die's STL file is missing.
    let file = fixture_with("refused-two-errors", |json| {
        replace_once(&json, r#""thickness": 1.0"#, r#""thickness": 0.0"#)
    });
    let folder = file.parent().expect("the project folder").to_path_buf();
    fs::remove_file(folder.join("tools/die.stl")).expect("the die is removed");
    let diagnostics = Project::open(&file).expect("the project opens").validate();
    let ids: Vec<&str> = diagnostics.iter().map(|d| d.id).collect();
    assert_eq!(
        ids,
        ["api.problem.thickness_not_positive", "api.stl.not_found"],
        "{diagnostics:?}"
    );

    let lines = refused(&file, &folder, &[]);
    let expected: Vec<String> = diagnostics.iter().flat_map(expected_lines).collect();
    assert_eq!(lines, expected);
    // --quiet keeps every error.
    assert_eq!(refused(&file, &folder, &["--quiet"]), expected);
    // Each with its cause and its fix.
    for diagnostic in &diagnostics {
        assert!(!diagnostic.fix.is_empty());
        assert!(
            lines.iter().any(|line| line.contains(&diagnostic.cause)
                && line.ends_with(&format!(". Fix: {}", diagnostic.fix))),
            "{diagnostic:?} in {lines:?}"
        );
    }
}

#[test]
#[ignore = "FS-108"]
fn a_missing_project_is_refused() {
    let folder = project_folder("refused-missing");
    let missing = folder.join("elsewhere");
    let diagnostic = Project::open(&missing).expect_err("there is no project");
    assert_eq!(refused(&missing, &folder, &[]), expected_lines(&diagnostic));
    assert!(!missing.exists());
}

#[test]
#[ignore = "FS-108"]
fn a_syntax_error_names_its_line_and_column() {
    let folder = project_folder("refused-syntax");
    let file = write_project(
        &folder,
        "{\n  \"format\": \"formsim-project\",\n  \"version\": 0,\n  \"blank\": {,\n}\n",
    );
    let diagnostic = Project::open(&file).expect_err("the project file is not JSON");
    assert_eq!(diagnostic.id, "api.read.syntax");
    assert!(diagnostic.location.line.is_some() && diagnostic.location.column.is_some());
    let lines = refused(&file, &folder, &[]);
    assert_eq!(lines, expected_lines(&diagnostic));
    assert!(lines[1].ends_with(&format!(
        ", line {}, column {}",
        diagnostic.location.line.unwrap_or_default(),
        diagnostic.location.column.unwrap_or_default()
    )));
}

#[test]
#[ignore = "FS-108"]
fn an_stl_syntax_error_names_its_line() {
    // The punch's STL file with a vertex that is not a number, in line 4.
    let file = fixture_with("refused-stl-line", |json| json);
    let folder = file.parent().expect("the project folder").to_path_buf();
    let punch = String::from_utf8(punch_stl()).expect("the STL file is text");
    let mut lines: Vec<&str> = punch.lines().collect();
    assert!(lines[3].trim_start().starts_with("vertex"), "{punch}");
    lines[3] = "      vertex 1.0 two 3.0";
    fs::write(folder.join("tools/punch.stl"), lines.join("\n")).expect("the punch is written");
    let diagnostics = Project::open(&file).expect("the project opens").validate();
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    let diagnostic = &diagnostics[0];
    assert!(
        diagnostic.location.line.is_some() && diagnostic.location.column.is_none(),
        "{diagnostic:?}"
    );
    let printed = refused(&file, &folder, &[]);
    assert_eq!(printed, expected_lines(diagnostic));
    assert!(printed[1].ends_with(&format!(
        ", line {}",
        diagnostic.location.line.unwrap_or_default()
    )));
}

#[test]
#[ignore = "FS-108"]
fn control_characters_from_the_project_are_escaped() {
    // Both tools have the name "Punch", ESC, "[31m", a newline and "X": a terminal would turn
    // the text red, and the newline would split the line.
    let name = "Punch\\u001b[31m\\nX";
    let file = fixture_with("refused-control-characters", |json| {
        let json = replace_once(&json, r#""name": "Punch""#, &format!(r#""name": "{name}""#));
        replace_once(&json, r#""name": "Die""#, &format!(r#""name": "{name}""#))
    });
    let folder = file.parent().expect("the project folder").to_path_buf();
    let diagnostics = Project::open(&file).expect("the project opens").validate();
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    assert!(
        diagnostics[0].cause.contains("Punch\u{1b}[31m\nX"),
        "{diagnostics:?}"
    );

    let lines = refused(&file, &folder, &[]);
    assert_eq!(lines, expected_lines(&diagnostics[0]));
    assert!(lines[0].contains(r"Punch\u{1b}[31m\nX"), "{lines:?}");
    assert!(lines.iter().all(|line| !line.chars().any(char::is_control)));
}
