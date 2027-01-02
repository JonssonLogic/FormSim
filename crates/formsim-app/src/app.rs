//! The eframe app around the view model: the window with its menu, the 3-D view, the colour
//! bar, the state's controls and the dialogs. What needs a window is checked by hand, by the
//! owner in the M1 demo (FS-110; FS-113, criterion 6); what does not is in the other modules,
//! where the tests reach it.

use std::collections::VecDeque;
use std::ffi::OsString;
use std::future::Future;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Context, Poll, Waker};

use eframe::egui;
use eframe::egui_wgpu::{self, wgpu};
use formsim_api::Severity;
use formsim_api::strings::app as strings;
use formsim_render::{RenderError, RenderOptions, Renderer};

use crate::dialog::Dialog;
use crate::loader::Loader;
use crate::text::{self, Labels};
use crate::viewer::{RangeMode, Viewer};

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

/// The colour bar's panel width, in points.
const COLOUR_BAR_WIDTH: f32 = 96.0;

/// The colour strip's width, in points.
const COLOUR_BAR_STRIP_WIDTH: f32 = 24.0;

/// The height kept under the strip for the minimum's label, in points.
const COLOUR_BAR_LABEL_HEIGHT: f32 = 28.0;

/// The number of bands of the colour strip, which is also its least height in points.
const COLOUR_BAR_STEPS: f32 = 64.0;

/// How much one wheel notch zooms: about 10 %. A notch is egui's `line_scroll_speed` points of
/// scroll (`InputOptions`), which the view reads from the context.
const ZOOM_PER_NOTCH: f32 = 1.1;

/// The dialog's largest width, in points.
const DIALOG_WIDTH: f32 = 480.0;

/// The dialog window's ID in egui's memory, which is not shown.
const DIALOG_ID: &str = "formsim-dialog";

/// The results file named on the command line: the first argument after the program's name,
/// as it is (it need not be valid Unicode); `None` without one. Further arguments are ignored,
/// as a file manager may pass several files.
pub fn file_argument(args: impl IntoIterator<Item = OsString>) -> Option<PathBuf> {
    args.into_iter().nth(1).map(PathBuf::from)
}

/// The text of the system's message box for `dialog`: its message, an empty line, and its
/// [`id_line`](Dialog::id_line). The box's title is the dialog's [`title`](Dialog::title).
pub fn native_description(dialog: &Dialog) -> String {
    format!("{}\n\n{}", dialog.message, dialog.id_line())
}

/// Shows `dialog` in the system's message box, through rfd, and waits until the user closes
/// it: with an error's or a warning's icon, the dialog's title, [`native_description`], and
/// the system's OK button; with `parent` as its parent (`set_parent`) when it is `Some`, so
/// that the window, which does not draw while it waits, cannot cover the box. It needs no
/// graphics device, so it serves when the window did not open or the device was lost; every
/// other dialog is drawn in the window. `parent` is `None` when the window did not open or has
/// gone ([`run`] shows the dialog of [`run_outcome`] after the event loop), and while it is
/// minimised (step 1 of [`logic`](eframe::App::logic)).
pub fn show_native(dialog: &Dialog, parent: Option<&eframe::Frame>) {
    let level = match dialog.severity {
        Severity::Error => rfd::MessageLevel::Error,
        Severity::Warning => rfd::MessageLevel::Warning,
    };
    let mut message = rfd::MessageDialog::new()
        .set_level(level)
        .set_title(dialog.title())
        .set_description(native_description(dialog))
        .set_buttons(rfd::MessageButtons::Ok);
    if let Some(parent) = parent {
        message = message.set_parent(parent);
    }
    let _ = message.show();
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
    let file = file_argument(args);
    let failed = Arc::new(AtomicBool::new(false));
    let title = text::window_title(None);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(WINDOW_SIZE)
            .with_title(title.clone()),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    let creator_failed = Arc::clone(&failed);
    let result = eframe::run_native(
        &title,
        options,
        Box::new(move |creation| {
            let Some(render_state) = creation.wgpu_render_state.clone() else {
                return Err(text::text(strings::RENDER_NO_ADAPTER, &[]).into());
            };
            let app: Box<dyn eframe::App> = Box::new(App::new(
                &creation.egui_ctx,
                render_state,
                file,
                creator_failed,
            ));
            Ok(app)
        }),
    );
    match result {
        Err(error) => {
            show_native(&Dialog::start_failed(&error), None);
            ExitCode::FAILURE
        }
        Ok(()) if failed.load(Ordering::SeqCst) => ExitCode::FAILURE,
        Ok(()) => ExitCode::SUCCESS,
    }
}

