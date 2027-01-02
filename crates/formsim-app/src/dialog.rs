//! Dialogs: what the app tells the user, each with its message ID, its cause and its fix
//! (R-UX-01), from formsim-api's diagnostics and from the app's own errors.

use std::path::Path;
use std::{fmt, io};

use formsim_api::strings::{Arg, Entry, app};
use formsim_api::{Diagnostic, Severity};
use formsim_render::RenderError;

use crate::text::{fix, short, text};

/// A message for the user, shown in a dialog: its title ([`title`](Self::title)) says error
/// or warning, its text is the message, and a last line gives the message ID
/// ([`id_line`](Self::id_line)), so that a user can report it. Its buttons are Copy
/// ([`app::DIALOG_COPY`], FS-286), which puts [`copy_text`](Self::copy_text) on the clipboard
/// and leaves the dialog open, and OK ([`app::DIALOG_OK`]), which closes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dialog {
    /// The message ID: a diagnostic's, such as `api.results.not_formsim`, or the app's, such as
    /// `app.render.too_large`.
    pub id: &'static str,
    /// An error or a warning.
    pub severity: Severity,
    /// The cause and the fix: `{cause}. Fix: {fix}`.
    pub message: String,
}

impl Dialog {
    /// The dialog of one of formsim-api's diagnostics: its ID, its severity, and its display as
    /// the message, which formsim-api renders from the API section (`{cause}. Fix: {fix}`, with
    /// the field first if the diagnostic has one). The results file's diagnostics name the file
    /// in their cause.
    pub fn from_diagnostic(diagnostic: &Diagnostic) -> Dialog {
        Dialog {
            id: diagnostic.id,
            severity: diagnostic.severity,
            message: diagnostic.to_string(),
        }
    }

    /// The dialog of an error of the renderer: an error whose ID and message come from the
    /// app entry of its variant, through one match over [`RenderError`] that names every
    /// variant and has no wildcard arm (ARCHITECTURE.md, "Error handling"), with the variant's
    /// values filled in:
    ///
    /// - `NoAdapter`: [`app::RENDER_NO_ADAPTER`];
    /// - `NoDevice { reason }`: [`app::RENDER_NO_DEVICE`] with `reason`;
    /// - `InvalidSize { width, height, limit }`: [`app::RENDER_INVALID_SIZE`] with the three;
    /// - `TooLarge { bytes, limit }`: [`app::RENDER_TOO_LARGE`] with the two;
    /// - `OutOfMemory`: [`app::RENDER_OUT_OF_MEMORY`];
    /// - `Readback { reason }`: [`app::RENDER_READBACK`] with `reason`.
    ///
    /// The numbers are written as Rust writes integers.
    pub fn from_render_error(error: &RenderError) -> Dialog {
        match error {
            RenderError::NoAdapter => own_error(app::RENDER_NO_ADAPTER, &[]),
            RenderError::NoDevice { reason } => {
                own_error(app::RENDER_NO_DEVICE, &[("reason", reason)])
            }
            RenderError::InvalidSize {
                width,
                height,
                limit,
            } => own_error(
                app::RENDER_INVALID_SIZE,
                &[("width", width), ("height", height), ("limit", limit)],
            ),
            RenderError::TooLarge { bytes, limit } => {
                own_error(app::RENDER_TOO_LARGE, &[("bytes", bytes), ("limit", limit)])
            }
            RenderError::OutOfMemory => own_error(app::RENDER_OUT_OF_MEMORY, &[]),
            RenderError::Readback { reason } => {
                own_error(app::RENDER_READBACK, &[("reason", reason)])
            }
        }
    }

    /// The graphics device was lost: an error, [`app::RENDER_DEVICE_LOST`] with wgpu's message
    /// as `reason`. egui cannot draw on a lost device, so the app shows this dialog in the
    /// system's message box and then closes (the owner's decision of 2026-12-25).
    pub fn device_lost(reason: &str) -> Dialog {
        own_error(app::RENDER_DEVICE_LOST, &[("reason", &reason)])
    }

    /// eframe could not open the window: an error, [`app::START_FAILED`] with the error's
    /// display as `error`. The app shows it in the system's message box.
    pub fn start_failed(error: &dyn fmt::Display) -> Dialog {
        own_error(app::START_FAILED, &[("error", &error)])
    }

    /// A panic in the app (FS-284): an error, [`app::INTERNAL_PANIC`] with the panic's
    /// `message` and its `location` (`file:line:column`, as the panic hook of
    /// [`panics::install_hook`](crate::panics::install_hook) recorded it), or
    /// [`app::INTERNAL_PANIC_NO_LOCATION`] with the `message` when no location was recorded.
    /// The message keeps its line breaks, which the system's message box shows, but not its
    /// trailing whitespace (`str::trim_end`): wgpu's error texts end with a line break, which
    /// would put the location on a line of its own. The app shows the dialog in that box, after
    /// the window has gone.
    pub fn internal_error(message: &str, location: Option<&str>) -> Dialog {
        todo!("FS-284: the dialog of the panic {message:?} at {location:?}")
    }

