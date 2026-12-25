//! The eframe app around the view model: the window with its menu, the 3-D view, the colour
//! bar, the state's controls and the dialogs. What needs a window is checked by hand, by the
//! owner in the M1 demo (FS-110; FS-113, criterion 6); what does not is in the other modules,
//! where the tests reach it.

use std::collections::VecDeque;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use eframe::egui;
use eframe::egui_wgpu::{self, wgpu};
use formsim_render::Renderer;

use crate::dialog::Dialog;
use crate::loader::Loader;
use crate::text::Labels;
use crate::viewer::Viewer;

/// The window's size when it opens, in points.
pub const WINDOW_SIZE: [f32; 2] = [1280.0, 800.0];

/// The format of the 3-D view's texture, which egui shows as an image: egui-wgpu's
/// `register_native_texture` takes `Rgba8Unorm`, so the renderer draws into it through its
/// non-sRGB path, which writes the sRGB levels (FS-109).
pub const VIEW_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// The 3-D view's background, in sRGB with alpha last: white, as a printed figure has it.
pub const VIEW_BACKGROUND: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

/// Whether the 3-D view draws the blank's element edges over the fringe: yes, so that the
/// mesh shows.
pub const VIEW_EDGES: bool = true;

/// How far the animation advances in one frame at most, in s: egui's frame time, `stable_dt`,
/// is limited to this, as egui's docs advise, so that a frame that stalls slows the animation
/// down instead of jumping over states.
pub const MAX_FRAME_TIME: f64 = 0.1;

/// The results file named on the command line: the first argument after the program's name,
/// as it is (it need not be valid Unicode); `None` without one. Further arguments are ignored,
/// as a file manager may pass several files.
pub fn file_argument(args: impl IntoIterator<Item = OsString>) -> Option<PathBuf> {
    let _ = args.into_iter();
    todo!("FS-113: the results file on the command line")
}

/// The text of the system's message box for `dialog`: its message, an empty line, and its
/// [`id_line`](Dialog::id_line). The box's title is the dialog's [`title`](Dialog::title).
pub fn native_description(dialog: &Dialog) -> String {
    todo!("FS-113: the message box's text for {}", dialog.id)
}

/// Shows `dialog` in the system's message box, through rfd, and waits until the user closes
/// it: with an error's or a warning's icon, the dialog's title, [`native_description`], and
/// the system's OK button; with `parent` as its parent (`set_parent`) when it is `Some`, so
/// that the window, which does not draw while it waits, cannot cover the box. It needs no
/// graphics device, so it serves when the window did not open or the device was lost; every
/// other dialog is drawn in the window. `parent` is `None` when the window did not open, and
/// while it is minimised (step 1 of [`logic`](eframe::App::logic)).
pub fn show_native(dialog: &Dialog, parent: Option<&eframe::Frame>) {
    let _ = (rfd::MessageDialog::new, parent);
    todo!("FS-113: the message box for {}", dialog.id)
}

/// Runs the app, `formsim-app [results file]` (FS-113, criterion 6): opens the window
/// ([`WINDOW_SIZE`], titled [`window_title`](crate::text::window_title) without a file) with
/// eframe's wgpu renderer, the only one this build has, and starts opening the file of
/// [`file_argument`], if there is one.
///
/// eframe's app creator gets the wgpu render state from its `CreationContext`; it is always
/// there with the wgpu renderer, but if it is not, the creator fails with the text of
/// [`app::RENDER_NO_ADAPTER`](formsim_api::strings::app::RENDER_NO_ADAPTER) as its error.
///
/// Returns success when the user closed the window. If eframe could not open the window,
/// [`show_native`] shows [`Dialog::start_failed`] with eframe's error, without a parent, and
/// the status is failure; after a lost graphics device, too.
///
/// On Windows the app is a console program in version 0, and a launch from the file manager
/// also opens a console window. A panic's message goes to the console: started from a
/// terminal, it stays there; started from the file manager, whether it can be read depends on
/// the console host, and the classic console host closes its window when the app ends, so the
/// message goes with it. Hiding the console (`windows_subsystem = "windows"`) would lose the
/// message whenever stderr is not redirected (`2> file`), so it waits for panics shown in a
/// message box (a follow-up).
pub fn run(args: impl IntoIterator<Item = OsString>) -> ExitCode {
    let _ = args.into_iter();
    todo!("FS-113: run the app with file_argument, App::new and show_native")
}

