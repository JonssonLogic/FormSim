---
id: FS-284
title: 'App: panics shown in a message box, and the Windows console window'
status: Ready
assignee: []
created_date: '2026-12-25T19:53:38Z'
updated_date: '2027-01-02T17:38:32Z'
labels:
  - lane-results
  - tier-b
milestone: m-5
dependencies:
  - FS-113
ordinal: 284000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From FS-113's scaffold review (#39, rounds 1 to 5). A panic in formsim-app, such as the loader's resumed panic of its worker or an assertion in the renderer, closes the window, and its message goes only to stderr. This task shows it in the system's message box with an internal-error entry of the app section, its cause and its fix, as every other problem gets (R-UX-01). winit 0.30 on Windows resumes a panic of the app's code after its event loop (`panic::resume_unwind`), and eframe 0.38 does not catch it, so `catch_unwind` around eframe's run catches it; a panic of the loader's job too, which `Loader::poll` resumes on the UI thread.

One kind of panic has a better place than the internal-error box: an out-of-memory error outside every error scope goes to wgpu's default error handler, which panics before step 1 of `App::logic` can show the out-of-memory box. Such errors can come from formsim-render's `write_uniforms` (it runs after the scopes of `set_shell` and `prepare`), the view's `create_view` after its scope and the renderer's depth view, the submit, and egui-wgpu's own uploads. A handler set with `Device::on_uncaptured_error` in `App::new` passes an `OutOfMemory` to step 1 and keeps the panic for the other errors (round 3 of #39). Its flag also goes to `run_outcome`: egui-wgpu panics by itself when it cannot make a staging buffer, and a view of a new texture whose allocation failed gives a validation error, on which the handler panics, both before step 1 can run; a panic while the flag is set therefore shows the out-of-memory box too (round 1 of #50). A second case (round 5 of #39): on Vulkan, when the device is lost before `App::new` and the poll there finds it through a failed fence query, wgpu 30's `Device::poll` panics ("Error in Device::poll") after the device-lost callback stored its message; `catch_unwind` around that one poll lets step 1 show the box.

**Decided by the owner on 2026-12-26:** this task hides the console in release builds, `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` in `main.rs`, in the same pull request as the panics in a message box, so that no build loses a panic's message. Debug builds keep the console. Apart from panics the app writes nothing to the console, so a release build started from a terminal loses no output.

**Decided by the owner on 2026-12-27:** the box gives the panic's message and its location (`file:line:column`), and the fix "report it as a bug in FormSim, with this message".

