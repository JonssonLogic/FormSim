---
id: FS-284
title: 'App: panics shown in a message box, and the Windows console window'
status: To Do
assignee: []
created_date: '2026-12-25T19:53:38Z'
updated_date: '2026-12-25T19:54:45Z'
labels:
  - needs-owner
  - lane-results
milestone: m-5
dependencies:
  - FS-113
ordinal: 284000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From FS-113's scaffold review (#39, rounds 1 to 5). A panic in formsim-app, such as the loader's resumed panic of its worker or an assertion in the renderer, closes the window, and its message goes only to stderr. `run` could catch it (a panic hook, or `catch_unwind` around eframe's run) and show the system's message box with an internal-error entry of the app section, its cause and its fix ("report it as a bug in FormSim"), as every other problem gets (R-UX-01).

One kind of panic has a better place than the internal-error box: an out-of-memory error outside every error scope goes to wgpu's default error handler, which panics before step 1 of `App::logic` can show the out-of-memory box. Such errors can come from formsim-render's `write_uniforms` (it runs after the scopes of `set_shell` and `prepare`), the view's `create_view` after its scope and the renderer's depth view, the submit, and egui-wgpu's own uploads. `Device::on_uncaptured_error` in `App::new` could pass an `OutOfMemory` to step 1 and keep the panic for the other errors (round 3 of #39). A second case (round 5 of #39): on Vulkan, when the device is lost before `App::new` and the poll there finds it through a failed fence query, wgpu 30's `Device::poll` panics ("Error in Device::poll") after the device-lost callback stored its message; `catch_unwind` around that one poll would let step 1 show the box.

Then, for the owner to decide: on Windows the app is a console program, so a launch from the file manager also opens a console window, which today is the only place a panic's message shows. Started from a terminal, the message stays there. Started from the file manager, whether it can be read depends on the console host: the classic console host closes its window when the app ends, and the message goes with it. With panics in a message box, `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` in `main.rs` could hide the console in release builds.

**Requirements:** R-UX-01.

**Owned paths:** to be set when the task is detailed: `crates/formsim-app/src/app.rs`, `crates/formsim-app/src/main.rs`, a new entry in the app section of the string table.
<!-- SECTION:DESCRIPTION:END -->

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
<!-- SECTION:NOTES:END -->