/// The app's state between frames.
///
/// The private fields are the scaffold's plan; the implementation may change them.
#[expect(dead_code, reason = "scaffold for FS-113")]
pub struct App {
    /// The labels of the menu and the controls.
    labels: Labels,
    /// eframe's device, queue and egui renderer, which the 3-D view shares.
    render_state: egui_wgpu::RenderState,
    /// The 3-D view's renderer, on eframe's device, drawing into a texture of [`VIEW_FORMAT`].
    renderer: Renderer,
    /// The 3-D view's texture, its view, its size in pixels and its egui texture ID, once a
    /// frame has drawn.
    target: Option<(
        wgpu::Texture,
        wgpu::TextureView,
        (u32, u32),
        egui::TextureId,
    )>,
    /// The open file.
    viewer: Option<Viewer>,
    /// The file that opens.
    loader: Option<Loader>,
    /// The dialogs still to show, the first one shown.
    dialogs: VecDeque<Dialog>,
    /// The state of the viewer shown whose scene the renderer holds; `None` before the first
    /// upload, and again whenever a new viewer arrives, whose states the renderer does not
    /// hold.
    uploaded: Option<usize>,
    /// Whether the last frame of the 3-D view failed, so its error is not shown again; false
    /// again whenever a new viewer arrives.
    render_failed: bool,
    /// Whether the 3-D view's last error was `RenderError::OutOfMemory`, with no frame drawn
    /// since: every `OutOfMemory` of step 6 sets it, also one whose dialog `render_failed`
    /// holds back. In wgpu-core 30 an out-of-memory upload (`write_buffer`) also loses the
    /// device, and wgpu calls the device-lost callback inside the call that failed, so a loss
    /// that follows it is shown as that error. While the flag is set, a loss of another cause,
    /// such as a driver reset, is shown as an out of memory too: rare, and accepted. False
    /// again when a frame draws, as `render_failed` is, and whenever a new viewer arrives.
    out_of_memory: bool,
    /// wgpu's message when the device was lost, or the reason's name when the message is
    /// empty, set by the device-lost callback and taken out by step 1.
    device_lost: Arc<Mutex<Option<String>>>,
    /// Set by step 1 of [`logic`](eframe::App::logic) when it handles a lost device, never by
    /// the device-lost callback, for [`run`]'s exit status.
    failed: Arc<AtomicBool>,
}

impl App {
    /// The app of a new window, on eframe's wgpu device in `render_state`:
    ///
    /// - the 3-D view's [`Renderer`], made with `Renderer::new(&device,` [`VIEW_FORMAT`]`)`;
    /// - the device-lost callback (`Device::set_device_lost_callback`), which runs on any
    ///   thread: the device was lost (a driver reset, a removed GPU, or an out-of-memory in an
    ///   upload, which loses the device in wgpu-core 30). The callback stores wgpu's message,
    ///   or the reason's name (`format!("{reason:?}")`) when the message is empty, and asks
    ///   `ctx` for a repaint, which calls [`logic`](eframe::App::logic) even while the window
    ///   is minimised. The callback does not set `failed`. Every reason is a loss: wgpu-core 30
    ///   reports `Destroyed` after `Device::destroy`, which neither the app nor eframe calls,
    ///   and, with an empty message, to a callback set on a device that was already lost;
    /// - one `device.poll(wgpu::PollType::Poll)` after the callback is set, whose result is
    ///   ignored. It does not block, and it is there for a loss between eframe's creation of
    ///   the device and `App::new`: wgpu 30 drops every error of the type `DeviceLost`, so such
    ///   a loss reaches no error scope and no error handler, and without the poll the window
    ///   would never draw, show no message, and [`run`] would return success. In wgpu-core 30
    ///   the poll reports it to the callback, either as `Destroyed` with an empty message
    ///   (`maintain`) or as a loss when the fence query fails;
    /// - a [`Loader`] for `file`, if there is one.
    ///
    /// `failed` is set by step 1 of [`logic`](eframe::App::logic) when it handles a lost
    /// device, never by the callback, for [`run`]'s exit status: a callback that set it would
    /// make step 1 return before the message box and the close, and leave the window blank.
    pub fn new(
        ctx: &egui::Context,
        render_state: egui_wgpu::RenderState,
        file: Option<PathBuf>,
        failed: Arc<AtomicBool>,
    ) -> App {
        let _ = (ctx, render_state, file, failed, Labels::default);
        todo!("FS-113: the app of a new window")
    }
}

