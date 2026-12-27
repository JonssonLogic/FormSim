//! What the command line prints: every line comes from the CLI section of the string table
//! (`formsim_api::strings::cli`, R-UX-04), through [`text`], which records in unit tests the
//! IDs it renders (ADR-0011, "The clients' own messages").
//!
//! The lines that hold text from the project or from the user, the diagnostics and clap's
//! messages, have their control characters escaped ([`escape_controls`]): a project's names
//! and values come from its file, and a terminal would act on an escape sequence among them
//! (FS-101's note). The one exception is the run folder's path on stdout, which
//! [`crate::run::run`] writes as it is, so that a script reads the path itself.

use std::path::Path;

use formsim_api::strings::{Arg, Entry, cli};
use formsim_api::{Diagnostic, Location, Severity};

/// The text of `entry` with `args` filled in ([`Entry::render`]). Every text the command line
/// prints goes through this function or [`fix`], so that the unit tests can check that every
/// entry of the CLI section is used.
pub(crate) fn text(entry: &'static Entry, args: &[Arg<'_>]) -> String {
    record(entry.id);
    entry.render(args)
}

/// The fix of `entry` with `args` filled in ([`Entry::render_fix`]); the empty string for an
/// entry without a fix, which the CLI's errors never are. Records the ID as [`text`] does.
pub(crate) fn fix(entry: &'static Entry, args: &[Arg<'_>]) -> String {
    record(entry.id);
    entry.render_fix(args).unwrap_or_default()
}

/// `line` with each control character (`char::is_control`: U+0000 to U+001F and U+007F to
/// U+009F) written as `char::escape_default` writes it: `\t`, `\r`, `\n`, or `\u{…}` in
/// lowercase hexadecimal without leading zeros, such as `\u{1b}` for ESC. Every other
/// character stays as it is: backslashes, so that Windows paths read as paths, and letters
/// outside ASCII, such as "ε̄p" and "ν".
///
/// For example, `"Punch\u{1b}[31m\nX"` becomes `Punch\u{1b}[31m\nX`, written with a
/// backslash where the control characters were.
pub(crate) fn escape_controls(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    for c in line.chars() {
        if c.is_control() {
            out.extend(c.escape_default());
        } else {
            out.push(c);
        }
    }
    out
}

/// A number for a progress or summary line: `value` rounded to 4 significant digits, then
/// written as Rust's `{:?}` writes an f64, which is the shortest form that reads back as the
/// rounded value. So 0.0055 gives `0.0055`, 0.005512345 gives `0.005512`, 1.7525e-5 gives
/// `1.752e-5` or `1.753e-5` (the nearest f64 decides), 20.0 gives `20.0` and 0.0 gives
/// `0.0`. One way: format with `{:.3e}`, parse that back into an f64, and format the result
/// with `{:?}`. NaN gives `NaN`, and the infinities `inf` and `-inf`.
pub(crate) fn short(value: f64) -> String {
    // `{:.3e}` always gives a text that parses back, NaN and the infinities too.
    let rounded: f64 = format!("{value:.3e}").parse().unwrap_or(value);
    format!("{rounded:?}")
}

/// The lines that show `diagnostic`: [`lines`] of its severity, its ID, its display
/// (`{field}: {cause}. Fix: {fix}`, or `{cause}. Fix: {fix}` without a field) and its location.
pub(crate) fn diagnostic_lines(diagnostic: &Diagnostic) -> Vec<String> {
    lines(
        diagnostic.severity,
        diagnostic.id,
        &diagnostic.to_string(),
        &diagnostic.location,
    )
}

