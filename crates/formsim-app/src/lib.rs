//! The FormSim desktop app, version 0 (FS-113): a results viewer. It opens a results file
//! through formsim-api and shows the formed blank, with its thinning in % as a fringe, and the
//! tools through formsim-render, with a colour bar, the state's number and time, and an
//! animation over the states. Every problem is a dialog with its message ID, its cause and its
//! fix (R-UX-01). The setup UI comes in M5.
//!
//! The library holds everything but `main`, so that the tests drive the view model without a
//! window:
//!
//! - [`text`]: every label and message, from the string table (R-UX-04);
//! - [`dialog`]: the dialogs, from formsim-api's diagnostics and from the app's own errors;
//! - [`scene`]: a results state as the renderer's meshes, and what the viewer needs to know
//!   of it;
//! - [`viewer`]: the view model: the states, the animation, the fringe's range, the colour bar
//!   and the camera;
//! - [`loader`]: opens a results file on a worker thread, so that the UI thread never waits
//!   (ARCHITECTURE.md, "Threads and determinism");
//! - [`panics`]: where a panic happened and what it says, for the message box that shows it;
//! - [`app`]: the eframe app around them: the window, its menu, the controls and the 3-D view.
//!
//! The app depends on formsim-api and formsim-render only (ARCHITECTURE.md, "Components"),
//! and reads results only through formsim-api (R-API-01).

// Every match on an enum names its variants, so that a new RenderError variant stops the
// dialogs' match from compiling until it has its message ID (ARCHITECTURE.md, "Error handling").
#![warn(
    clippy::wildcard_enum_match_arm,
    clippy::match_wildcard_for_single_variants
)]

pub mod app;
pub mod dialog;
pub mod loader;
pub mod panics;
pub mod scene;
pub mod text;
pub mod viewer;

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::Path;

    use formsim_api::strings::app;
    use formsim_render::RenderError;

    use crate::dialog::Dialog;
    use crate::text::{Labels, take_used};
    use crate::viewer::{ColourBar, percent_label};

    #[test]
    fn every_entry_of_the_app_section_is_used() {
        // Everything the app renders without a results file: the labels, every dialog of its
        // own, the window's titles, and the colour bar's values. What a results file gives (the
        // state's label and time, the loader's note) is rendered by the same functions on
        // their values: the tests of the viewer and the loader call them. The recording is
        // shared by the whole test process, so a test that runs at the same time only adds IDs.
        let _ = Labels::default();
        for error in [
            RenderError::NoAdapter,
            RenderError::NoDevice {
                reason: "no device".to_owned(),
            },
            RenderError::InvalidSize {
                width: 9000,
                height: 600,
                limit: 8192,
            },
            RenderError::TooLarge {
                bytes: 300_000_000,
                limit: 268_435_456,
            },
            RenderError::OutOfMemory,
            RenderError::Readback {
                reason: "lost".to_owned(),
            },
        ] {
            let dialog = Dialog::from_render_error(&error);
            let _ = (dialog.title(), dialog.id_line());
        }
        let file = Path::new("dome").join("runs").join("forming.fsres");
        for dialog in [
            Dialog::device_lost("the driver was reset"),
            Dialog::start_failed(&"no window"),
            Dialog::not_finite(2, 6, 3, 0.002),
            Dialog::not_finite(1, 6, 3, 0.002),
            Dialog::no_states(&file),
            Dialog::no_nodes(&file),
            Dialog::thread_failed(&file, &std::io::Error::other("out of threads")),
        ] {
            let _ = (dialog.title(), dialog.id_line());
        }
        let warning = Dialog {
            id: "api.results.cut",
            severity: formsim_api::Severity::Warning,
            message: "a cause. Fix: a fix".to_owned(),
        };
        let _ = warning.title();
        // The scaffold for FS-286 renders the copy text's layout here, as each dialog's
        // `copy_text` will; FS-286 replaces this with `copy_text` in the two loops above.
        let _ = crate::text::text(
            app::DIALOG_COPY_TEXT,
            &[
                ("title", &"scaffold for FS-286"),
                ("message", &""),
                ("id_line", &""),
            ],
        );
        // The scaffold for FS-284 renders the entries of a panic's dialog here, as
        // `Dialog::internal_error` and `panics::message` will; FS-284 replaces this with the
        // dialog of a panic with a location and of one without, in the second loop above, and
        // `panics::message` of a payload that is not a text.
        for entry in [app::INTERNAL_PANIC, app::INTERNAL_PANIC_NO_LOCATION] {
            let _ = crate::text::text(
                entry,
                &[("message", &"scaffold for FS-284"), ("location", &"")],
            );
        }
        let _ = crate::text::text(app::INTERNAL_PANIC_NO_MESSAGE, &[]);
        let _ = crate::text::window_title(None);
        let _ = crate::text::window_title(Some(&file));
        let _ = crate::text::opening(&file);
        let _ = crate::text::state_label(0, 21);
        let _ = crate::text::time_label(0.0035);
        let _ = percent_label(12.5);
        let _ = ColourBar::new((0.0, 37.5));

        let used = take_used();
        let section: BTreeSet<&str> = app::ENTRIES.iter().map(|entry| entry.id).collect();
        let unused: Vec<&str> = section.difference(&used).copied().collect();
        assert!(
            unused.is_empty(),
            "entries of the app section that formsim-app does not render: {unused:?}"
        );
        let foreign: Vec<&str> = used.difference(&section).copied().collect();
        assert!(
            foreign.is_empty(),
            "rendered entries that are not in the app section: {foreign:?}"
        );
    }
}
