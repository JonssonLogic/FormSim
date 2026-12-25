//! Diagnostics: what the facade tells a user, each with a message ID, the cause, the fix and
//! where it applies (R-UX-01, ADR-0011).

use std::fmt;
use std::path::{Path, PathBuf};

use crate::strings::{Arg, Entry, api};

/// A message for the user: an error that stops what was asked, or a warning that does not.
///
/// The cause and the fix are English, from the [string table](crate::strings) entry whose ID
/// is `id`, with the values filled in. Displayed, a diagnostic reads
/// `{field}: {cause}. Fix: {fix}`, or `{cause}. Fix: {fix}` without a field.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Diagnostic {
    /// The message ID: the ID of the string-table entry that gave the cause and the fix,
    /// such as `api.stl.not_found`.
    pub id: &'static str,
    /// An error or a warning.
    pub severity: Severity,
    /// What is wrong, with the values involved.
    pub cause: String,
    /// What the user can do about it.
    pub fix: String,
    /// Where it applies; boxed, so that a `Result` with a diagnostic stays small.
    pub location: Box<Location>,
}

/// Whether a diagnostic stops what was asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Severity {
    /// It stops what was asked: opening, meshing or running.
    Error,
    /// It does not stop anything, but the user should know.
    Warning,
}

/// Where a diagnostic applies: each part that it has, the others `None`.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct Location {
    /// The file: the project file, an STL file or a results file.
    pub file: Option<PathBuf>,
    /// The line in the file, counted from 1.
    pub line: Option<usize>,
    /// The column in the line, counted from 1.
    pub column: Option<usize>,
    /// The project field, as a JSON pointer (RFC 6901) such as `/tools/1/motion/stroke`; the
    /// empty pointer is the whole project file.
    pub field: Option<String>,
    /// The tool, by its index in the project's tools, counted from 0.
    pub tool: Option<usize>,
    /// The step of the run, counted from 1; 0 for the start.
    pub step: Option<u64>,
    /// The time of the run, in s.
    pub time: Option<f64>,
    /// The element of the blank's mesh, counted from 0.
    pub element: Option<u32>,
    /// The node of the blank's mesh, counted from 0.
    pub node: Option<u32>,
}

impl Diagnostic {
    /// An error from `entry`, which must have a fix, with `args` filled in.
    pub(crate) fn error(entry: &'static Entry, args: &[Arg<'_>]) -> Self {
        Self::new(Severity::Error, entry, args)
    }

    /// A warning from `entry`, which must have a fix, with `args` filled in.
    pub(crate) fn warning(entry: &'static Entry, args: &[Arg<'_>]) -> Self {
        Self::new(Severity::Warning, entry, args)
    }

    fn new(severity: Severity, entry: &'static Entry, args: &[Arg<'_>]) -> Self {
        debug_assert!(entry.fix.is_some(), "{} has no fix", entry.id);
        Self {
            id: entry.id,
            severity,
            cause: entry.render(args),
            fix: entry.render_fix(args).unwrap_or_default(),
            location: Box::default(),
        }
    }

    /// Whether it is an error.
    pub fn is_error(&self) -> bool {
        self.severity == Severity::Error
    }

    /// The diagnostic at the project field `pointer`.
    pub(crate) fn at_field(mut self, pointer: impl Into<String>) -> Self {
        self.location.field = Some(pointer.into());
        self
    }

    /// The diagnostic in `file`.
    pub(crate) fn in_file(mut self, file: &Path) -> Self {
        self.location.file = Some(file.to_path_buf());
        self
    }

    /// The diagnostic at a line of its file, and at a column of the line if it is known.
    pub(crate) fn at_line(mut self, line: usize, column: Option<usize>) -> Self {
        self.location.line = Some(line);
        self.location.column = column;
        self
    }

    /// The diagnostic of the tool with the index `tool`.
    pub(crate) fn of_tool(mut self, tool: usize) -> Self {
        self.location.tool = Some(tool);
        self
    }

    /// The diagnostic at an element.
    pub(crate) fn at_element(mut self, element: u32) -> Self {
        self.location.element = Some(element);
        self
    }

    /// The diagnostic at a node.
    pub(crate) fn at_node(mut self, node: u32) -> Self {
        self.location.node = Some(node);
        self
    }

    /// The diagnostic in a step of the run, with the step and its time put before the cause.
    pub(crate) fn in_step(mut self, step: u64, time: f64) -> Self {
        self.cause = api::RUN_IN_STEP.render(&[
            ("step", &step),
            ("time", &crate::strings::Num(time)),
            ("cause", &self.cause),
        ]);
        self.location.step = Some(step);
        self.location.time = Some(time);
        self
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (cause, fix) = (&self.cause, &self.fix);
        let text = match self
            .location
            .field
            .as_deref()
            .filter(|field| !field.is_empty())
        {
            Some(field) => api::DIAGNOSTIC_AT_FIELD.render(&[
                ("field", &field),
                ("cause", cause),
                ("fix", fix),
            ]),
            None => api::DIAGNOSTIC.render(&[("cause", cause), ("fix", fix)]),
        };
        f.write_str(&text)
    }
}

impl std::error::Error for Diagnostic {}