    /// States that are not drawn because a position or a value in them is not finite
    /// (FS-113, criterion 7), `bad` such states of `count` (`bad` ≥ 1), the first of them at
    /// the index `first`: an error, with the first's number counted from 1 (`first + 1`) as
    /// `number`, `count`, and the first's time in s as [`short`] writes it as `time`;
    /// [`app::STATE_NOT_FINITE_ONE`] when `bad` is 1, and otherwise
    /// [`app::STATE_NOT_FINITE`], with `bad` too.
    pub fn not_finite(bad: usize, count: usize, first: usize, time: f64) -> Dialog {
        let number = first + 1;
        let time = short(time);
        if bad == 1 {
            own_error(
                app::STATE_NOT_FINITE_ONE,
                &[("number", &number), ("count", &count), ("time", &time)],
            )
        } else {
            own_error(
                app::STATE_NOT_FINITE,
                &[
                    ("bad", &bad),
                    ("count", &count),
                    ("number", &number),
                    ("time", &time),
                ],
            )
        }
    }

    /// A results file that holds no states: an error, [`app::LOAD_NO_STATES`] with the file's
    /// path as `Path::display` writes it.
    pub fn no_states(file: &Path) -> Dialog {
        own_error(app::LOAD_NO_STATES, &[("file", &file.display())])
    }

    /// A results file whose blank has no nodes in a state, which the solver never writes but
    /// the reader accepts: an error, [`app::LOAD_NO_NODES`] with the file's path as
    /// `Path::display` writes it.
    pub fn no_nodes(file: &Path) -> Dialog {
        own_error(app::LOAD_NO_NODES, &[("file", &file.display())])
    }

    /// The thread that opens a file could not start: an error, [`app::LOAD_THREAD`] with the
    /// file's path as `Path::display` writes it and the I/O error.
    pub fn thread_failed(file: &Path, error: &io::Error) -> Dialog {
        own_error(
            app::LOAD_THREAD,
            &[("file", &file.display()), ("error", &error)],
        )
    }

    /// The dialog's title: [`app::DIALOG_ERROR`] for an error, [`app::DIALOG_WARNING`] for a
    /// warning.
    pub fn title(&self) -> String {
        let entry = match self.severity {
            Severity::Error => app::DIALOG_ERROR,
            Severity::Warning => app::DIALOG_WARNING,
        };
        text(entry, &[])
    }

    /// The line with the message ID: [`app::DIALOG_ID`] with the ID, `Message ID: api.results.cut`.
    pub fn id_line(&self) -> String {
        text(app::DIALOG_ID, &[("id", &self.id)])
    }

    /// The text that the dialog's Copy button puts on the clipboard (FS-286), for a user to
    /// paste into a report: [`app::DIALOG_COPY_TEXT`] with the dialog's [`title`](Self::title)
    /// as `title`, its message as `message` and its [`id_line`](Self::id_line) as `id_line`,
    /// one per line, such as `Error`, `{cause}. Fix: {fix}` and `Message ID: app.load.no_states`:
    /// the title on the first line and the ID line on the last, since a message can hold line
    /// breaks of its own (an I/O error's text, a graphics driver's reason).
    pub fn copy_text(&self) -> String {
        todo!(
            "FS-286: the text that Copy puts on the clipboard for {}",
            self.id
        )
    }
}