/// What [`run`] shows and returns once eframe's event loop, which `start` runs, has ended
/// (FS-284):
///
/// - a panic out of the event loop: `Err(Some(dialog))`. winit 0.30 on Windows resumes a panic
///   of the app's code after its event loop (`panic::resume_unwind`), and eframe 0.38 does not
///   catch it, so the panic reaches `run_outcome`, which [`run`] calls; so does a panic of the
///   loader's job, which [`Loader::poll`] resumes on the UI thread. The dialog is the
///   out-of-memory one (`Dialog::from_render_error(&RenderError::OutOfMemory)`) if
///   `uncaptured_out_of_memory` is set: the panic followed an out of memory that step 1 of
///   [`logic`](eframe::App::logic) had not shown yet, such as egui-wgpu's own panic when it
///   cannot make a staging buffer ("Failed to create staging buffer"), or the panic of
///   [`uncaptured_error`] at the validation error of a view of a new texture whose allocation
///   failed. Otherwise it is [`Dialog::internal_error`] of the payload's text
///   ([`panics::message`](crate::panics::message)) and of the location that
///   [`panics::take_location`](crate::panics::take_location) gives. Either way the location is
///   taken out, so that none stays behind;
/// - eframe's `Err(error)`: `Err(Some(dialog))`, with [`Dialog::start_failed`] of the error;
/// - `Ok(())`: `Err(None)` if `failed` is set (a lost device or an uncaptured out of memory,
///   whose message box step 1 has shown), and otherwise `Ok(())`.
///
/// `failed` is read after `start` returns, since step 1 sets it during the run; with `failed`
/// set, a panic and eframe's error still give their dialogs. winit 0.30.13 drops a panic that
/// is still parked when its event loop exits (`reset_runner`), and `start` then returns
/// `Ok(())`: rare, and accepted.
///
/// `run` shows the dialog with [`show_native`], without a parent, and returns failure for every
/// `Err`.
pub fn run_outcome(
    start: impl FnOnce() -> Result<(), eframe::Error>,
    failed: &AtomicBool,
    uncaptured_out_of_memory: &AtomicBool,
) -> Result<(), Option<Dialog>> {
    let _ = (start, failed, uncaptured_out_of_memory);
    todo!("FS-284: the outcome of eframe's run, a panic out of it included")
}