impl eframe::App for App {
    /// The part of a frame that draws nothing, which eframe also calls while the window is
    /// minimised or hidden, when a repaint is asked for (it then runs no
    /// [`ui`](eframe::App::ui)), so that a lost device and a finished load are handled at once.
    /// In this order:
    ///
    /// 1. **A lost device:** if `failed` is already set (a loss handled in an earlier pass),
    ///    `logic` returns at once. Otherwise, if the callback stored a message, step 1 takes
    ///    it out (`Option::take`) and sets `failed`, so that the message box shows once:
    ///    eframe runs `ui` after `logic` in the same pass, and one more pass before the
    ///    window closes. Then the system's message box ([`show_native`])
    ///    shows [`Dialog::device_lost`] with the message, or, if the 3-D view's last error was
    ///    an out of memory (`out_of_memory`), that error's dialog instead, whose cause and fix
    ///    are the true ones: wgpu-core 30 loses the device after an out-of-memory upload, and
    ///    the device-lost fix does not fit that cause. The box's parent is the window, unless
    ///    the window is minimised (`viewport().minimized` is `Some(true)`): Windows hides the
    ///    owned windows of a minimised window, and the box would wait out of sight. Then the
    ///    window closes (`ViewportCommand::Close`), and nothing more is drawn with the
    ///    renderer: egui cannot draw a dialog on a lost device (the owner's decision of
    ///    2026-12-25). The dialogs still in the queue are not shown.
    /// 2. **The load:** [`Loader::poll`]. Either outcome ends the load (the loader is
    ///    dropped). A viewer replaces the one shown (a failed load keeps it), the window's
    ///    title names its file ([`window_title`](crate::text::window_title), through
    ///    `ViewportCommand::Title`), and its [`dialogs`](Viewer::dialogs) join the queue. A
    ///    viewer that arrives makes the renderer's scene stale, even at the same state
    ///    index: `uploaded` becomes `None`, so that step 6 uploads the new file's scene, and
    ///    `render_failed` and `out_of_memory` become false, so that the new file's errors show.
    ///    A failed load's dialog joins the queue. While the file opens, `logic` asks for a
    ///    repaint, since `poll` needs frames.
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let _ = (ctx, frame);
        todo!("FS-113: the lost device and the load")
    }

    /// The part of a frame that draws, after [`logic`](eframe::App::logic). Once step 1 has
    /// handled a lost device (`failed` is set), it draws nothing. Otherwise, in this order:
    ///
    /// 3. **The menu:** File → Open ([`Labels::menu_file`], [`Labels::menu_open`]) shows rfd's
    ///    file dialog with the filter [`Labels::file_dialog_results`] for `fsres` and the
    ///    window as its parent (`set_parent(frame)`), so that the window, which does not draw
    ///    while the dialog is open, cannot cover it, and starts a [`Loader`] for the chosen
    ///    file, which replaces a load in progress. While a file opens, the loader's
    ///    [`label`](Loader::label) shows with a spinner.
    /// 4. **The controls** (with a file): Previous, Play or Pause, Next, a slider over the
    ///    states with [`Viewer::state_label`], [`Viewer::time_label`], Repeat
    ///    ([`AtEnd::Wrap`](crate::viewer::AtEnd::Wrap)), the range (this state or all states)
    ///    and Fit, each label from [`Labels`]. While the animation plays,
    ///    [`Viewer::advance`] gets egui's `stable_dt`, not more than [`MAX_FRAME_TIME`], and
    ///    the frame asks for a repaint. Not `unstable_dt`: after an idle wait it is the whole
    ///    wait, and Play would jump many states at once.
    /// 5. **The colour bar** (with a range): [`Viewer::colour_bar`]'s title, its maximum at the
    ///    top and its minimum at the bottom of a strip in the renderer's colours
    ///    ([`fringe_colour`](formsim_render::fringe_colour)).
    /// 6. **The 3-D view:** [`Labels::view_empty`] without a file, [`Labels::view_not_drawn`]
    ///    at a state that cannot be drawn ([`Viewer::scene`] is `None`); otherwise, at the
    ///    view's size in pixels (its size in points times egui's pixels per point, rounded),
    ///    and nothing at all if a side is 0:
    ///    - without a camera, [`Viewer::fit`]; a drag with the primary button orbits
    ///      ([`Viewer::orbit`]), with the secondary or middle button pans ([`Viewer::pan`]),
    ///      the wheel zooms ([`Viewer::zoom`], about 10 % a notch), and Fit fits again. The
    ///      drag's delta, which egui gives in points, is passed in pixels (times egui's pixels
    ///      per point), as the view's size is, so that the pan follows the mouse on a scaled
    ///      display;
    ///    - when the current state is not the one `uploaded` names, `set_shell` and
    ///      `set_tools` upload its scene;
    ///    - `prepare` with the camera and `RenderOptions { range: Viewer::range, edges:`
    ///      [`VIEW_EDGES`]`, background:` [`VIEW_BACKGROUND`] `}`, before the texture is made or
    ///      resized to the view's size, so that a view larger than the device allows gives
    ///      `InvalidSize` and not a wgpu validation error. The texture alone
    ///      (`create_texture`) is made inside an out-of-memory error scope
    ///      (`push_error_scope(ErrorFilter::OutOfMemory)`), as the renderer makes its depth
    ///      texture of the same size: without one, an out-of-memory error goes to wgpu's
    ///      default error handler, which panics. wgpu 30's core backend returns a `pop()`
    ///      future that is already ready, which wgpu does not document: poll it once with
    ///      `Waker::noop()`. `Poll::Pending` means that a wgpu update changed this:
    ///      `unreachable!`, with a message that names wgpu 30. A failed scope is
    ///      `RenderError::OutOfMemory`, and nothing is made from the texture: in wgpu-core 30 a
    ///      texture whose allocation failed is invalid, and `create_view` on it is a validation
    ///      error, which the scope does not catch and the default handler panics on. Only after
    ///      `pop()` gives no error are the texture's view made, the texture registered with
    ///      egui-wgpu's renderer (`register_native_texture`, then
    ///      `update_egui_texture_from_wgpu_texture` after a resize), and `target` replaced;
    ///    - `render` into the texture, in one encoder that the queue submits, and the texture
    ///      shown as an image of the view's size.
    ///
    ///    An error of `set_shell`, `set_tools`, `prepare` or the texture leaves the view blank,
    ///    and its dialog ([`Dialog::from_render_error`]) joins the queue once, not in every
    ///    frame, until a frame draws again; an `OutOfMemory` also sets `out_of_memory`, for
    ///    step 1.
    /// 7. **The dialogs:** the first in the queue, in a modal window with its
    ///    [`title`](Dialog::title), its message, its [`id_line`](Dialog::id_line) and the
    ///    button [`Labels::dialog_ok`], which closes it; then the next.
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let _ = (ui, frame, VIEW_BACKGROUND, VIEW_EDGES, MAX_FRAME_TIME);
        todo!("FS-113: a frame of the app")
    }
}

