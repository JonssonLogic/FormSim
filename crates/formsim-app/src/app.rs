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
/// the system's OK button. It needs no graphics device, so it serves when the window did not
/// open or the device was lost; every other dialog is drawn in the window.
pub fn show_native(dialog: &Dialog) {
    let _ = rfd::MessageDialog::new;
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
/// [`show_native`] shows [`Dialog::start_failed`] with eframe's error, and the status is
/// failure; after a lost graphics device, too.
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
    /// The state whose scene the renderer holds.
    uploaded: Option<usize>,
    /// Whether the last frame of the 3-D view failed, so its error is not shown again.
    render_failed: bool,
    /// wgpu's message when the device was lost, set by the device-lost callback.
    device_lost: Arc<Mutex<Option<String>>>,
    /// Set when the device was lost, for [`run`]'s exit status.
    failed: Arc<AtomicBool>,
}

impl App {
    /// The app of a new window, on eframe's wgpu device in `render_state`:
    ///
    /// - the 3-D view's [`Renderer`], made with `Renderer::new(&device,` [`VIEW_FORMAT`]`)`;
    /// - the device-lost callback (`Device::set_device_lost_callback`): when wgpu reports
    ///   `DeviceLostReason::Unknown`, the device was lost (a driver reset, a removed GPU, or an
    ///   out-of-memory in an upload, which loses the device in wgpu-core 30): the callback,
    ///   which runs on any thread, stores wgpu's message and asks `ctx` for a repaint;
    ///   `Destroyed` comes only from the app's own `destroy()`, and is ignored;
    /// - a [`Loader`] for `file`, if there is one.
    ///
    /// `failed` is set when the device was lost, for [`run`]'s exit status.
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
    /// One frame. In this order:
    ///
    /// 1. **A lost device:** if the callback stored a message, [`show_native`] shows
    ///    [`Dialog::device_lost`] with it, the window closes (`ViewportCommand::Close`), and
    ///    nothing more is drawn with the renderer: egui cannot draw a dialog on a lost device
    ///    (the owner's decision of 2026-12-25).
    /// 2. **The load:** [`Loader::poll`]. A viewer replaces the one shown (a failed load keeps
    ///    it), the window's title names its file
    ///    ([`window_title`](crate::text::window_title), through `ViewportCommand::Title`), and
    ///    its [`dialogs`](Viewer::dialogs) join the queue; a dialog joins the queue. While the
    ///    file opens, the loader's [`label`](Loader::label) shows with a spinner, and the frame
    ///    asks for a repaint, since `poll` needs frames.
    /// 3. **The menu:** File → Open ([`Labels::menu_file`], [`Labels::menu_open`]) shows rfd's
    ///    file dialog with the filter [`Labels::file_dialog_results`] for `fsres`, and starts a
    ///    [`Loader`] for the chosen file, which replaces a load in progress.
    /// 4. **The controls** (with a file): Previous, Play or Pause, Next, a slider over the
    ///    states with [`Viewer::state_label`], [`Viewer::time_label`], Repeat
    ///    ([`AtEnd::Wrap`](crate::viewer::AtEnd::Wrap)), the range (this state or all states)
    ///    and Fit, each label from [`Labels`]. While the animation plays,
    ///    [`Viewer::advance`] gets egui's frame time, and the frame asks for a repaint.
    /// 5. **The colour bar** (with a range): [`Viewer::colour_bar`]'s title, its maximum at the
    ///    top and its minimum at the bottom of a strip in the renderer's colours
    ///    ([`fringe_colour`](formsim_render::fringe_colour)).
    /// 6. **The 3-D view:** [`Labels::view_empty`] without a file, [`Labels::view_not_drawn`]
    ///    at a state that cannot be drawn ([`Viewer::scene`] is `None`); otherwise, at the
    ///    view's size in pixels (its size in points times egui's pixels per point, rounded),
    ///    and nothing at all if a side is 0:
    ///    - without a camera, [`Viewer::fit`]; a drag with the primary button orbits
    ///      ([`Viewer::orbit`]), with the secondary or middle button pans ([`Viewer::pan`]),
    ///      the wheel zooms ([`Viewer::zoom`], about 10 % a notch), and Fit fits again;
    ///    - when the current state changed, `set_shell` and `set_tools` upload its scene;
    ///    - `prepare` with the camera and the range of [`Viewer::range`], before the texture is
    ///      made or resized to the view's size, so that a view larger than the device allows
    ///      gives `InvalidSize` and not a wgpu validation error; the texture is registered with
    ///      egui-wgpu's renderer (`register_native_texture`, then
    ///      `update_egui_texture_from_wgpu_texture` after a resize);
    ///    - `render` into the texture, in one encoder that the queue submits, and the texture
    ///      shown as an image of the view's size.
    ///
    ///    An error of `set_shell`, `set_tools` or `prepare` leaves the view blank, and its
    ///    dialog ([`Dialog::from_render_error`]) joins the queue once, not in every frame,
    ///    until a frame draws again.
    /// 7. **The dialogs:** the first in the queue, in a modal window with its
    ///    [`title`](Dialog::title), its message, its [`id_line`](Dialog::id_line) and the
    ///    button [`Labels::dialog_ok`], which closes it; then the next.
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let _ = (ui, frame);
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