/// The app's state between frames.
///
/// The private fields are the scaffold's plan; the implementation may change them.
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
    /// Whether Fit was clicked since the 3-D view last drew: it needs the view's size, which
    /// only the view knows.
    fit_requested: bool,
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
    ///   ignored: with `PollType::Poll` wgpu 30 returns no `Err`. It does not block, and it is
    ///   there for a loss between eframe's creation of the device and `App::new`: wgpu 30
    ///   drops every error of the type `DeviceLost`, so such a loss reaches no error scope and
    ///   no error handler, and without the poll the window would never draw, show no message,
    ///   and [`run`] would return success. The poll reports such a loss to the callback as
    ///   `Destroyed` with an empty message (`maintain`, once the queue is empty). On Vulkan,
    ///   where the fence query can fail on a lost device, `lose` reports the loss with wgpu's
    ///   message and then `poll` panics (`handle_error_fatal`, "Error in Device::poll"): the
    ///   app then ends with that panic's message on the console and no box, as it does for a
    ///   loss that the poll is the first to see: rare, and accepted (FS-284 has the fix);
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
        let renderer = Renderer::new(&render_state.device, VIEW_FORMAT);
        let device_lost = Arc::new(Mutex::new(None));
        let slot = Arc::clone(&device_lost);
        let repaint = ctx.clone();
        render_state
            .device
            .set_device_lost_callback(move |reason, message| {
                let message = if message.is_empty() {
                    format!("{reason:?}")
                } else {
                    message
                };
                *slot.lock().unwrap_or_else(PoisonError::into_inner) = Some(message);
                repaint.request_repaint();
            });
        // A loss before the callback was set: see the doc comment.
        let _ = render_state.device.poll(wgpu::PollType::Poll);
        App {
            labels: Labels::default(),
            render_state,
            renderer,
            target: None,
            viewer: None,
            loader: file.map(Loader::start),
            dialogs: VecDeque::new(),
            uploaded: None,
            render_failed: false,
            out_of_memory: false,
            fit_requested: false,
            device_lost,
            failed,
        }
    }
}

/// The handler of the GPU errors that no error scope caught (FS-284), which
/// [`App::new`] sets with `Device::on_uncaptured_error`; wgpu may call it on any thread.
///
/// - An `Error::OutOfMemory` sets `uncaptured_out_of_memory` and asks `ctx` for a repaint, so
///   that step 1 of [`logic`](eframe::App::logic) runs even while the window is minimised:
///   step 1 then shows `RenderError::OutOfMemory`'s dialog in the system's message box and
///   closes the window, as it does for a lost device. wgpu's own handler would panic before
///   step 1 could show the box. Such errors come from the calls outside every error scope: the
///   renderer's `write_uniforms`, the view's texture views, the submit, and egui-wgpu's own
///   uploads. When egui-wgpu then panics by itself (its staging buffer could not be made), or
///   a view of a new texture whose allocation failed gives a validation error,
///   [`run_outcome`] shows the same box, since the flag is set.
/// - Every other error panics as wgpu's own handler does, with `wgpu error: {error}` (without
///   the line break that wgpu's own handler adds), and [`run`] shows the panic in the system's
///   message box. Its location is always this function's `panic!`.
/// - While the thread is already panicking (`std::thread::panicking()`), such an error is
///   dropped instead: egui-wgpu's queue guard still submits in its `Drop` during an unwind,
///   and a second panic there would abort the process and lose the first panic's box. wgpu 30
///   avoids panicking during an unwind for the same reason.
pub fn uncaptured_error(
    error: wgpu::Error,
    uncaptured_out_of_memory: &AtomicBool,
    ctx: &egui::Context,
) {
    let _ = (uncaptured_out_of_memory, ctx);
    todo!("FS-284: the uncaptured error {error}")
}

/// Step 1's choice of dialog (FS-284), from what step 1 took out: `lost`, the device-lost
/// callback's message (`Option::take`), and `uncaptured_out_of_memory`, the flag of
/// [`uncaptured_error`] (`swap(false)`); `out_of_memory` is the 3-D view's field.
///
/// - `None` if neither was set: the device works. The 3-D view's own out of memory
///   (`out_of_memory` alone) has shown its dialog already.
/// - Otherwise the device counts as lost, and the dialog is the out-of-memory one
///   (`Dialog::from_render_error(&RenderError::OutOfMemory)`) if `uncaptured_out_of_memory`
///   or `out_of_memory` is true, and [`Dialog::device_lost`] with the message if not.
///   wgpu-core 30 loses the device at an out of memory in a staging buffer, a texture view or
///   the submit, and calls the device-lost callback before the error reaches the handler, so
///   both are set, and the out of memory is the cause, whose fix is the true one. An
///   uncaptured out of memory without a message (a new buffer or texture, which wgpu-core 30
///   leaves invalid without losing the device) counts as a loss too.
#[cfg_attr(not(test), expect(dead_code, reason = "scaffold for FS-284"))]
fn lost_device_dialog(
    lost: Option<String>,
    uncaptured_out_of_memory: bool,
    out_of_memory: bool,
) -> Option<Dialog> {
    let _ = (lost, uncaptured_out_of_memory, out_of_memory);
    todo!("FS-284: step 1's dialog")
}

