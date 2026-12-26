---
id: FS-113
title: 'App v0: a results viewer with the thinning fringe and animation'
status: Done
assignee:
  - '@implementer-a'
created_date: '2026-12-13T18:08:21Z'
updated_date: '2026-12-26T18:59:47Z'
labels:
  - tier-b
  - lane-results
milestone: m-1
dependencies:
  - FS-109
  - FS-111
ordinal: 113000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The first version of `formsim-app`, the eframe desktop app, as a results viewer: it opens a results file through `formsim-api`, shows the formed blank with the thinning fringe in % and the tools (their meshes and positions from the results file, FS-102) through FS-109's renderer, with a colour bar, a state slider and an animation, and refuses bad files with dialogs that give the cause and the fix. It is the "shown in the viewer" of M1's milestone; the setup UI comes in M5. This task was split from the plan's FS-109, which held both the renderer and the app. The scaffold (#39, merged as e6b4ce7) holds the library and its modules, the signatures, doc comments that settle every open point, the app section of the string table, the dependencies, the test files, and 41 tests, 39 of them ignored; the work is the function bodies.

**Requirements:** R-RES-01 (animation over the states), R-RES-03 (thinning in %), R-UX-01 (dialogs with cause and fix), R-UX-03 (units shown), R-UX-04 (every UI string in the facade's string table).

**Owned paths:** the function bodies of `crates/formsim-app/src/` (`app.rs`, `dialog.rs`, `loader.rs`, `scene.rs`, `text.rs` and `viewer.rs`, with the private `Loader::spawn` and `dialog::own_error`); `lib.rs` and `main.rs` are complete, and so are `text` and `fix`. Private fields and helpers may be added. The doc comments stay as they are, apart from the three changes that round 5 of #39 left to this task (Interface, below). Remove the scaffold's `expect(dead_code, reason = "scaffold for FS-113")` attributes with the `todo!()`s: `tests/sources.rs` fails while any is left. The app section of `formsim-api`'s string table is complete in the scaffold, 39 entries; changing an entry's text is a contract change (ADR-0011), so ask before you change one. `crates/formsim-app/tests/` may gain tests, but the scaffold's tests are only un-ignored, never changed. Shared files (implementer.md's hard rules): one CHANGELOG line. The scaffold added eframe 0.38.1, rfd 0.18 and the dev-dependency formsim-results, and cargo-deny accepts them; add no other dependency.

**Contracts:** none of its own; it uses `formsim-api` v0 (ADR-0011) as published. The scaffold's entries in the string table's app section were a compatible change under ADR-0011.

**Theory:** ARCHITECTURE.md: "Components" (the app depends on api and render only), "Threads and determinism" (the UI thread never blocks: results load on a background thread), "Error handling" (diagnostics as dialogs); ADR-0002; ADR-0005 (thinning as a derived variable; the nodal value is the area-weighted mean).

**Interface:** the merged scaffold. Its doc comments settle the numbers and labels, each dialog's entry and values, what makes a state drawable, the ranges and the box, stepping and the animation, the camera, the loader, and the glue's seven steps; follow them.

```rust
// text.rs: text, fix and take_used are implemented
pub fn text(entry: &'static Entry, args: &[Arg<'_>]) -> String;
pub fn fix(entry: &'static Entry, args: &[Arg<'_>]) -> String;
pub fn short(value: f64) -> String;
pub fn window_title(file: Option<&Path>) -> String;
pub fn opening(file: &Path) -> String;
pub fn state_label(index: usize, count: usize) -> String;
pub fn time_label(time: f64) -> String;
pub struct Labels { pub menu_file: String, pub menu_open: String, pub file_dialog_results: String, pub view_empty: String, pub view_not_drawn: String, pub view_fit: String, pub play: String, pub pause: String, pub previous: String, pub next: String, pub wrap: String, pub range: String, pub range_per_state: String, pub range_global: String, pub dialog_ok: String }
impl Default for Labels;

// dialog.rs
pub struct Dialog { pub id: &'static str, pub severity: Severity, pub message: String }
impl Dialog {
    pub fn from_diagnostic(diagnostic: &Diagnostic) -> Dialog;
    pub fn from_render_error(error: &RenderError) -> Dialog;
    pub fn device_lost(reason: &str) -> Dialog;
    pub fn start_failed(error: &dyn fmt::Display) -> Dialog;
    pub fn not_finite(bad: usize, count: usize, first: usize, time: f64) -> Dialog;
    pub fn no_states(file: &Path) -> Dialog;
    pub fn no_nodes(file: &Path) -> Dialog;
    pub fn thread_failed(file: &Path, error: &io::Error) -> Dialog;
    pub fn title(&self) -> String;
    pub fn id_line(&self) -> String;
}
fn own_error(entry: &'static Entry, args: &[Arg<'_>]) -> Dialog;

// scene.rs
pub struct Scene { pub shell: ShellMesh, pub tools: Vec<ToolMesh> }
pub struct StateSummary { pub time: f64, pub range: Option<(f32, f32)>, pub bounds: Option<([f32; 3], [f32; 3])> }
pub fn summarise(state: &StateView<'_>) -> StateSummary;
pub fn scene(state: &StateView<'_>) -> Scene;
pub fn shell_mesh(state: &StateView<'_>) -> ShellMesh;
pub fn tool_meshes(state: &StateView<'_>) -> Vec<ToolMesh>;
pub fn bounds(shell: &ShellMesh, tools: &[ToolMesh]) -> Option<([f32; 3], [f32; 3])>;

// viewer.rs
pub const PLAY_RATE: f64 = 10.0;
pub const FIT_DIRECTION: [f32; 3] = [1.0, 1.0, -1.0];
pub const ZOOM_LIMIT: f32 = 1000.0;
pub const ORBIT_RATE: f32 = 0.01;
pub enum AtEnd { Stop, Wrap }                  // Stop by default
pub enum RangeMode { PerState, Global }        // Global by default
pub struct ColourBar { pub title: String, pub min: String, pub max: String, pub range: (f32, f32) }
impl ColourBar { pub fn new(range: (f32, f32)) -> ColourBar; }
pub fn percent_label(value: f32) -> String;
pub struct Viewer { /* private */ }
impl Viewer {
    pub fn open(path: &Path) -> Result<Viewer, Dialog>;
    pub fn path(&self) -> &Path;
    pub fn n_states(&self) -> usize;
    pub fn states(&self) -> &[StateSummary];
    pub fn global_range(&self) -> Option<(f32, f32)>;
    pub fn bounds(&self) -> Option<([f32; 3], [f32; 3])>;
    pub fn dialogs(&self) -> &[Dialog];
    pub fn scene(&self, index: usize) -> Option<Scene>;
    pub fn current(&self) -> usize;
    pub fn set_current(&mut self, index: usize);
    pub fn step(&mut self, delta: isize);
    pub fn is_playing(&self) -> bool;
    pub fn play(&mut self);
    pub fn pause(&mut self);
    pub fn at_end(&self) -> AtEnd;
    pub fn set_at_end(&mut self, at_end: AtEnd);
    pub fn advance(&mut self, dt: f64);
    pub fn range_mode(&self) -> RangeMode;
    pub fn set_range_mode(&mut self, mode: RangeMode);
    pub fn range(&self) -> Option<(f32, f32)>;
    pub fn colour_bar(&self) -> Option<ColourBar>;
    pub fn state_label(&self) -> String;
    pub fn time_label(&self) -> String;
    pub fn camera(&self) -> Option<Camera>;
    pub fn fit(&mut self, size: (u32, u32));
    pub fn orbit(&mut self, dx: f32, dy: f32);
    pub fn pan(&mut self, dx: f32, dy: f32, size: (u32, u32));
    pub fn zoom(&mut self, factor: f32);
}

// loader.rs
pub type Loaded = Result<Viewer, Dialog>;
pub const THREAD_NAME: &str = "formsim-load";
pub struct Loader { /* private */ }
impl Loader {
    pub fn start(path: PathBuf) -> Loader;
    fn spawn(path: PathBuf, job: impl FnOnce() -> Loaded + Send + 'static) -> Loader;
    pub fn path(&self) -> &Path;
    pub fn label(&self) -> String;
    pub fn poll(&mut self) -> Option<Loaded>;
}

// app.rs
pub const WINDOW_SIZE: [f32; 2] = [1280.0, 800.0];
pub const VIEW_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
pub const VIEW_BACKGROUND: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
pub const VIEW_EDGES: bool = true;
pub const MAX_FRAME_TIME: f64 = 0.1;
pub fn file_argument(args: impl IntoIterator<Item = OsString>) -> Option<PathBuf>;
pub fn native_description(dialog: &Dialog) -> String;
pub fn show_native(dialog: &Dialog, parent: Option<&eframe::Frame>);
pub fn run(args: impl IntoIterator<Item = OsString>) -> ExitCode;
pub struct App { /* private */ }
impl App { pub fn new(ctx: &egui::Context, render_state: egui_wgpu::RenderState, file: Option<PathBuf>, failed: Arc<AtomicBool>) -> App; }
impl eframe::App for App { fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame); fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame); }
```

- `formsim-app [results file]`; File → Open through rfd's file dialog (ADR-0003), with the window as its parent.
- The view model (`Viewer`) holds everything the tests drive without a window; `app.rs` is the glue, which no test reaches: its seven steps (`logic`: a lost device, the load; `ui`: the menu, the animation, the camera's input, the 3-D view, the dialogs) are checked by hand, by the owner in the M1 demo (criterion 6).
- The 3-D view through FS-109's `Renderer` on eframe's wgpu device, in `VIEW_FORMAT`; the view's texture alone (`create_texture`) is made inside an out-of-memory error scope, and nothing is made from it unless the scope gives no error.
- Loading on a worker thread named `THREAD_NAME`, with a progress note; a failure becomes a dialog. A lost device shows rfd's message box once, with the window as parent unless the window is minimised, then closes the window (the owner's decision of 2026-12-25); `App::new` polls the device once after it sets the device-lost callback, so that a loss before then is reported too.
- On Windows the app stays a console program in version 0, as `run`'s doc says; whether to hide the console window is the owner's question in FS-284.
- Round 5 of #39 approved the scaffold with three doc changes left to this task, which its pull request makes in `src/`:
  1. `App::new`'s doc, the poll's bullet: after "whose result is ignored", say that with `PollType::Poll` wgpu 30 returns no `Err`; that the poll reports such a loss to the callback as `Destroyed` with an empty message (`maintain`, once the queue is empty); and that on Vulkan, where the fence query can fail on a lost device, `lose` reports the loss with wgpu's message and then `poll` panics (`handle_error_fatal`, "Error in Device::poll"): the app then ends with that panic's message on the console and no box, as it does for a loss that the poll is the first to see: rare, and accepted (FS-284 has the fix).
  2. Step 1 of `logic`'s doc: reflow its lines together, from "1. **A lost device:**" to "are not shown.".
  3. `Loader`'s doc: "which after a close ends at the latest with the process".

**Pitfalls:**
- Never block the UI thread: opening a large file, or a file on a slow drive, happens on a worker thread, and the UI polls for the result.
- Strings: none in the app's code; every label and message comes from the string table by ID.
- A truncated results file (a crashed run) opens with the states it has, and the app says so (R-EXP-03), instead of refusing it.
- No test can catch five mistakes, so the review reads them by eye: `App::new` polls the device once after it sets the device-lost callback, and the callback does not set `failed`; `Loader::start` goes through `spawn` (a `start` that opens the file on the calling thread passes every test, a mutation survivor of the scaffold); the worker ignores a failed send of its outcome (one that panics passes every test, the other survivor); `logic`'s step 1 takes the device-lost message out and sets `failed` before the message box, and `ui` then draws nothing; and step 2 makes `uploaded` `None` and `render_failed` and `out_of_memory` false when a new viewer arrives, even at the same state index.

**Out of scope:** the setup UI, the mesh preview and the run manager (FS-502 to FS-505); other fringes, probing, curves and the checks panel (FS-401 to FS-406); exports (FS-407); reopening the window after a lost device, `Renderer::set_state`, fonts beyond egui's defaults, panics in a message box and copying a message ID (FS-281 to FS-286).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The view model opens the scaffold's test results file on a background thread and reports the number of states, the time of each, the thinning range of each state and of all states, and each tool's mesh and its position at each state
- [x] #2 Stepping, playing and pausing move the current state within 0 to n - 1, and the animation wraps or stops as the user chose
- [x] #3 The colour bar shows the range's minimum and maximum thinning in % with the unit, and switching between per-state and global range changes them as expected
- [x] #4 A missing file, a file that is not a results file and a file of an unknown version each give a dialog with a message ID, cause and fix from the string table; a truncated file opens with its complete states and a note that the run did not finish
- [x] #5 Every string the app shows comes from the string table, its app section or, for diagnostics, the API section: a test checks that every ID in the app section is used by formsim-app, and the app's sources contain no user-facing string literal (checked in review)
- [x] #6 The app starts and shows a results file passed on the command line (checked by the owner in the M1 demo, FS-110)
- [x] #7 A state with a node position or a value that is not finite (NaN or infinite) is not drawn: the app shows a dialog with a message ID, the cause (the run diverged, or the results file is damaged) and the fix (run the simulation again, and report it as a bug if it happens again), from the string table; a test has a state with a NaN value and one with an infinite position (the owner's decision of 2026-12-24)
- [x] #8 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance tests pass, with the evidence in the pull request
- [x] #2 cargo xtask check is green
- [x] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [x] #4 Public items documented; the theory chapter updated if a formula changed
- [x] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [x] #6 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
- [x] #7 Student-facing errors are dialogs with cause and fix; UI strings are in the string table
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-23 · Opus 5.5 (orchestrator) · From FS-102 (#18, merged as ad9c8d4; ADR-0010 accepted): compute derived variables with StateView::mesh (the state's own epoch). Show a note that the run did not finish when Results::end() is FileEnd::Cut, that the file is damaged when it is FileEnd::Damaged (its run may have finished), and that the file was changed after FormSim closed it when it is Closed with ignored_bytes() > 0. The content errors of Results::open(path) name no file: add the path to the message.

2026-12-24 · Opus 5.5 (orchestrator) · Owner decision: the viewer refuses a state whose positions or values are not finite (criterion 7), rather than colouring such values: they mean a bug or a damaged file, since the solver stops on a non-finite acceleration. The renderer keeps its documented rule for NaN, which the app then never reaches. FS-109's review has more points for this task; they are added when FS-109's scaffold merges.

2026-12-24 · Opus 5.5 (orchestrator) · From FS-109's scaffold (#23, merged as bd42de1) and its review, for this task's scaffold:
- Renderer::set_shell, set_tools and prepare return Result<(), RenderError>. Show TooLarge, OutOfMemory and InvalidSize as dialogs with message IDs; after an error the previous scene stays, and render panics until a prepare succeeds.
- egui-wgpu 0.38's register_native_texture requires Rgba8Unorm, so the app gives Renderer::new that format: the renderer's non-sRGB path, which its tests cover.
- Guard against a viewport with a side of 0, and against an empty scene, whose bounds are infinite, before Camera::fit and prepare: both panic.
- Draw with eframe's one device, which is safe on WARP. Export images through Renderer on that device too, not through render_to_image, whose lock covers only its own devices.
- Keep zoom within a finite range: zoom can drive the distance to 0 or to infinity after about a thousand wheel steps, and the view then stays blank (here or in FS-401).
- For animation, set_shell uploads the topology again for every state; a set_state(positions, values) that writes into the existing buffers can come here or in FS-401.

2026-12-24 · Opus 5.5 (orchestrator) · From FS-263 (#27, merged as be7aca5): the app maps RenderError to message IDs with a match that has no wildcard arm (ARCHITECTURE.md, Error handling); enable clippy's wildcard_enum_match_arm and match_wildcard_for_single_variants in the app crate to enforce it.

2026-12-24 · Opus 5.5 (orchestrator) · From FS-109 (#29, merged as fd0e5c1) and its review: queue.write_buffer allocates a staging buffer, and in wgpu-core 30.0.2 a failure there loses the device. So an OutOfMemory from set_shell or set_tools keeps the old scene, but the shared device no longer draws. Install Device::set_device_lost_callback, recreate the device and the renderer when it fires, and tell the user; the doc comments of set_shell and set_tools should mention it. Open for the owner: whether RenderError::NoAdapter and OutOfMemory keep wgpu's cause in a reason field, as NoDevice and Readback do (a change to formsim-render's public type; today the cause is dropped).

2026-12-25 · Opus 5.5 (orchestrator) · From FS-111 (#36, merged as 8505258; ADR-0011 accepted): the app renders the entries of its own string-table section with Entry::render and Entry::render_fix and shows them with their id; Diagnostic's constructors stay inside formsim-api (ADR-0011); its own tests record the IDs it uses and check that every entry of its section is used. The progress callback must be Send and runs on a pool thread: pass progress to the UI through a channel. Results::open and nodal_thinning_percent give the fringe's values; Results::note() warns about an unfinished or damaged file.

2026-12-25 · Opus 5.5 (orchestrator) · Owner decision on the open point above: no change in M1. RenderError::NoAdapter and OutOfMemory get no reason field, so formsim-render's public type stays as FS-109 made it; the app's dialogs give each variant's own cause and fix.

2026-12-25 · Opus 5.5 (orchestrator) · Scaffold started on task/FS-113-scaffold (60b5fff, pushed, no pull request): eframe 0.38.1, whose wgpu 30 is the renderer's, without its default features but with accesskit, default_fonts, wayland, wgpu and x11; rfd 0.18; formsim-app's Cargo.toml with eframe, formsim-api, formsim-render and rfd; Cargo.lock fetched, 244 new packages · nothing built or checked yet: cargo deny has not seen the new crates · next, the scaffold as drafted: (1) a library target beside the binary, so that the tests drive the view model without a window, with clippy's wildcard_enum_match_arm and match_wildcard_for_single_variants; (2) modules: text (renders the app's entries and records their IDs; the test that every app entry is used is a unit test of the library, since integration tests do not see cfg(test)); dialog (from a Diagnostic, from each RenderError by a match without a wildcard arm, device lost, a state that is not finite); viewer, the view model (per state its time and thinning range, the range over the states that can be drawn, the tools' meshes and positions per state, the current state within 0 to n - 1, play and pause at a fixed number of states per second, wrap or stop at the end, a per-state or global range, the colour bar's minimum and maximum in % with the unit, the camera with fit, orbit, pan and a zoom kept within a finite range, the file's note from Results::note); loader (Results::open on a worker thread, polled through a channel); scene (a state to a ShellMesh with nodal_thinning_percent per node, and ToolMeshes at the state's tool positions); the eframe glue (Renderer::new with Rgba8Unorm for register_native_texture, guards for a viewport side of 0 and an empty scene before Camera::fit and prepare, rfd's file dialog); (3) test files: a missing file, a file that is not a results file, an unknown version, a cut file, a state with a NaN thickness and one with an infinite position; (4) rebase onto main after FS-108 merges, since Cargo.toml and Cargo.lock conflict · open: (a) the test files: formsim-results' ResultsWriter as a dev-dependency (check that it writes NaN and infinities, and whether a dev-dependency fits R-API-01), or a writer in the tests from docs/formats/results.md; (b) device loss: eframe cannot recreate its device, and an egui dialog would draw on the lost device, so the app may show rfd's native message with the cause and the fix, then close: a choice to put to the owner · git switch task/FS-113-scaffold; cargo build -p formsim-app; cargo xtask check -q

2026-12-25 · Opus 5.5 (orchestrator) · Owner decisions on the two open points of the scaffold's note: (a) the tests write their results files with formsim-results' ResultsWriter, as a dev-dependency of formsim-app only; the compiler keeps it out of the app's own code, which reads results only through formsim-api (R-API-01). The writer takes NaN and infinities; a file of another version is a valid file with the u32 at offset 12 changed; a cut file is a writer dropped without finish(). (b) When the graphics device is lost, the app shows rfd's native message box (it needs no GPU) with a message ID, the cause and the fix from the string table, then closes its window. Reopening the window in the process with a new device (eframe's run_native can run again on the same thread) is a follow-up for when the app holds more state (M5).

2026-12-25 · Opus 5.5 (orchestrator) · Scaffold in review: #39 (task/FS-113-scaffold at 072dbe2, main merged in as 0ff1ba0), cargo xtask check -q passed; 38 tests, 36 ignored (all fail on the scaffold), 2 run now (the Send check and tests/fonts.rs); the reference passes all 38; 91 mutations, 89 killed, 2 equivalent survivors (#39's body). A reviewer agent was running round 1 when the session ended · added during the session: app.load.no_nodes (a blank without nodes is refused), app.view.empty without U+2192, which egui's default fonts lack · follow-ups to file as tasks after the merge: (1) reopen the window with a new device after a lost device (M5); (2) Renderer::set_state(positions, values) into the existing buffers, for the animation (M4); (3) fonts for the project diagnostics in M5: U+0304 (ε̄p) and U+207F are not in egui's default fonts, so a font file (licence, owner) or other texts (contract); (4) for FS-407: image exports through Renderer on eframe's device, not render_to_image.

2026-12-25 · Opus 5.5 (orchestrator) · Scaffold in review: #39 (task/FS-113-scaffold at fb9960f, pushed). Round 1: changes requested (a new viewer's stale scene, an element range not told from the nodal range, one kind of non-finite value per array); fixed in f3d8819 to a006ec3, with the uneven test file, the not-finite file of 15 states, the dialog app.state.not_finite_one (app section: 39 entries) and the glue's steps 1 and 2 in eframe's logic. Round 2 approved a006ec3, with 11 Should fix points; they are fixed in fb9960f (docs of the glue and the loader, two string-table wordings, the not-finite file of 18 states, the uneven file away from the origin and below 0 in state 0, the one-state dialog's number and time), which is pushed but not yet announced on #39 · checked on fb9960f: cargo xtask check -q passes; all 41 tests pass on the reference · not yet: on the scaffold, that all 39 ignored tests fail; the mutation run with round 2's mutations Q1 to Q13; #39's body (18 states, "16 of the 18", the uneven file's numbers, the table) and a reply to round 2; then round 3 of the review, on the change since a006ec3 · at Ready: the description drafted in the orchestrator's worktree (interface = the pub signatures; owned paths = the function bodies; the app section complete, 39 entries; pitfalls: Loader::start through spawn, logic's step 2 resets) · follow-ups to file after the merge: reopen the window after a lost device (M5); Renderer::set_state (M4); fonts for the project diagnostics (owner); panics in a message box and the Windows console window (owner); the viewer's memory map, a lasting note and a node of no element (M4); copying a message ID, eframe's clipboard feature (owner); for FS-407: image exports through Renderer on eframe's device.

2026-12-25 · Opus 5.5 (orchestrator) · The scaffold (#39) merged as e6b4ce7 after five review rounds (rounds 3 to 5 approved); the description now gives its interface. Round 5's three doc changes in src/ are this task's (Interface). Follow-ups filed: FS-281 (reopen after a lost device), FS-282 (Renderer::set_state), FS-283 (fonts, needs-owner), FS-284 (panics in a message box and the console window, needs-owner), FS-285 (the viewer's reads, a lasting note, nodes of no element), FS-286 (copying a message ID, needs-owner). The owner's question on the Windows console window is in FS-284.

2026-12-25 · Opus 5.5 (orchestrator) · Claimed. Branch: task/FS-113-results-viewer. Agent: implementer-b.

2026-12-25 · Sonnet 5.5 · Function bodies of formsim-app: `text` (short, titles, labels), `dialog` (every constructor through `own_error`, `from_render_error` as a match with no wildcard arm), `scene` (`summarise` checks every value of the state and of its scene for finiteness, then takes range and box from the scene), `viewer` (open, stepping, animation by `floor` of the part advanced with u128 arithmetic for wrap and for absurd frame times, ranges cached at open, camera and zoom clamped to the fit distance by ZOOM_LIMIT), `loader` (`start` goes through `spawn`; a failed thread start is an outcome; the worker ignores a failed send; a worker panic is resumed on `poll`), and `app` (menu with rfd's file dialog parented to the window, controls, colour bar, the 3-D view with texture in an out-of-memory error scope polled once with `Waker::noop()`, modal dialogs, lost-device handling in `logic`) · all 41 scaffold tests pass and cargo xtask check is green; the glue (`run`, `App`, `show_native`) is reached by no test, and was run only as a smoke test (no crash, nothing on stderr), the window itself not looked at: criterion 6 is the owner's check in FS-110 · follow-up: none beyond FS-281 to FS-286, which the task lists; one note for the review: a `Fit` click and the camera use the view's size in pixels of the frame in which the view draws, so a fit before the first frame is a fit at the first drawn size · open questions: none · `cargo test -p formsim-app`; `cargo run -p formsim-app -- <results file>`

2026-12-25 · Opus 5.5 (orchestrator) · Escalated to tier A after two consecutive "changes requested" verdicts on tier B's work (#41: round 1 on e9e2fed, round 2 on f3e7843). Round 2 found round 1's findings all fixed; its one Must fix is in a test that round added (edges.rs: the Stop test from state 1), with a Should fix on a loader test's comment. Branch task/FS-113-results-viewer freed at f3e7843 (clean, pushed). Agent: implementer-a.

2026-12-26 · Opus 5.5 (orchestrator) · Review rounds 2 and 3 of #41 (tier A, implementer-a, from round 2): round 2 on f3e7843 found round 1's 2 Must fix and 6 Should fix points fixed and requested one change in a new test (the Stop test from state 1) and a test comment; fixed in 5560814, approved in round 3. The 8 new tests each fail the wrong body they were written for (the reviewer's mutation runs). Still by eye: a start that opens the file first and then spawns (round 2). Criterion 6 is not ticked: the owner checks it in FS-110's demo.

2026-12-26 · Opus 5.5 (orchestrator) · Criterion 6 checked by the owner in the M1 demo (FS-110, step 4): the app opened the full dome's results passed on the command line, titled `forming.fsres – FormSim`, with no dialog, and all seven viewer items of docs/validation/m1-demo.md held.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged as 6f9398e (#41). The results viewer: the thinning fringe, colour bar, state slider and animation, with dialogs for bad files and non-finite states; approved in review round 3 after tier A took over from tier B. Criterion 6 (the app shows a file from the command line) is the owner's check in FS-110's demo. Follow-up: FS-289.
<!-- SECTION:FINAL_SUMMARY:END -->
