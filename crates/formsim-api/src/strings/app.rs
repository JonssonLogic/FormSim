//! The app section: the strings of `formsim-app`, whose IDs start with `app.` (FS-113).
//!
//! `formsim-app` renders them with [`Entry::render`](super::Entry::render) and
//! [`Entry::render_fix`](super::Entry::render_fix); every label and message it shows comes from
//! here, apart from the diagnostics of the API section and the values filled in. The buttons of
//! the system's own dialogs (the file dialog, and the message box after a lost graphics device)
//! are the system's texts. Each entry is a public constant, written as the API section writes
//! its entries:
//!
//! ```text
//! NAME = "app.id", "text with {placeholders}", fix: "the fix of a diagnostic";
//! ```
//!
//! Two kinds of numbers are exceptions to ADR-0011's rule that numbers are written in the
//! shortest form that reads back as the same f64, which the diagnostics keep: the times of the
//! states (in the time label, `app.state.time`, and in the dialogs of states that are not
//! drawn) are rounded to 4 significant digits before they are written in the shortest form, as
//! the command line's progress lines are, and the colour bar's values are written with 2
//! decimals.

section! {
    pub,

    // The window and its menu.
    WINDOW_TITLE = "app.window.title", "FormSim";
    WINDOW_TITLE_FILE = "app.window.title_file", "{file} – FormSim";
    MENU_FILE = "app.menu.file", "File";
    MENU_OPEN = "app.menu.open", "Open…";
    FILE_DIALOG_RESULTS = "app.file_dialog.results", "FormSim results";

    // Opening a file, and the 3-D view.
    LOAD_OPENING = "app.load.opening", "Opening {file}";
    LOAD_NO_STATES = "app.load.no_states",
        "{file} holds no states, so there is nothing to show: the run that wrote it stopped \
         before its first state, or the file is damaged",
        fix: "run the project again";
    LOAD_NO_NODES = "app.load.no_nodes",
        "{file} holds a blank without nodes, so there is nothing to show: the results file is \
         damaged",
        fix: "run the simulation again, and report it as a bug in FormSim if it happens again";
    LOAD_THREAD = "app.load.thread",
        "cannot start the thread that opens {file}: {error}",
        fix: "close other programs, then open the file again";
    VIEW_EMPTY = "app.view.empty", "Open a results file from the File menu";
    VIEW_NOT_DRAWN = "app.view.not_drawn",
        "This state is not drawn: a position or a value in it is not finite";
    VIEW_FIT = "app.view.fit", "Fit the view";

    // The states and the animation.
    STATE_LABEL = "app.state.label", "State {number} of {count}";
    STATE_TIME = "app.state.time", "t = {time} s";
    PLAY = "app.play", "Play";
    PAUSE = "app.pause", "Pause";
    PREVIOUS = "app.previous", "Previous";
    NEXT = "app.next", "Next";
    WRAP = "app.wrap", "Repeat";

    // The fringe's range and the colour bar.
    RANGE_LABEL = "app.range.label", "Range";
    RANGE_PER_STATE = "app.range.per_state", "This state";
    RANGE_GLOBAL = "app.range.global", "All states";
    COLOUR_BAR_TITLE = "app.colour_bar.title", "Thinning";
    COLOUR_BAR_VALUE = "app.colour_bar.value", "{value} %";

    // The dialogs: the title, the message of the app's own errors, the message ID, the
    // buttons, and the text that Copy puts on the clipboard, one line each for the title, the
    // message and the message ID (FS-286).
    DIALOG_ERROR = "app.dialog.error", "Error";
    DIALOG_WARNING = "app.dialog.warning", "Warning";
    MESSAGE = "app.message", "{cause}. Fix: {fix}";
    DIALOG_ID = "app.dialog.id", "Message ID: {id}";
    DIALOG_OK = "app.dialog.ok", "OK";
    DIALOG_COPY = "app.dialog.copy", "Copy";
    DIALOG_COPY_TEXT = "app.dialog.copy_text", "{title}\n{message}\n{id_line}";

    // The app's own errors.
    STATE_NOT_FINITE_ONE = "app.state.not_finite_one",
        "a position or a value is not finite in state {number} of {count}, at t = {time} s, so \
         that state is not drawn: the run diverged, or the results file is damaged",
        fix: "run the simulation again, and report it as a bug in FormSim if it happens again";
    STATE_NOT_FINITE = "app.state.not_finite",
        "a position or a value is not finite in {bad} of the {count} states, first in state \
         {number} at t = {time} s, so those states are not drawn: the run diverged, or the \
         results file is damaged",
        fix: "run the simulation again, and report it as a bug in FormSim if it happens again";
    RENDER_NO_ADAPTER = "app.render.no_adapter",
        "no graphics adapter was found, not even a software one",
        fix: "update the graphics driver; on a remote or virtual machine, turn on 3-D graphics";
    RENDER_NO_DEVICE = "app.render.no_device",
        "the graphics adapter could not start a device: {reason}",
        fix: "update the graphics driver";
    RENDER_INVALID_SIZE = "app.render.invalid_size",
        "the view of {width} × {height} pixels is larger than the graphics device allows, \
         {limit} pixels a side",
        fix: "make the window smaller";
    RENDER_TOO_LARGE = "app.render.too_large",
        "the results need a graphics buffer of {bytes} bytes, more than the graphics device's \
         largest, {limit} bytes",
        fix: "view a results file with fewer elements, or use a computer with more graphics \
              memory";
    RENDER_OUT_OF_MEMORY = "app.render.out_of_memory",
        "the graphics device or the computer ran out of memory",
        fix: "close other programs and open the file again; if it happens again, view a \
              results file with fewer elements";
    RENDER_READBACK = "app.render.readback",
        "reading the image back from the graphics device failed: {reason}",
        fix: "update the graphics driver, and report it as a bug in FormSim if it happens again";
    RENDER_DEVICE_LOST = "app.render.device_lost",
        "the graphics device stopped working: {reason}",
        fix: "start FormSim again; if it happens again, update the graphics driver";
    START_FAILED = "app.start.failed",
        "FormSim could not open its window: {error}",
        fix: "update the graphics driver, and report it as a bug in FormSim if it happens again";
    INTERNAL_PANIC = "app.internal.panic",
        "FormSim stopped at an internal error: {message} ({location})",
        fix: "report it as a bug in FormSim, with this message";
    INTERNAL_PANIC_NO_LOCATION = "app.internal.panic.no_location",
        "FormSim stopped at an internal error: {message}",
        fix: "report it as a bug in FormSim, with this message";
    INTERNAL_PANIC_NO_MESSAGE = "app.internal.panic.no_message",
        "a panic without a message";
}