impl App {
    /// Step 3: the menu, the file dialog and the note while a file opens.
    fn show_menu(&mut self, ui: &mut egui::Ui, frame: &eframe::Frame) {
        let mut open = false;
        egui::Panel::top("menu").show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.menu_button(self.labels.menu_file.as_str(), |ui| {
                    if ui.button(self.labels.menu_open.as_str()).clicked() {
                        open = true;
                        ui.close();
                    }
                });
                if let Some(loader) = &self.loader {
                    ui.spinner();
                    ui.label(loader.label());
                }
            });
        });
        if open {
            let picked = rfd::FileDialog::new()
                .add_filter(self.labels.file_dialog_results.as_str(), &["fsres"])
                .set_parent(frame)
                .pick_file();
            if let Some(path) = picked {
                self.loader = Some(Loader::start(path));
            }
        }
    }

    /// Step 4: the animation and the controls.
    fn show_controls(&mut self, ui: &mut egui::Ui) {
        let Some(viewer) = self.viewer.as_mut() else {
            return;
        };
        if viewer.is_playing() {
            let dt = f64::from(ui.input(|input| input.stable_dt)).min(MAX_FRAME_TIME);
            viewer.advance(dt);
            ui.ctx().request_repaint();
        }
        let labels = &self.labels;
        let fit = &mut self.fit_requested;
        egui::Panel::bottom("controls").show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button(labels.previous.as_str()).clicked() {
                    viewer.step(-1);
                }
                let playing = viewer.is_playing();
                let toggle = if playing { &labels.pause } else { &labels.play };
                if ui.button(toggle.as_str()).clicked() {
                    if playing {
                        viewer.pause();
                    } else {
                        viewer.play();
                    }
                }
                if ui.button(labels.next.as_str()).clicked() {
                    viewer.step(1);
                }
                let last = viewer.n_states() - 1;
                let mut index = viewer.current();
                let slider = egui::Slider::new(&mut index, 0..=last).show_value(false);
                if ui.add_enabled(last > 0, slider).changed() {
                    viewer.set_current(index);
                }
                ui.label(viewer.state_label());
                ui.label(viewer.time_label());
                let mut wrap = viewer.at_end() == crate::viewer::AtEnd::Wrap;
                if ui.checkbox(&mut wrap, labels.wrap.as_str()).changed() {
                    viewer.set_at_end(if wrap {
                        crate::viewer::AtEnd::Wrap
                    } else {
                        crate::viewer::AtEnd::Stop
                    });
                }
                ui.label(labels.range.as_str());
                let mut mode = viewer.range_mode();
                ui.radio_value(
                    &mut mode,
                    RangeMode::PerState,
                    labels.range_per_state.as_str(),
                );
                ui.radio_value(&mut mode, RangeMode::Global, labels.range_global.as_str());
                if mode != viewer.range_mode() {
                    viewer.set_range_mode(mode);
                }
                if ui.button(labels.view_fit.as_str()).clicked() {
                    *fit = true;
                }
            });
        });
    }

    /// Step 5: the colour bar.
    fn show_colour_bar(&self, ui: &mut egui::Ui) {
        let Some(bar) = self.viewer.as_ref().and_then(Viewer::colour_bar) else {
            return;
        };
        egui::Panel::right("colour_bar")
            .resizable(false)
            .exact_size(COLOUR_BAR_WIDTH)
            .show(ui, |ui| {
                ui.label(bar.title.as_str());
                ui.label(bar.max.as_str());
                let height =
                    (ui.available_height() - COLOUR_BAR_LABEL_HEIGHT).max(COLOUR_BAR_STEPS);
                let (rect, _) = ui.allocate_exact_size(
                    egui::vec2(COLOUR_BAR_STRIP_WIDTH, height),
                    egui::Sense::hover(),
                );
                let (min, max) = bar.range;
                let steps = COLOUR_BAR_STEPS as usize;
                for k in 0..steps {
                    // The maximum at the top.
                    let value = max - (max - min) * ((k as f32 + 0.5) / steps as f32);
                    let [r, g, b] = formsim_render::fringe_colour(value, bar.range);
                    let level = |c: f32| (c.clamp(0.0, 1.0) * 255.0).round() as u8;
                    let top = rect.top() + rect.height() * k as f32 / steps as f32;
                    let bottom = rect.top() + rect.height() * (k + 1) as f32 / steps as f32;
                    ui.painter().rect_filled(
                        egui::Rect::from_min_max(
                            egui::pos2(rect.left(), top),
                            egui::pos2(rect.right(), bottom),
                        ),
                        0.0,
                        egui::Color32::from_rgb(level(r), level(g), level(b)),
                    );
                }
                ui.label(bar.min.as_str());
            });
    }

    /// Step 6: the 3-D view.
    fn show_view(&mut self, ui: &mut egui::Ui) {
        let Some(viewer) = self.viewer.as_mut() else {
            ui.centered_and_justified(|ui| ui.label(self.labels.view_empty.as_str()));
            return;
        };
        let current = viewer.current();
        if viewer.states()[current].range.is_none() {
            ui.centered_and_justified(|ui| ui.label(self.labels.view_not_drawn.as_str()));
            return;
        }
        let (response, painter) =
            ui.allocate_painter(ui.available_size(), egui::Sense::click_and_drag());
        let rect = response.rect;
        let pixels_per_point = ui.pixels_per_point();
        let size = (
            (rect.width() * pixels_per_point).round() as u32,
            (rect.height() * pixels_per_point).round() as u32,
        );
        if size.0 == 0 || size.1 == 0 {
            return;
        }
        if self.fit_requested || viewer.camera().is_none() {
            viewer.fit(size);
            self.fit_requested = false;
        }
        let drag = response.drag_delta() * pixels_per_point;
        if response.dragged_by(egui::PointerButton::Primary) {
            viewer.orbit(drag.x, drag.y);
        } else if response.dragged_by(egui::PointerButton::Secondary)
            || response.dragged_by(egui::PointerButton::Middle)
        {
            viewer.pan(drag.x, drag.y, size);
        }
        if response.hovered() {
            let scroll = ui.input(|input| input.smooth_scroll_delta.y);
            if scroll != 0.0 {
                let notch = ui
                    .ctx()
                    .options(|options| options.input_options.line_scroll_speed);
                viewer.zoom(ZOOM_PER_NOTCH.powf(scroll / notch));
            }
        }
        let Some(camera) = viewer.camera() else {
            return;
        };
        let range = viewer
            .range()
            .expect("a state that can be drawn gives a range, per state and over all states");
        let device = &self.render_state.device;
        let queue = &self.render_state.queue;
        let mut outcome = Ok(());
        if self.uploaded != Some(current) {
            let Some(scene) = viewer.scene(current) else {
                unreachable!("a state with a range can be drawn: its scene exists");
            };
            // The two uploads are not atomic: after an error, the renderer may hold this blank
            // with the tools of the state before, so that no state counts as uploaded.
            self.uploaded = None;
            outcome = self
                .renderer
                .set_shell(device, queue, &scene.shell)
                .and_then(|()| self.renderer.set_tools(device, queue, &scene.tools));
            if outcome.is_ok() {
                self.uploaded = Some(current);
            }
        }
        if outcome.is_ok() {
            let options = RenderOptions {
                range,
                edges: VIEW_EDGES,
                background: VIEW_BACKGROUND,
            };
            outcome = self
                .renderer
                .prepare(device, queue, size, &camera, &options);
        }
        if outcome.is_ok() && self.target.as_ref().map(|target| target.2) != Some(size) {
            match view_texture(device, size) {
                Ok((texture, view)) => {
                    let mut egui_renderer = self.render_state.renderer.write();
                    let id = match &self.target {
                        Some((_, _, _, id)) => {
                            egui_renderer.update_egui_texture_from_wgpu_texture(
                                device,
                                &view,
                                wgpu::FilterMode::Linear,
                                *id,
                            );
                            *id
                        }
                        None => egui_renderer.register_native_texture(
                            device,
                            &view,
                            wgpu::FilterMode::Linear,
                        ),
                    };
                    drop(egui_renderer);
                    self.target = Some((texture, view, size, id));
                }
                Err(error) => outcome = Err(error),
            }
        }
        match (outcome, &self.target) {
            (Ok(()), Some((_, view, _, id))) => {
                let mut encoder =
                    device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
                self.renderer.render(&mut encoder, view);
                queue.submit([encoder.finish()]);
                painter.image(
                    *id,
                    rect,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    egui::Color32::WHITE,
                );
                self.render_failed = false;
                self.out_of_memory = false;
            }
            (Ok(()), None) => {}
            (Err(error), _) => {
                if matches!(error, RenderError::OutOfMemory) {
                    self.out_of_memory = true;
                }
                if !self.render_failed {
                    self.render_failed = true;
                    self.dialogs.push_back(Dialog::from_render_error(&error));
                }
            }
        }
    }

    /// Step 7: the first dialog of the queue.
    fn show_dialogs(&mut self, ctx: &egui::Context) {
        let Some(dialog) = self.dialogs.front() else {
            return;
        };
        let labels = &self.labels;
        let response = egui::Modal::new(egui::Id::unique(DIALOG_ID)).show(ctx, |ui| {
            ui.set_max_width(DIALOG_WIDTH);
            ui.heading(dialog.title());
            ui.label(dialog.message.as_str());
            ui.label(dialog.id_line());
            ui.button(labels.dialog_ok.as_str()).clicked()
        });
        if response.inner {
            self.dialogs.pop_front();
        }
    }
}