The scaffold (#50) holds the three entries, `Dialog::internal_error`, the module `panics` (`install_hook`, `take_location`, `message`), `app::uncaptured_error`, `app::run_outcome` and the private `lost_device_dialog` (step 1's choice of dialog), with `todo!()` bodies, and eleven ignored tests. The tests that install the panic hook, and the one whose wrong implementation aborts the process, each have a test binary of their own.

**Requirements:** R-UX-01.

**Owned paths:** `crates/formsim-app/src/app.rs` (`run` and its doc, `run_outcome`, `uncaptured_error`, `lost_device_dialog` and its scaffold mark, `App`'s fields and their docs, `App::new` and its doc, step 1 of `logic` and its doc, and the `#[ignore = "FS-284"]` of its tests); `crates/formsim-app/src/main.rs` (only the attribute); `crates/formsim-app/src/dialog.rs` (`internal_error`, and the `#[ignore = "FS-284"]` of its test); `crates/formsim-app/src/panics.rs`; `crates/formsim-app/src/lib.rs` (only the scaffold's stand-in in `every_entry_of_the_app_section_is_used`); `crates/formsim-app/tests/sources.rs` (only `OPEN_SCAFFOLDS`); `crates/formsim-app/tests/console.rs`, `tests/panic_hook.rs`, `tests/run_outcome.rs` and `tests/uncaptured_unwind.rs` (only their `#[ignore]`); `CHANGELOG.md`. The three entries are done in the scaffold; change them only with the owner.

**Contracts:** none changed; the three new string-table entries are compatible (ADR-0011).

**Interface:** the scaffold:

```rust
// crates/formsim-api/src/strings/app.rs, done:
INTERNAL_PANIC = "app.internal.panic",
    "FormSim stopped at an internal error: {message} ({location})",
    fix: "report it as a bug in FormSim, with this message";
INTERNAL_PANIC_NO_LOCATION = "app.internal.panic.no_location",
    "FormSim stopped at an internal error: {message}",
    fix: "report it as a bug in FormSim, with this message";
INTERNAL_PANIC_NO_MESSAGE = "app.internal.panic.no_message", "a panic without a message";

// crates/formsim-app/src/dialog.rs, todo!():
pub fn internal_error(message: &str, location: Option<&str>) -> Dialog;

// crates/formsim-app/src/panics.rs, todo!():
pub fn install_hook();
pub fn take_location() -> Option<String>;
pub fn message(payload: &(dyn Any + Send)) -> String;

// crates/formsim-app/src/app.rs, todo!():
pub fn uncaptured_error(error: wgpu::Error, uncaptured_out_of_memory: &AtomicBool, ctx: &egui::Context);
pub fn run_outcome(
    start: impl FnOnce() -> Result<(), eframe::Error>,
    failed: &AtomicBool,
    uncaptured_out_of_memory: &AtomicBool,
) -> Result<(), Option<Dialog>>;
fn lost_device_dialog(lost: Option<String>, uncaptured_out_of_memory: bool, out_of_memory: bool) -> Option<Dialog>;

// #[ignore = "FS-284"]; remove the attributes and change nothing else in them:
// dialog.rs: a_panic_gives_its_message_location_and_fix
// panics.rs: the_message_is_the_payloads_text_or_a_text_for_another_payload
// app.rs: an_uncaptured_out_of_memory_is_kept_for_step_1,
//         another_uncaptured_error_panics_with_its_text,
//         the_outcome_of_a_run_gives_the_dialog_to_show_and_whether_it_failed,
//         a_panic_after_an_uncaptured_out_of_memory_gives_the_out_of_memory_box,
//         step_1_shows_the_out_of_memory_box_whenever_an_out_of_memory_came
// tests/panic_hook.rs: the_hook_records_the_location_and_calls_the_hook_set_before_it
// tests/run_outcome.rs: a_panic_out_of_the_event_loop_gives_its_message_and_location
// tests/uncaptured_unwind.rs: an_uncaptured_error_during_an_unwind_does_not_panic_again
// tests/console.rs: a_release_build_has_no_console_window
```

**The work, in order:**

1. The bodies of `Dialog::internal_error`, `panics::install_hook`, `panics::take_location` and `panics::message`, as their doc comments say. The hook keeps the location in one slot for the whole process (a `static` `Mutex<Option<String>>`), not one per thread, and each panic replaces the location in it.
2. The bodies of `uncaptured_error`, `run_outcome` and `lost_device_dialog`, as their doc comments say.
3. `run`: call `panics::install_hook()` before eframe starts; make `uncaptured_out_of_memory`, an `Arc<AtomicBool>`, beside `failed`, and pass a clone of each to `App::new`; pass eframe's `run_native` to `run_outcome` as `start`, with `failed` and `uncaptured_out_of_memory`; show the dialog it gives with `show_native`, without a parent, and return failure for every `Err`. In `run`'s doc, the last paragraph (the console program of version 0 and its follow-up) gives way to the new behaviour: a release build has no console (the owner's decision of 2026-12-26), and a panic shows in the system's message box with its message and location (2026-12-27); the paragraph on eframe's error names `run_outcome`.
4. `App::new`: a parameter `uncaptured_out_of_memory: Arc<AtomicBool>` after `failed`, kept in a field of the same name. First, before `Renderer::new`, which makes its buffers and pipelines outside any error scope, the handler: `render_state.device.on_uncaptured_error(Arc::new(move |error| uncaptured_error(error, &flag, &ctx)))`. Then the device-lost callback, as now, and the poll inside `std::panic::catch_unwind(AssertUnwindSafe(...))`. After a caught panic, if the callback stored a message, the panic is kept (step 1 shows the device-lost box): call `panics::take_location()` then, so that no stale location stays in the slot. If it stored no message, resume the panic (`std::panic::resume_unwind`) without taking the location, since only a panic after a loss is expected there: `resume_unwind` runs no hook, so `run_outcome` names the location only if it is still in the slot (#50's round 2). In `App::new`'s doc, a bullet for the handler, and the Vulkan passage, from "On Vulkan" to "(FS-284 has the fix);", becomes: "On Vulkan, where the fence query can fail on a lost device, `lose` reports the loss with wgpu's message and then `poll` panics (`handle_error_fatal`, "Error in Device::poll"); `App::new` catches that panic, and step 1 shows the box. A panic of the poll without a stored message is resumed;". The field docs: the new field is set by the handler, taken by step 1 with `swap(false)`, and read by `run_outcome` after a panic; `failed` is set by step 1 for a lost device or an uncaptured out of memory; `out_of_memory` stays the 3-D view's own flag.
5. Step 1 of `logic`: if `failed` is set, return as now. Otherwise take the flag with `swap(false)` and the device-lost message with `Option::take`, both before anything decides, and call `lost_device_dialog(message, flag, self.out_of_memory)`. A dialog means a loss: `failed` is set, the dialog shows in the system's message box (with the window as its parent unless it is minimised, as now), and the window closes. Step 1's doc says so, and why the out of memory wins when both are set: wgpu-core 30 loses the device at an out of memory in a staging buffer, a texture view or the submit, and calls the device-lost callback before the error reaches the handler.
6. `main.rs`: `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` on a line of its own, after the module's doc comment.
7. `every_entry_of_the_app_section_is_used` in `lib.rs`: replace the scaffold's stand-in (marked `scaffold for FS-284` in its comment and its code) with `Dialog::internal_error` with a location and without one in the second loop, and `crate::panics::message` of a payload that is not a text, such as `&42_u32`.
8. `CHANGELOG.md`, under "Unreleased": under "### Added", a panic in formsim-app shows the system's message box with its message, its location and a fix, and the app exits with failure; an out of memory outside the renderer's error scopes shows the out-of-memory box instead of ending the app (FS-284). Under "### Changed", a release build of formsim-app on Windows opens no console window (FS-284).
9. Remove "FS-284" from `OPEN_SCAFFOLDS` in `tests/sources.rs`, the eleven `#[ignore = "FS-284"]`, and `lost_device_dialog`'s `scaffold for FS-284` mark.

**Pitfalls:**
- `panic!` with only literal arguments has a `&str` payload, since rustc writes literal arguments into the format string; only a value known at run time gives a `String`. `message` handles both, and the test asserts each payload's type.
- `resume_unwind` runs no hook: the loader's resumed panic reaches `run_outcome` with the location that the hook recorded on the worker's thread. A thread-local slot would lose it.
- Keep the hook set before it chained: a debug build still prints Rust's own panic message to the console.
- The handler runs on any thread: it only stores the flag and asks for a repaint. The repaint makes step 1 run even while the window is minimised.
- The handler drops a validation or internal error while the thread is panicking (`std::thread::panicking()`): egui-wgpu's queue guard submits in its `Drop`, also during an unwind, and a second panic there aborts the process and loses the first panic's box.
- `run_outcome` takes the location in both of its panic cases, also when it shows the out-of-memory box, and reads `failed` only after `start` returns: step 1 sets it during the run.
- `wgpu::Error` has three variants (`OutOfMemory`, `Validation`, `Internal`); the crate's lints forbid a wildcard arm, so the match names them. Their `Display` is wgpu's description, which ends with a line break; `internal_error` drops trailing whitespace.
- A test that installs the hook belongs in a test binary of its own; the library's tests set none, so `take_location` gives `None` there.
- Accepted limits, each stated in its doc: `take_location` gives the last panic's location on any thread, so a panic on another thread in between replaces it; winit 0.30.13 drops a panic that is still parked when its event loop exits, and `run_outcome` then gets `Ok(())`; for a GPU error the location is always the handler's `panic!`.
- No test reaches the eframe glue (`run`, `App::new`, step 1 outside `lost_device_dialog`): the review reads it. The owner checks by hand before the merge that a release build started from the file manager opens no console window: write in the pull request where the built program is (`target\release\formsim-app.exe` after `cargo build --release -p formsim-app`).

**Out of scope:** panics in the CLI and its `log.txt` (FS-288); a log file of the app's panics; translating the message.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 internal_error gives app.internal.panic with the message and the location, or app.internal.panic.no_location without a location, each with its fix, the message without its trailing whitespace (a_panic_gives_its_message_location_and_fix)
- [ ] #2 message gives a &str or String payload's text, line breaks included, and app.internal.panic.no_message's text for any other payload (the_message_is_the_payloads_text_or_a_text_for_another_payload)
- [ ] #3 The hook records a panic's location on any thread for take_location, each panic replacing the last, and take_location takes it out; the hook calls the hook set before it (the_hook_records_the_location_and_calls_the_hook_set_before_it)
- [ ] #4 run_outcome gives the dialog of a panic with its message and location, or the out-of-memory dialog for a panic while the uncaptured flag is set, taking the location in both cases; the dialog of eframe's error; no dialog but failure when failed was set during the run; and success otherwise; with failed set, a panic and eframe's error still give their dialogs (the_outcome_of_a_run_gives_the_dialog_to_show_and_whether_it_failed, a_panic_after_an_uncaptured_out_of_memory_gives_the_out_of_memory_box, a_panic_out_of_the_event_loop_gives_its_message_and_location); run installs the hook, passes eframe's run, failed and the flag to run_outcome, shows its dialog in the system's message box and returns failure for every Err
- [ ] #5 An uncaptured out of memory sets the flag and asks for a repaint (an_uncaptured_out_of_memory_is_kept_for_step_1); step 1 takes the flag and the device-lost message, and lost_device_dialog gives the out-of-memory box whenever an out of memory came, also when a message came with it, the device-lost box for a message alone, and nothing otherwise (step_1_shows_the_out_of_memory_box_whenever_an_out_of_memory_came); any other uncaptured error panics with exactly wgpu error: and its text (another_uncaptured_error_panics_with_its_text), except during an unwind, where it is dropped (an_uncaptured_error_during_an_unwind_does_not_panic_again)
- [ ] #6 App::new sets the handler before Renderer::new and polls inside catch_unwind; after a caught panic it takes the location only when a message was stored, and resumes a panic that came without a stored message without taking its location, so that run_outcome names it; the docs of run, App::new (the Vulkan passage replaced), the App fields and step 1 describe the new behaviour, and (FS-284 has the fix) is gone
- [ ] #7 A release build has no console window: main.rs has the windows_subsystem attribute (a_release_build_has_no_console_window); the owner checks by hand before the merge that the release build started from the file manager opens none
- [ ] #8 every_entry_of_the_app_section_is_used renders the three entries through internal_error and message, and the scaffold's stand-in and marks are gone; FS-284 is gone from OPEN_SCAFFOLDS; CHANGELOG.md has the description's lines
- [ ] #9 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Public items documented; the theory chapter updated if a formula changed
- [ ] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [ ] #6 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
- [ ] #7 Student-facing errors are dialogs with cause and fix; UI strings are in the string table
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-25 · Opus 5.5 (orchestrator) · For the owner: does the Windows console window stay in M1? The orchestrator recommends keeping it until panics show in a message box (this task), since today it is the only place a panic's message shows.

2026-12-26 · Opus 5.5 (orchestrator) · Decided by the owner in the decisions session: hide the console in release builds (windows_subsystem = "windows" outside debug builds), together with the panics in a message box, in this task. Debug builds keep the console. The description says so; the task still needs detailing (criteria, tier) before Ready.

2027-01-02 · Opus 5.5 (orchestrator) · Detailed with the scaffold (#50): tier B, the owner's decision of 2026-12-27 (message and location) and eight ignored tests. The scaffold adds run_outcome, so that a test reaches run's catch of a panic. FS-283 no longer shares its pull request: its font order goes back to the owner (see FS-283's note), and FS-284 does not wait for it.

2027-01-02 · Opus 5.5 (orchestrator) · Round 1 of #50 requested changes (two Must fix points, both gaps in the specification). Must fix 1: egui-wgpu's own out of memory (its staging buffer, or a new texture whose view then fails validation) ends in a panic before step 1 can show the out-of-memory box. Of the reviewer's two options, the orchestrator chose (b), which keeps the box the task already promised, so it needed no owner decision: the flag is created in run and passed to run_outcome too, and a panic while it is set shows the out-of-memory box. Must fix 2: step 1's order is now fixed by a testable private function, lost_device_dialog, in which an out of memory wins over the device-lost message. The Should fix points were taken: a stand-in hook that calls the default one, four wrong implementations now caught (failed read too early, the first of two locations kept, the Debug text of a wgpu error), trailing whitespace dropped from the message, the handler silent during an unwind (its own test binary, since a wrong implementation aborts), the handler registered before Renderer::new, the poll's panic resumed without a stored message, the owned paths, the named field, the Vulkan passage, and the accepted limits in the docs. Scaffold fixes in ed2b385; the orchestrator's reference implementation passes every test, and 17 mutations of it were each killed by the intended test.

2027-01-02 · Opus 5.5 (orchestrator) · Scaffold merged as c2f2c79 (#50, approved in round 2 on ed2b385, CI green) · Ready (tier B). Round 2's one Should fix was in the task text: step 4 and criterion 6 now take the location only when the poll's caught panic is kept (a message was stored), and resume a panic without a stored message without taking it, so that run_outcome names its location.
<!-- SECTION:NOTES:END -->