#[cfg(test)]
mod tests {
    use formsim_api::Severity;

    use super::*;

    /// An argument that is not valid Unicode, as Windows and Unix each make one.
    fn non_unicode_argument() -> OsString {
        #[cfg(windows)]
        {
            use std::os::windows::ffi::OsStringExt;
            OsString::from_wide(&[u16::from(b'r'), 0xD800, u16::from(b'.')])
        }
        #[cfg(not(windows))]
        {
            use std::os::unix::ffi::OsStringExt;
            OsString::from_vec(vec![b'r', 0xFF, b'.'])
        }
    }

    #[test]
    #[ignore = "FS-113"]
    fn the_first_argument_is_the_results_file() {
        let args = |list: &[&str]| list.iter().map(OsString::from).collect::<Vec<_>>();
        assert_eq!(file_argument(args(&["formsim-app"])), None);
        assert_eq!(file_argument(Vec::new()), None);
        assert_eq!(
            file_argument(args(&["formsim-app", "runs/forming.fsres"])),
            Some(PathBuf::from("runs/forming.fsres"))
        );
        assert_eq!(
            file_argument(args(&["formsim-app", "a.fsres", "b.fsres"])),
            Some(PathBuf::from("a.fsres"))
        );
        let odd = non_unicode_argument();
        assert_eq!(
            file_argument([OsString::from("formsim-app"), odd.clone()]),
            Some(PathBuf::from(odd))
        );
    }

    #[test]
    #[ignore = "FS-113"]
    fn the_message_box_gives_the_message_then_the_id() {
        let dialog = Dialog {
            id: "app.render.device_lost",
            severity: Severity::Error,
            message: "the cause. Fix: the fix".to_owned(),
        };
        assert_eq!(
            native_description(&dialog),
            "the cause. Fix: the fix\n\nMessage ID: app.render.device_lost"
        );
    }
}