/// The 3-D view's texture of `size` pixels in [`VIEW_FORMAT`], and a view of it. Only the
/// texture is made inside an out-of-memory error scope, and the view only after the scope gave
/// no error: in wgpu-core 30 a texture whose allocation failed is invalid, and a view of it is
/// a validation error, which the scope does not catch and the default handler panics on.
fn view_texture(
    device: &wgpu::Device,
    size: (u32, u32),
) -> Result<(wgpu::Texture, wgpu::TextureView), RenderError> {
    let scope = device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: size.0,
            height: size.1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: VIEW_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    // wgpu 30's core backend returns a future that is already ready, which wgpu does not
    // document: it is polled once, without a runtime.
    let mut pop = std::pin::pin!(scope.pop());
    let error = match pop.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(error) => error,
        Poll::Pending => unreachable!(
            "wgpu 30's error scope returns a future that is ready; a wgpu update changed this"
        ),
    };
    if error.is_some() {
        return Err(RenderError::OutOfMemory);
    }
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    Ok((texture, view))
}

impl eframe::App for App {
    /// The part of a frame that draws nothing, which eframe also calls while the window is
    /// minimised or hidden, when a repaint is asked for (it then runs no
    /// [`ui`](eframe::App::ui)), so that a lost device and a finished load are handled at once.
    /// In this order:
    ///
    /// 1. **A lost device:** if `failed` is already set (a loss handled in an earlier pass),
    ///    `logic` returns at once. Otherwise, if the callback stored a message, step 1 takes it
    ///    out (`Option::take`) and sets `failed`, so that the message box shows once: eframe
    ///    runs `ui` after `logic` in the same pass, and one more pass before the window closes.
    ///    Then the system's message box ([`show_native`]) shows [`Dialog::device_lost`] with
    ///    the message, or, if the 3-D view's last error was an out of memory (`out_of_memory`),
    ///    that error's dialog instead, whose cause and fix are the true ones: wgpu-core 30 loses
    ///    the device after an out-of-memory upload, and the device-lost fix does not fit that
    ///    cause. The box's parent is the window, unless the window is minimised
    ///    (`viewport().minimized` is `Some(true)`): Windows hides the owned windows of a
    ///    minimised window, and the box would wait out of sight. Then the window closes
    ///    (`ViewportCommand::Close`), and nothing more is drawn with the renderer: egui cannot
    ///    draw a dialog on a lost device (the owner's decision of 2026-12-25). The dialogs
    ///    still in the queue are not shown.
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
        // 1. A lost device.
        if self.failed.load(Ordering::SeqCst) {
            return;
        }
        let lost = self
            .device_lost
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        if let Some(message) = lost {
            self.failed.store(true, Ordering::SeqCst);
            let dialog = if self.out_of_memory {
                Dialog::from_render_error(&RenderError::OutOfMemory)
            } else {
                Dialog::device_lost(&message)
            };
            let minimised = ctx.input(|input| input.viewport().minimized) == Some(true);
            show_native(&dialog, if minimised { None } else { Some(&*frame) });
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        // 2. The load.
        let Some(loader) = &mut self.loader else {
            return;
        };
        match loader.poll() {
            None => ctx.request_repaint(),
            Some(outcome) => {
                self.loader = None;
                match outcome {
                    Ok(viewer) => {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Title(text::window_title(
                            Some(viewer.path()),
                        )));
                        self.dialogs.extend(viewer.dialogs().iter().cloned());
                        self.viewer = Some(viewer);
                        self.uploaded = None;
                        self.render_failed = false;
                        self.out_of_memory = false;
                    }
                    Err(dialog) => self.dialogs.push_back(dialog),
                }
            }
        }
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
        if self.failed.load(Ordering::SeqCst) {
            return;
        }
        let ctx = ui.ctx().clone();
        self.show_menu(ui, frame);
        self.show_controls(ui);
        self.show_colour_bar(ui);
        egui::CentralPanel::default().show(ui, |ui| self.show_view(ui));
        self.show_dialogs(&ctx);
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