/// The dialog of an error of the app's own, from `entry`, which has a fix: an error with the
/// entry's ID and the message [`app::MESSAGE`] with the entry's text ([`text`]) and fix
/// ([`fix`]), both filled in from `args`.
fn own_error(entry: &'static Entry, args: &[Arg<'_>]) -> Dialog {
    let cause = text(entry, args);
    let fix = fix(entry, args);
    Dialog {
        id: entry.id,
        severity: Severity::Error,
        message: text(app::MESSAGE, &[("cause", &cause), ("fix", &fix)]),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use formsim_api::Results;

    use super::*;

    #[test]
    fn a_diagnostic_keeps_its_id_severity_and_display() {
        let missing = std::env::temp_dir()
            .join("formsim-app-unit")
            .join(format!("no-such-results-{}.fsres", std::process::id()));
        let diagnostic = Results::open(&missing).expect_err("there is no such file");
        let dialog = Dialog::from_diagnostic(&diagnostic);
        assert_eq!(dialog.id, "api.results.open_not_found");
        assert_eq!(dialog.severity, Severity::Error);
        assert_eq!(dialog.message, diagnostic.to_string());
        assert!(dialog.message.contains(&missing.display().to_string()));
        assert_eq!(dialog.title(), "Error");
        assert_eq!(dialog.id_line(), "Message ID: api.results.open_not_found");
    }

    #[test]
    fn each_render_error_has_its_own_entry_with_its_values() {
        let expected = |entry: &'static Entry, args: &[Arg<'_>]| Dialog {
            id: entry.id,
            severity: Severity::Error,
            message: format!(
                "{}. Fix: {}",
                entry.render(args),
                entry.render_fix(args).unwrap_or_default()
            ),
        };
        assert_eq!(
            Dialog::from_render_error(&RenderError::NoAdapter),
            expected(app::RENDER_NO_ADAPTER, &[])
        );
        assert_eq!(
            Dialog::from_render_error(&RenderError::NoDevice {
                reason: "no Vulkan".to_owned()
            }),
            expected(app::RENDER_NO_DEVICE, &[("reason", &"no Vulkan")])
        );
        let size = Dialog::from_render_error(&RenderError::InvalidSize {
            width: 9000,
            height: 600,
            limit: 8192,
        });
        assert_eq!(
            size,
            expected(
                app::RENDER_INVALID_SIZE,
                &[("width", &9000), ("height", &600), ("limit", &8192)]
            )
        );
        // The width and the height in their order.
        assert!(size.message.contains("9000 × 600 pixels"), "{size:?}");
        let large = Dialog::from_render_error(&RenderError::TooLarge {
            bytes: 300_000_000,
            limit: 268_435_456,
        });
        assert_eq!(
            large,
            expected(
                app::RENDER_TOO_LARGE,
                &[("bytes", &300_000_000_u64), ("limit", &268_435_456_u64)]
            )
        );
        assert!(
            large.message.contains("300000000 bytes") && large.message.contains("268435456 bytes"),
            "{large:?}"
        );
        assert_eq!(
            Dialog::from_render_error(&RenderError::OutOfMemory),
            expected(app::RENDER_OUT_OF_MEMORY, &[])
        );
        assert_eq!(
            Dialog::from_render_error(&RenderError::Readback {
                reason: "timeout".to_owned()
            }),
            expected(app::RENDER_READBACK, &[("reason", &"timeout")])
        );
    }

    #[test]
    #[ignore = "FS-284"]
    fn a_panic_gives_its_message_location_and_fix() {
        let located = Dialog::internal_error(
            "index out of bounds: the len is 3 but the index is 5",
            Some("crates\\formsim-app\\src\\viewer.rs:123:9"),
        );
        assert_eq!(located.id, "app.internal.panic");
        assert_eq!(located.severity, Severity::Error);
        assert_eq!(
            located.message,
            "FormSim stopped at an internal error: index out of bounds: the len is 3 but the \
             index is 5 (crates\\formsim-app\\src\\viewer.rs:123:9). Fix: report it as a bug \
             in FormSim, with this message"
        );
        assert_eq!(located.title(), "Error");
        assert_eq!(located.id_line(), "Message ID: app.internal.panic");

        let unlocated = Dialog::internal_error("a panic without a message", None);
        assert_eq!(unlocated.id, "app.internal.panic.no_location");
        assert_eq!(unlocated.severity, Severity::Error);
        assert_eq!(
            unlocated.message,
            "FormSim stopped at an internal error: a panic without a message. Fix: report it as \
             a bug in FormSim, with this message"
        );

        // The message's line breaks stay: the system's message box shows them.
        let lines = Dialog::internal_error("first\nsecond", Some("src\\app.rs:1:1"));
        assert!(
            lines
                .message
                .contains("error: first\nsecond (src\\app.rs:1:1)."),
            "{lines:?}"
        );

        // Its trailing whitespace goes: a wgpu error's text ends with a line break.
        let wgpu = "wgpu error: In a set_pipeline command\n  Buffer with '' label is invalid\n";
        assert_eq!(
            Dialog::internal_error(wgpu, Some("src\\app.rs:1:1")).message,
            "FormSim stopped at an internal error: wgpu error: In a set_pipeline command\n  \
             Buffer with '' label is invalid (src\\app.rs:1:1). Fix: report it as a bug in \
             FormSim, with this message"
        );
        assert_eq!(
            Dialog::internal_error(wgpu, None).message,
            "FormSim stopped at an internal error: wgpu error: In a set_pipeline command\n  \
             Buffer with '' label is invalid. Fix: report it as a bug in FormSim, with this \
             message"
        );
    }

    #[test]
    fn the_apps_own_errors_give_their_values() {
        let lost = Dialog::device_lost("the driver was reset");
        assert_eq!(lost.id, "app.render.device_lost");
        assert_eq!(lost.severity, Severity::Error);
        assert_eq!(
            lost.message,
            "the graphics device stopped working: the driver was reset. Fix: start FormSim \
             again; if it happens again, update the graphics driver"
        );

        let start = Dialog::start_failed(&"no adapter");
        assert_eq!(start.id, "app.start.failed");
        assert!(
            start
                .message
                .starts_with("FormSim could not open its window: no adapter. Fix: "),
            "{start:?}"
        );

        // The first state that is not drawn is the third (index 2), at a time with more than 4
        // significant digits.
        let bad = Dialog::not_finite(4, 6, 2, 0.002123456);
        assert_eq!(bad.id, "app.state.not_finite");
        assert_eq!(bad.severity, Severity::Error);
        assert_eq!(
            bad.message,
            "a position or a value is not finite in 4 of the 6 states, first in state 3 at \
             t = 0.002123 s, so those states are not drawn: the run diverged, or the results file \
             is damaged. Fix: run the simulation again, and report it as a bug in FormSim if it \
             happens again"
        );
        // One state of 6 takes the entry of one state: here a state that is not the last, so
        // that its number is not the count, at a time with more than 4 significant digits.
        let one = Dialog::not_finite(1, 6, 2, 0.005512345);
        assert_eq!(one.id, "app.state.not_finite_one");
        assert_eq!(one.severity, Severity::Error);
        assert_eq!(
            one.message,
            "a position or a value is not finite in state 3 of 6, at t = 0.005512 s, so that \
             state is not drawn: the run diverged, or the results file is damaged. Fix: run the \
             simulation again, and report it as a bug in FormSim if it happens again"
        );
        // Two states take the entry of several.
        assert_eq!(Dialog::not_finite(2, 6, 0, 0.0).id, "app.state.not_finite");

        let file = PathBuf::from("runs").join("forming.fsres");
        let empty = Dialog::no_states(&file);
        assert_eq!(empty.id, "app.load.no_states");
        assert!(
            empty
                .message
                .starts_with(&format!("{} holds no states", file.display())),
            "{empty:?}"
        );
        assert!(empty.message.ends_with(". Fix: run the project again"));

        let no_nodes = Dialog::no_nodes(&file);
        assert_eq!(no_nodes.id, "app.load.no_nodes");
        assert_eq!(no_nodes.severity, Severity::Error);
        assert_eq!(
            no_nodes.message,
            format!(
                "{} holds a blank without nodes, so there is nothing to show: the results file \
                 is damaged. Fix: run the simulation again, and report it as a bug in FormSim if \
                 it happens again",
                file.display()
            )
        );

        let error = io::Error::other("out of threads");
        let thread = Dialog::thread_failed(&file, &error);
        assert_eq!(thread.id, "app.load.thread");
        assert_eq!(thread.severity, Severity::Error);
        assert_eq!(
            thread.message,
            format!(
                "cannot start the thread that opens {}: out of threads. Fix: close other \
                 programs, then open the file again",
                file.display()
            )
        );
    }

    #[test]
    #[ignore = "FS-286"]
    fn copy_gives_the_title_the_message_and_the_id_line_one_per_line() {
        let file = PathBuf::from("runs").join("forming.fsres");
        let error = Dialog::no_states(&file);
        assert_eq!(
            error.copy_text(),
            format!("Error\n{}\nMessage ID: app.load.no_states", error.message)
        );
        let warning = Dialog {
            id: "api.results.cut",
            severity: Severity::Warning,
            message: "the cause. Fix: the fix".to_owned(),
        };
        assert_eq!(
            warning.copy_text(),
            "Warning\nthe cause. Fix: the fix\nMessage ID: api.results.cut"
        );
        // A diagnostic's message, from formsim-api, as the dialog shows it.
        let missing = std::env::temp_dir()
            .join("formsim-app-unit")
            .join(format!("no-such-copy-{}.fsres", std::process::id()));
        let diagnostic = Results::open(&missing).expect_err("there is no such file");
        let dialog = Dialog::from_diagnostic(&diagnostic);
        assert_eq!(
            dialog.copy_text(),
            format!(
                "Error\n{}\nMessage ID: api.results.open_not_found",
                diagnostic
            )
        );
    }

    #[test]
    fn a_warning_has_its_own_title() {
        let dialog = Dialog {
            id: "api.results.cut",
            severity: Severity::Warning,
            message: "the cause. Fix: the fix".to_owned(),
        };
        assert_eq!(dialog.title(), "Warning");
        assert_eq!(dialog.id_line(), "Message ID: api.results.cut");
    }
}
