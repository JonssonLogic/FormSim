//! The app's strings: every label and message comes from the string table (R-UX-04), the app
//! section ([`formsim_api::strings::app`]) for the app's own and the API section for the
//! diagnostics, which formsim-api renders. The app section's entries go through [`text`] and
//! [`fix`], which in unit tests record the IDs they render, for the test that every entry of
//! the app section is used (FS-113, criterion 5). The app's sources hold no user-facing string
//! literal.

use std::path::Path;

use formsim_api::strings::{Arg, Entry, app};

/// The text of `entry` with `args` filled in ([`Entry::render`]). Every text of the app section
/// that the app shows goes through this function or [`fix`].
pub fn text(entry: &'static Entry, args: &[Arg<'_>]) -> String {
    record(entry.id);
    entry.render(args)
}

/// The fix of `entry` with `args` filled in ([`Entry::render_fix`]); the empty string for an
/// entry without a fix, which the app's errors never are. Records the ID as [`text`] does.
pub fn fix(entry: &'static Entry, args: &[Arg<'_>]) -> String {
    record(entry.id);
    entry.render_fix(args).unwrap_or_default()
}

/// A number for a label: `value` rounded to 4 significant digits, then written as Rust's `{:?}`
/// writes an f64, the shortest form that reads back as the rounded value, as the command line
/// writes a run's figures. So 0.0035 gives `0.0035`, 0.005512345 gives `0.005512`, 20.0 gives
/// `20.0` and 0.0 gives `0.0`. One way: format with `{:.3e}`, parse that back into an f64, and
/// format the result with `{:?}`. NaN gives `NaN`, and the infinities `inf` and `-inf`.
pub fn short(value: f64) -> String {
    let rounded: f64 = format!("{value:.3e}")
        .parse()
        .expect("Rust reads back what it writes in scientific notation");
    format!("{rounded:?}")
}

/// The window's title: [`app::WINDOW_TITLE`] without a file, and [`app::WINDOW_TITLE_FILE`]
/// with the file's name (`Path::file_name`, written with `to_string_lossy`), not its whole
/// path: `forming.fsres – FormSim`. A path without a file name gives its whole path, as
/// `Path::display` writes it.
pub fn window_title(file: Option<&Path>) -> String {
    match file {
        None => text(app::WINDOW_TITLE, &[]),
        Some(file) => {
            let name = file.file_name().map_or_else(
                || file.display().to_string(),
                |name| name.to_string_lossy().into_owned(),
            );
            text(app::WINDOW_TITLE_FILE, &[("file", &name)])
        }
    }
}

/// The note while a file opens: [`app::LOAD_OPENING`] with the file's whole path, as
/// `Path::display` writes it.
pub fn opening(file: &Path) -> String {
    text(app::LOAD_OPENING, &[("file", &file.display())])
}

/// The current state's label: [`app::STATE_LABEL`] with the state's number, counted from 1
/// (`index + 1`), and the number of states: `State 1 of 21` for the state at index 0.
pub fn state_label(index: usize, count: usize) -> String {
    text(
        app::STATE_LABEL,
        &[("number", &(index + 1)), ("count", &count)],
    )
}

/// The current state's time: [`app::STATE_TIME`] with the time in s as [`short`] writes it:
/// `t = 0.0035 s`.
pub fn time_label(time: f64) -> String {
    text(app::STATE_TIME, &[("time", &short(time))])
}

/// The texts of the window's menu and controls that hold no values, rendered once from the
/// app section through [`text`]. [`Default`] renders them; each field names its entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Labels {
    /// [`app::MENU_FILE`].
    pub menu_file: String,
    /// [`app::MENU_OPEN`].
    pub menu_open: String,
    /// [`app::FILE_DIALOG_RESULTS`]: the name of the file dialog's filter for `.fsres` files.
    pub file_dialog_results: String,
    /// [`app::VIEW_EMPTY`]: the 3-D view before a file is open.
    pub view_empty: String,
    /// [`app::VIEW_NOT_DRAWN`]: the 3-D view at a state that is not drawn.
    pub view_not_drawn: String,
    /// [`app::VIEW_FIT`]: the button that fits the view again.
    pub view_fit: String,
    /// [`app::PLAY`].
    pub play: String,
    /// [`app::PAUSE`].
    pub pause: String,
    /// [`app::PREVIOUS`].
    pub previous: String,
    /// [`app::NEXT`].
    pub next: String,
    /// [`app::WRAP`]: the check box for an animation that starts again at the end.
    pub wrap: String,
    /// [`app::RANGE_LABEL`].
    pub range: String,
    /// [`app::RANGE_PER_STATE`].
    pub range_per_state: String,
    /// [`app::RANGE_GLOBAL`].
    pub range_global: String,
    /// [`app::DIALOG_OK`]: the button that closes a dialog.
    pub dialog_ok: String,
    /// [`app::DIALOG_COPY`]: the button that copies a dialog's whole message to the clipboard,
    /// [`Dialog::copy_text`](crate::dialog::Dialog::copy_text) (FS-286).
    pub dialog_copy: String,
}