/// The lines of an error of the command line's own, from `entry`, which has a fix: [`lines`]
/// of an error with the entry's ID, the message [`cli::MESSAGE`] (`{cause}. Fix: {fix}`) with
/// the entry's text and fix filled in from `args`, and a location that has only `file`.
pub(crate) fn error_lines(
    entry: &'static Entry,
    args: &[Arg<'_>],
    file: Option<&Path>,
) -> Vec<String> {
    let cause = text(entry, args);
    let fix_text = fix(entry, args);
    let message = text(cli::MESSAGE, &[("cause", &cause), ("fix", &fix_text)]);
    let mut location = Location::default();
    location.file = file.map(Path::to_path_buf);
    lines(Severity::Error, entry.id, &message, &location)
}

/// The message of `entry`, which has a fix, with its text and fix filled in from `args`:
/// [`cli::MESSAGE`], `{cause}. Fix: {fix}`, as the first line of [`error_lines`] and
/// [`warning_lines`] shows it, without the ID and unescaped. The command line's own errors
/// write it into `log.txt` as an ERROR line, as the facade writes its failures there without
/// an ID (FS-280; FS-288 uses it too).
#[cfg_attr(not(test), expect(dead_code, reason = "scaffold for FS-280"))]
pub(crate) fn message(entry: &'static Entry, args: &[Arg<'_>]) -> String {
    let _ = (cli::MESSAGE, args);
    todo!("FS-280: the message of {}", entry.id)
}