    #[test]
    #[ignore = "FS-284"]
    fn an_uncaptured_out_of_memory_is_kept_for_step_1() {
        let ctx = egui::Context::default();
        // A new context asks for its first frames; running them, ten at most, takes those
        // requests. Their font atlas goes to no GPU here.
        for _ in 0..10 {
            if !ctx.has_requested_repaint() {
                break;
            }
            ctx.run_ui(egui::RawInput::default(), |_| {})
                .textures_delta
                .clear();
        }
        assert!(!ctx.has_requested_repaint(), "no repaint is asked for yet");
        let out_of_memory = AtomicBool::new(false);
        uncaptured_error(
            wgpu::Error::OutOfMemory {
                source: Box::new(std::io::Error::other("no memory")),
            },
            &out_of_memory,
            &ctx,
        );
        assert!(out_of_memory.load(Ordering::SeqCst));
        assert!(
            ctx.has_requested_repaint(),
            "step 1 must run, also in a minimised window"
        );
    }

    #[test]
    #[ignore = "FS-284"]
    fn another_uncaptured_error_panics_with_its_text() {
        let ctx = egui::Context::default();
        let out_of_memory = AtomicBool::new(false);
        // wgpu writes each error of the chain on a line of its own, each line ending in a line
        // break, so the panic's text is compared whole: the error's `Debug` text would keep a
        // one-line description and pass a `contains`.
        for (error, description) in [
            (
                wgpu::Error::Validation {
                    source: Box::new(std::io::Error::other("a source")),
                    description: "In a set_pipeline command\n  Buffer with '' label is invalid\n"
                        .to_owned(),
                },
                "In a set_pipeline command\n  Buffer with '' label is invalid",
            ),
            (
                wgpu::Error::Internal {
                    source: Box::new(std::io::Error::other("a source")),
                    description: "the driver failed\n".to_owned(),
                },
                "the driver failed",
            ),
        ] {
            let payload = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                uncaptured_error(error, &out_of_memory, &ctx);
            }))
            .expect_err("an error other than an out of memory panics");
            let message = payload
                .downcast_ref::<String>()
                .expect("a formatted panic message");
            assert_eq!(
                message.trim_end(),
                format!("wgpu error: {description}"),
                "the panic's text is `wgpu error: ` and the error's text"
            );
        }
        assert!(!out_of_memory.load(Ordering::SeqCst));
    }

    #[test]
    #[ignore = "FS-284"]
    fn the_outcome_of_a_run_gives_the_dialog_to_show_and_whether_it_failed() {
        // The library's tests set no panic hook, so `take_location` gives `None` here;
        // `tests/run_outcome.rs` has the test with the hook.
        let failed = AtomicBool::new(false);
        let no_memory = AtomicBool::new(false);
        let cause = String::from("the event loop");
        let panicked = || Err(Some(Dialog::internal_error("the event loop stopped", None)));
        let error = || eframe::Error::AppCreation("no window".into());
        assert_eq!(
            run_outcome(|| panic!("{cause} stopped"), &failed, &no_memory),
            panicked()
        );
        assert_eq!(
            run_outcome(|| Err(error()), &failed, &no_memory),
            Err(Some(Dialog::start_failed(&error())))
        );
        assert_eq!(run_outcome(|| Ok(()), &failed, &no_memory), Ok(()));
        // Step 1 sets `failed` during the run, when it shows the box of a lost device or of an
        // uncaptured out of memory, so `failed` is read after `start` returns.
        assert_eq!(
            run_outcome(
                || {
                    failed.store(true, Ordering::SeqCst);
                    Ok(())
                },
                &failed,
                &no_memory
            ),
            Err(None)
        );
        // With `failed` set, a panic and eframe's error still give their dialogs.
        assert_eq!(
            run_outcome(|| panic!("{cause} stopped"), &failed, &no_memory),
            panicked()
        );
        assert_eq!(
            run_outcome(|| Err(error()), &failed, &no_memory),
            Err(Some(Dialog::start_failed(&error())))
        );
    }

    #[test]
    #[ignore = "FS-284"]
    fn a_panic_after_an_uncaptured_out_of_memory_gives_the_out_of_memory_box() {
        // egui-wgpu panics when it cannot make a staging buffer, and the handler panics at the
        // validation error of a view of a texture whose allocation failed: both after the
        // handler has set the flag, and before step 1 could show the box.
        let failed = AtomicBool::new(false);
        let no_memory = AtomicBool::new(false);
        assert_eq!(
            run_outcome(
                || {
                    no_memory.store(true, Ordering::SeqCst);
                    panic!("Failed to create staging buffer for index data")
                },
                &failed,
                &no_memory
            ),
            Err(Some(Dialog::from_render_error(&RenderError::OutOfMemory)))
        );
    }

    #[test]
    #[ignore = "FS-284"]
    fn step_1_shows_the_out_of_memory_box_whenever_an_out_of_memory_came() {
        let out_of_memory = Some(Dialog::from_render_error(&RenderError::OutOfMemory));
        let lost = || Some("the driver was reset".to_owned());
        // No loss: the 3-D view's own out of memory has shown its dialog already.
        assert_eq!(lost_device_dialog(None, false, false), None);
        assert_eq!(lost_device_dialog(None, false, true), None);
        assert_eq!(
            lost_device_dialog(lost(), false, false),
            Some(Dialog::device_lost("the driver was reset"))
        );
        assert_eq!(lost_device_dialog(lost(), false, true), out_of_memory);
        // wgpu-core 30 loses the device at the out of memory and calls the callback before the
        // handler: both are set, and the out of memory is the cause.
        assert_eq!(lost_device_dialog(lost(), true, false), out_of_memory);
        // An out of memory that lost no device (a new buffer or texture) counts as a loss.
        assert_eq!(lost_device_dialog(None, true, false), out_of_memory);
    }
}