impl Default for Labels {
    fn default() -> Labels {
        Labels {
            menu_file: text(app::MENU_FILE, &[]),
            menu_open: text(app::MENU_OPEN, &[]),
            file_dialog_results: text(app::FILE_DIALOG_RESULTS, &[]),
            view_empty: text(app::VIEW_EMPTY, &[]),
            view_not_drawn: text(app::VIEW_NOT_DRAWN, &[]),
            view_fit: text(app::VIEW_FIT, &[]),
            play: text(app::PLAY, &[]),
            pause: text(app::PAUSE, &[]),
            previous: text(app::PREVIOUS, &[]),
            next: text(app::NEXT, &[]),
            wrap: text(app::WRAP, &[]),
            range: text(app::RANGE_LABEL, &[]),
            range_per_state: text(app::RANGE_PER_STATE, &[]),
            range_global: text(app::RANGE_GLOBAL, &[]),
            dialog_ok: text(app::DIALOG_OK, &[]),
            dialog_copy: text(app::DIALOG_COPY, &[]),
        }
    }
}

// The IDs rendered since the last `take_used`, for the test that every entry of the app section
// is used (FS-113, criterion 5). One set for the whole test process, not one per thread: the
// loader renders its dialogs on its worker thread.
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
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn numbers_have_4_significant_digits_in_their_shortest_form() {
        for (value, text) in [
            (0.0035, "0.0035"),
            (0.005_512_345, "0.005512"),
            (0.012_345_6, "0.01235"),
            (123_456.0, "123500.0"),
            (20.0, "20.0"),
            (0.0, "0.0"),
            (-0.5, "-0.5"),
            (1e-5, "1e-5"),
            (2f64.powi(-14), "6.104e-5"),
            (0.1 + 0.2, "0.3"),
        ] {
            assert_eq!(short(value), text, "{value:?}");
        }
        assert_eq!(short(f64::NAN), "NaN");
        assert_eq!(short(f64::INFINITY), "inf");
        assert_eq!(short(f64::NEG_INFINITY), "-inf");
    }

    #[test]
    fn the_window_title_names_the_file_without_its_folder() {
        assert_eq!(window_title(None), "FormSim");
        let file = PathBuf::from("projects")
            .join("dome")
            .join("runs")
            .join("forming.fsres");
        assert_eq!(window_title(Some(&file)), "forming.fsres – FormSim");
        assert_eq!(opening(&file), format!("Opening {}", file.display()));
    }

    #[test]
    fn the_state_is_counted_from_1_and_its_time_has_4_digits() {
        assert_eq!(state_label(0, 21), "State 1 of 21");
        assert_eq!(state_label(20, 21), "State 21 of 21");
        assert_eq!(time_label(0.000_350_21), "t = 0.0003502 s");
        assert_eq!(time_label(0.0), "t = 0.0 s");
    }

    #[test]
    fn the_labels_are_the_entries_of_the_app_section() {
        let labels = Labels::default();
        assert_eq!(labels.menu_file, app::MENU_FILE.text);
        assert_eq!(labels.menu_open, app::MENU_OPEN.text);
        assert_eq!(labels.file_dialog_results, app::FILE_DIALOG_RESULTS.text);
        assert_eq!(labels.view_empty, app::VIEW_EMPTY.text);
        assert_eq!(labels.view_not_drawn, app::VIEW_NOT_DRAWN.text);
        assert_eq!(labels.view_fit, app::VIEW_FIT.text);
        assert_eq!(labels.play, app::PLAY.text);
        assert_eq!(labels.pause, app::PAUSE.text);
        assert_eq!(labels.previous, app::PREVIOUS.text);
        assert_eq!(labels.next, app::NEXT.text);
        assert_eq!(labels.wrap, app::WRAP.text);
        assert_eq!(labels.range, app::RANGE_LABEL.text);
        assert_eq!(labels.range_per_state, app::RANGE_PER_STATE.text);
        assert_eq!(labels.range_global, app::RANGE_GLOBAL.text);
        assert_eq!(labels.dialog_ok, app::DIALOG_OK.text);
        assert_eq!(labels.dialog_copy, app::DIALOG_COPY.text);
    }

    #[test]
    fn a_path_without_a_file_name_gives_its_whole_path_in_the_title() {
        let path = Path::new("..");
        assert_eq!(path.file_name(), None);
        assert_eq!(window_title(Some(path)), ".. – FormSim");
    }
}