/// The lines of a warning of the command line's own, from `entry`, which has a fix: as
/// [`error_lines`], but [`lines`] of a warning. The first line is
/// `warning [{id}]: {cause}. Fix: {fix}`, with the entry's ID.
#[cfg_attr(not(test), expect(dead_code, reason = "scaffold for FS-287"))]
pub(crate) fn warning_lines(
    entry: &'static Entry,
    args: &[Arg<'_>],
    file: Option<&Path>,
) -> Vec<String> {
    let _ = (args, file);
    todo!("FS-287: the lines of the warning {}", entry.id)
}

/// The lines that show a message of `severity` with the message ID `id` and the text
/// `message`, at `location`, each with its control characters escaped ([`escape_controls`]):
///
/// 1. [`cli::ERROR`] for an error or [`cli::WARNING`] for a warning, with `id` and
///    `message`: `error [api.stl.not_found]: /tools/1/geometry/file: the STL file
///    tools/die.stl does not exist. Fix: …`;
/// 2. if the location names a file, two spaces and then where:
///    - [`cli::IN_FILE_LINE_COLUMN`] with the file, the line and the column, when it has a
///      line and a column: `  in C:\p\formsim-project.json, line 3, column 7`;
///    - [`cli::IN_FILE_LINE`] with the file and the line, when it has a line but no column;
///    - [`cli::IN_FILE`] with the file, otherwise: `  in C:\p\runs\…\forming.fsres`.
///
///    A location without a file gives no second line, whatever else it has.
///
/// The file is written with `Path::display`. The rest of the location (the field, the tool,
/// the step, the time, the element and the node) is not shown here: the field is in the
/// diagnostic's display, and the step, the time, the element and the node are in its cause.
pub(crate) fn lines(
    severity: Severity,
    id: &str,
    message: &str,
    location: &Location,
) -> Vec<String> {
    let head = match severity {
        Severity::Error => cli::ERROR,
        Severity::Warning => cli::WARNING,
    };
    let mut out = vec![escape_controls(&text(
        head,
        &[("id", &id), ("message", &message)],
    ))];
    if let Some(file) = &location.file {
        let file = escape_controls(&file.display().to_string());
        let place = match (location.line, location.column) {
            (Some(line), Some(column)) => text(
                cli::IN_FILE_LINE_COLUMN,
                &[("file", &file), ("line", &line), ("column", &column)],
            ),
            (Some(line), None) => text(cli::IN_FILE_LINE, &[("file", &file), ("line", &line)]),
            (None, _) => text(cli::IN_FILE, &[("file", &file)]),
        };
        out.push(format!("  {place}"));
    }
    out
}

/// The whole percentage of `end_time` that `time` has reached: ⌊100 · time / end_time⌋, kept
/// within 0 to 100, so that a time past the end time gives 100. A quotient that is not a
/// number gives 0.
pub(crate) fn percent(time: f64, end_time: f64) -> u64 {
    let quotient = 100.0 * time / end_time;
    if quotient.is_nan() {
        0
    } else {
        // Clamped to 0 to 100 first, so the floor is in range.
        quotient.clamp(0.0, 100.0).floor() as u64
    }
}

/// The progress line at `time` of `end_time`, both in s: [`cli::PROGRESS`] with the time and
/// the end time as [`short`] writes them, and [`percent`]: `t = 0.0055 s of 0.011 s (50 %)`.
pub(crate) fn progress_line(time: f64, end_time: f64) -> String {
    let (time, end_time_text, now) = (short(time), short(end_time), percent(time, end_time));
    text(
        cli::PROGRESS,
        &[
            ("time", &time),
            ("end_time", &end_time_text),
            ("percent", &now),
        ],
    )
}

/// Which progress reports become lines: the first report, and then each report whose
/// [`percent`] is greater than that of the last line. A run's progress then gives at most
/// 101 lines, from 0 % to 100 %, however often the solver reports.
#[derive(Debug, Default)]
pub(crate) struct ProgressLines {
    /// The percentage of the last line, or `None` before the first.
    last: Option<u64>,
}

impl ProgressLines {
    /// The [`progress_line`] for the report at `time` of `end_time`, if it is the first report
    /// or its percentage is greater than the last line's; otherwise `None`.
    pub(crate) fn line(&mut self, time: f64, end_time: f64) -> Option<String> {
        let now = percent(time, end_time);
        if self.last.is_some_and(|last| now <= last) {
            return None;
        }
        self.last = Some(now);
        Some(progress_line(time, end_time))
    }
}

/// The line after a completed run: [`cli::COMPLETED`] with the steps, the time in s as
/// [`short`] writes it, the states, and the largest energy balance error in %, as [`short`]
/// writes it: 100 times `largest_balance_error`, which is a fraction, as the facade's
/// `Summary::largest_balance_error` gives it. For example, `completed_line(840, 0.00035, 21,
/// 2.85e-4)` gives `completed: 840 steps to t = 0.00035 s, 21 states, largest energy balance
/// error 0.0285 %`.
pub(crate) fn completed_line(
    steps: u64,
    time: f64,
    states: u64,
    largest_balance_error: f64,
) -> String {
    let (time, balance) = (short(time), short(100.0 * largest_balance_error));
    text(
        cli::COMPLETED,
        &[
            ("steps", &steps),
            ("time", &time),
            ("states", &states),
            ("balance", &balance),
        ],
    )
}

/// The line after a cancelled run: [`cli::CANCELLED`] with the steps, the time in s as
/// [`short`] writes it, and the states. The command line never cancels a run in M1 (it has
/// no Ctrl-C handling), so only a unit test shows this line.
pub(crate) fn cancelled_line(steps: u64, time: f64, states: u64) -> String {
    let time = short(time);
    text(
        cli::CANCELLED,
        &[("steps", &steps), ("time", &time), ("states", &states)],
    )
}

// The IDs rendered since the last `take_used`, for the test that every entry of the CLI section
// is used (FS-108, criterion 7). One set for the whole test process, not one per thread: the
// progress lines are rendered on the run's pool thread that calls the progress callback.
#[cfg(test)]
static USED: std::sync::Mutex<std::collections::BTreeSet<&'static str>> =
    std::sync::Mutex::new(std::collections::BTreeSet::new());

/// Notes that the entry `id` was rendered: in unit tests only.
fn record(id: &'static str) {
    #[cfg(test)]
    USED.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .insert(id);
    #[cfg(not(test))]
    let _ = id;
}

/// The IDs of the entries rendered by any thread since the last call.
#[cfg(test)]
pub(crate) fn take_used() -> std::collections::BTreeSet<&'static str> {
    std::mem::take(
        &mut *USED
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
    )
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use formsim_api::Project;

    use super::*;

    #[test]
    fn control_characters_are_escaped_and_everything_else_is_kept() {
        assert_eq!(
            escape_controls("Punch\u{1b}[31m\nX"),
            "Punch\\u{1b}[31m\\nX"
        );
        assert_eq!(escape_controls("a\tb\rc"), "a\\tb\\rc");
        // The C0 and C1 controls and DEL, not only those below U+0020.
        assert_eq!(
            escape_controls("\u{0}\u{7}\u{7f}\u{85}\u{9b}\u{9f}"),
            "\\u{0}\\u{7}\\u{7f}\\u{85}\\u{9b}\\u{9f}"
        );
        // Backslashes, quotes, letters outside ASCII and characters that are not control
        // characters stay as they are, also a backslash that looks like an escape.
        for kept in [
            r"C:\p\tools\die.stl",
            r#"the tool "Punch" isn't 'Die' \u{1b} \n"#,
            "ε̄p, ν, σy = 300 MPa, t/mm³",
            "\u{a0}\u{200b}\u{2028}\u{feff}",
            "",
        ] {
            assert_eq!(escape_controls(kept), kept, "{kept:?}");
        }
    }

    #[test]
    fn numbers_have_4_significant_digits_in_their_shortest_form() {
        for (value, text) in [
            (0.0055, "0.0055"),
            (0.011, "0.011"),
            (0.005_512_345, "0.005512"),
            (0.012_345_6, "0.01235"),
            (123_456.0, "123500.0"),
            (20.0, "20.0"),
            (0.0, "0.0"),
            (-0.5, "-0.5"),
            (1e-5, "1e-5"),
            (2f64.powi(-14), "6.104e-5"),
            (0.1 + 0.2, "0.3"),
            (0.5 / 2000.0 + 0.0001, "0.00035"),
        ] {
            assert_eq!(short(value), text, "{value:?}");
        }
        assert_eq!(short(f64::NAN), "NaN");
        assert_eq!(short(f64::INFINITY), "inf");
        assert_eq!(short(f64::NEG_INFINITY), "-inf");
    }

    #[test]
    fn the_percentage_is_rounded_down_and_kept_within_0_to_100() {
        // Values that floating point holds exactly, so that the floor is unambiguous.
        assert_eq!(percent(0.0, 1.0), 0);
        assert_eq!(percent(0.25, 1.0), 25);
        assert_eq!(percent(3.0, 8.0), 37);
        assert_eq!(percent(0.996_093_75, 1.0), 99);
        assert_eq!(percent(1.0, 1.0), 100);
        assert_eq!(percent(1e-9, 1.0), 0);
        assert_eq!(percent(1.25, 1.0), 100);
        assert_eq!(percent(-0.25, 1.0), 0);
        assert_eq!(percent(f64::NAN, 1.0), 0);
    }

    #[test]
    fn a_progress_line_gives_the_time_the_end_time_and_the_percentage() {
        assert_eq!(progress_line(0.375, 1.0), "t = 0.375 s of 1.0 s (37 %)");
        assert_eq!(progress_line(0.0, 0.011), "t = 0.0 s of 0.011 s (0 %)");
        assert_eq!(
            progress_line(2f64.powi(-14), 2f64.powi(-10)),
            "t = 6.104e-5 s of 0.0009766 s (6 %)"
        );
    }

    #[test]
    fn progress_becomes_a_line_at_the_first_report_and_at_each_new_percentage() {
        let mut lines = ProgressLines::default();
        let shown: Vec<Option<String>> = [0.0, 0.5, 1.0, 1.5, 2.0, 2.0, 50.0, 99.5, 100.0, 100.0]
            .into_iter()
            .map(|time| lines.line(time, 100.0))
            .collect();
        let line = |time: f64| Some(progress_line(time, 100.0));
        assert_eq!(
            shown,
            [
                line(0.0),
                None,
                line(1.0),
                None,
                line(2.0),
                None,
                line(50.0),
                line(99.5),
                line(100.0),
                None,
            ]
        );
        // The first report is a line whatever its percentage; a lower one later is not.
        let mut lines = ProgressLines::default();
        assert_eq!(lines.line(40.0, 100.0), line(40.0));
        assert_eq!(lines.line(30.0, 100.0), None);
        assert_eq!(lines.line(40.5, 100.0), None);
        assert_eq!(lines.line(41.0, 100.0), line(41.0));
    }

    #[test]
    fn a_message_shows_its_severity_and_id_and_then_its_file_line_and_column() {
        let message = "the cause. Fix: the fix";
        let mut location = Location::default();
        assert_eq!(
            lines(Severity::Error, "api.stl.not_found", message, &location),
            ["error [api.stl.not_found]: the cause. Fix: the fix"]
        );
        let file = PathBuf::from("projects")
            .join("dome")
            .join("formsim-project.json");
        let at = |rest: &str| format!("  in {}{rest}", file.display());
        location.file = Some(file.clone());
        assert_eq!(
            lines(
                Severity::Warning,
                "api.run.beyond_table",
                message,
                &location
            ),
            [
                "warning [api.run.beyond_table]: the cause. Fix: the fix".to_owned(),
                at("")
            ]
        );
        location.line = Some(3);
        assert_eq!(
            lines(Severity::Error, "api.stl.parse", message, &location)[1],
            at(", line 3")
        );
        location.column = Some(7);
        assert_eq!(
            lines(Severity::Error, "api.read.syntax", message, &location)[1],
            at(", line 3, column 7")
        );
        // The rest of the location is not shown; a column without a line names the file only.
        location.line = None;
        location.field = Some("/tools/1/motion/stroke".to_owned());
        location.tool = Some(1);
        location.step = Some(12);
        location.time = Some(0.5);
        location.element = Some(4);
        location.node = Some(5);
        assert_eq!(
            lines(
                Severity::Error,
                "api.element.invalid_corner",
                message,
                &location
            ),
            [
                "error [api.element.invalid_corner]: the cause. Fix: the fix".to_owned(),
                at("")
            ]
        );
        // Without a file, one line, whatever else the location has.
        location.file = None;
        location.line = Some(3);
        assert_eq!(
            lines(Severity::Error, "api.read.syntax", message, &location).len(),
            1
        );
    }

    #[test]
    fn both_lines_of_a_message_have_their_control_characters_escaped() {
        let mut location = Location::default();
        location.file = Some(PathBuf::from("tools").join("die\u{1b}[2J.stl"));
        location.line = Some(2);
        let shown = lines(
            Severity::Error,
            "api.problem.duplicate_tool_name",
            "the tool's name \"Punch\u{1b}[31m\nX\" is taken. Fix: rename it",
            &location,
        );
        let file = PathBuf::from("tools").join("die\\u{1b}[2J.stl");
        assert_eq!(
            shown,
            [
                "error [api.problem.duplicate_tool_name]: the tool's name \
                 \"Punch\\u{1b}[31m\\nX\" is taken. Fix: rename it"
                    .to_owned(),
                format!("  in {}, line 2", file.display()),
            ]
        );
    }

    #[test]
    fn a_diagnostic_shows_its_display_and_where_it_is() {
        let folder = std::env::temp_dir()
            .join("formsim-cli-unit")
            .join(format!("diagnostic-lines-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).expect("the test folder can be made");

        let missing = folder.join("missing");
        let diagnostic = Project::open(&missing).expect_err("there is no project");
        assert_eq!(
            diagnostic_lines(&diagnostic),
            [
                format!("error [api.project.not_found]: {diagnostic}"),
                format!("  in {}", missing.display()),
            ]
        );

        let file = folder.join("formsim-project.json");
        fs::write(
            &file,
            "{\n  \"format\": \"formsim-project\",\n  version: 0\n}\n",
        )
        .expect("the project file is written");
        let diagnostic = Project::open(&file).expect_err("the project file is not JSON");
        assert_eq!(diagnostic.id, "api.read.syntax");
        let (line, column) = (diagnostic.location.line, diagnostic.location.column);
        let (Some(line), Some(column)) = (line, column) else {
            panic!("a syntax error has a line and a column: {diagnostic:?}");
        };
        assert_eq!(
            diagnostic_lines(&diagnostic),
            [
                format!("error [api.read.syntax]: {diagnostic}"),
                format!("  in {}, line {line}, column {column}", file.display()),
            ]
        );
        fs::remove_dir_all(&folder).expect("the test folder is removed");
    }

    #[test]
    fn an_error_of_the_command_line_has_its_cause_fix_and_file() {
        let file = PathBuf::from("runs")
            .join("20261225T101530Z")
            .join("log.txt");
        let args: &[Arg<'_>] = &[("file", &file.display()), ("error", &"access denied")];
        assert_eq!(
            error_lines(cli::LOG_CREATE, args, Some(&file)),
            [
                format!(
                    "error [cli.log.create]: cannot create the log file {}: access denied. \
                     Fix: check that FormSim may write to the run folder and that the disk is \
                     not full",
                    file.display()
                ),
                format!("  in {}", file.display()),
            ]
        );
        assert_eq!(error_lines(cli::LOG_CREATE, args, None).len(), 1);
    }

    #[test]
    #[ignore = "FS-280"]
    fn the_message_of_an_error_is_its_cause_and_fix_without_the_id() {
        let folder = PathBuf::from("runs").join("20261225T101530Z");
        let args: &[Arg<'_>] = &[
            ("folder", &folder.display()),
            ("error", &"the pipe is being closed"),
        ];
        assert_eq!(
            message(cli::FOLDER_WRITE, args),
            format!(
                "cannot write the run folder's path {} to stdout: the pipe is being closed. Fix: \
                 let stdout go to a terminal, to a file that can be written or to a program \
                 that reads it, and run the project again",
                folder.display()
            )
        );
        // The first line of error_lines without "error [<id>]: ", when nothing needs escaping.
        assert_eq!(
            error_lines(cli::FOLDER_WRITE, args, Some(&folder))[0],
            format!(
                "error [cli.folder.write]: {}",
                message(cli::FOLDER_WRITE, args)
            )
        );
        // Not escaped: in log.txt, the log's writer keeps each event on one line (FS-287).
        let args: &[Arg<'_>] = &[("message", &"left\nright"), ("file", &"log.txt")];
        assert!(
            message(cli::RUN_PANIC, args).starts_with(
                "the run stopped at an internal error in FormSim: left\nright. Fix: report it"
            ),
            "{}",
            message(cli::RUN_PANIC, args)
        );
    }

    #[test]
    #[ignore = "FS-287"]
    fn a_warning_of_the_command_line_has_its_cause_fix_and_file() {
        let file = PathBuf::from("runs")
            .join("20261225T101530Z")
            .join("log.txt");
        let args: &[Arg<'_>] = &[("file", &file.display()), ("error", &"the disk is full")];
        assert_eq!(
            warning_lines(cli::LOG_WRITE, args, Some(&file)),
            [
                format!(
                    "warning [cli.log.write]: the log file {} is incomplete: writing to it \
                     failed: the disk is full. Fix: check that the disk has free space and that \
                     FormSim may write to the run folder; the results and the exit status do \
                     not depend on the log",
                    file.display()
                ),
                format!("  in {}", file.display()),
            ]
        );
        assert_eq!(warning_lines(cli::LOG_WRITE, args, None).len(), 1);
        // Escaped, as every line that shows text from outside the command line.
        let args: &[Arg<'_>] = &[("file", &file.display()), ("error", &"bad\u{1b}[31m")];
        assert!(
            warning_lines(cli::LOG_WRITE, args, None)[0].contains("failed: bad\\u{1b}[31m. Fix"),
            "{:?}",
            warning_lines(cli::LOG_WRITE, args, None)
        );
    }

    #[test]
    fn the_line_after_a_run_gives_its_figures() {
        assert_eq!(
            completed_line(840, 0.5 / 2000.0 + 0.0001, 21, 2.85e-4),
            "completed: 840 steps to t = 0.00035 s, 21 states, largest energy balance error \
             0.0285 %"
        );
        assert_eq!(
            completed_line(23_256, 0.01, 101, 0.123_456_789),
            "completed: 23256 steps to t = 0.01 s, 101 states, largest energy balance error \
             12.35 %"
        );
        assert_eq!(
            cancelled_line(120, 0.001_234_567, 7),
            "cancelled after step 120 at t = 0.001235 s, 7 states"
        );
    }
}
