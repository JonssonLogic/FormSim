---
id: FS-113
title: 'App v0: a results viewer with the thinning fringe and animation'
status: To Do
assignee: []
created_date: '2026-12-13T18:08:21Z'
updated_date: '2026-12-25T17:38:17Z'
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
The first version of `formsim-app`, the eframe desktop app, as a results viewer: it opens a results file through `formsim-api`, shows the formed blank with the thinning fringe in % and the tools (their meshes and positions from the results file, FS-102) through FS-109's renderer, with a colour bar, a state slider and an animation, and refuses bad files with dialogs that give the cause and the fix. It is the "shown in the viewer" of M1's milestone; the setup UI comes in M5. This task was split from the plan's FS-109, which held both the renderer and the app. The scaffold (`FS-113: Scaffold`) is written once FS-109 and FS-111 are merged; until then this task stays To Do.

**Requirements:** R-RES-01 (animation over the states), R-RES-03 (thinning in %), R-UX-01 (dialogs with cause and fix), R-UX-03 (units shown), R-UX-04 (every UI string in the facade's string table).

**Owned paths:** `crates/formsim-app/` (the function bodies of the scaffold's modules); the app section of `formsim-api`'s string table, the file FS-111 creates for it. Shared files (implementer.md's hard rules): one CHANGELOG line; the Cargo.toml lines and Cargo.lock for eframe and rfd (ADR-0003), where the scaffold has not added them.

**Contracts:** none of its own; it uses `formsim-api` v0 (ADR-0011) as published. Its new entries in the string table's app section are a compatible change under ADR-0011, so the task carries no `contract` label.

**Theory:** ARCHITECTURE.md: "Components" (the app depends on api and render only), "Threads and determinism" (the UI thread never blocks: results load on a background thread), "Error handling" (diagnostics as dialogs); ADR-0002; ADR-0005 (thinning as a derived variable; the nodal value is the area-weighted mean).

**Interface:** the scaffold, written after FS-109 and FS-111 merge. Planned:
- `formsim-app [results file]`; File → Open through rfd's file dialog (ADR-0003).
- A view model that the tests drive without a window: the loaded results, the current state, play and pause at a fixed rate, the fringe range (per state or over all states, the user's choice), the colour bar's labels with the unit (%), and the camera with fit, orbit, pan and zoom.
- The 3-D view through FS-109's `Renderer` on eframe's wgpu device.
- Loading on a background thread, with a progress note; a failure becomes a dialog.

**Pitfalls:**
- eframe's wgpu version must match FS-109's; the renderer gets eframe's device, not its own.
- Never block the UI thread: opening a large file, or a file on a slow drive, happens on a worker thread, and the UI polls for the result.
- Strings: none in the app's code; every label and message comes from the string table by ID.
- A truncated results file (a crashed run) opens with the states it has, and the app says so (R-EXP-03), instead of refusing it.

**Out of scope:** the setup UI, the mesh preview and the run manager (FS-502 to FS-505); other fringes, probing, curves and the checks panel (FS-401 to FS-406); exports (FS-407).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The view model opens the scaffold's test results file on a background thread and reports the number of states, the time of each, the thinning range of each state and of all states, and each tool's mesh and its position at each state
- [ ] #2 Stepping, playing and pausing move the current state within 0 to n - 1, and the animation wraps or stops as the user chose
- [ ] #3 The colour bar shows the range's minimum and maximum thinning in % with the unit, and switching between per-state and global range changes them as expected
- [ ] #4 A missing file, a file that is not a results file and a file of an unknown version each give a dialog with a message ID, cause and fix from the string table; a truncated file opens with its complete states and a note that the run did not finish
- [ ] #5 Every string the app shows comes from the string table, its app section or, for diagnostics, the API section: a test checks that every ID in the app section is used by formsim-app, and the app's sources contain no user-facing string literal (checked in review)
- [ ] #6 The app starts and shows a results file passed on the command line (checked by the owner in the M1 demo, FS-110)
- [ ] #7 A state with a node position or a value that is not finite (NaN or infinite) is not drawn: the app shows a dialog with a message ID, the cause (the run diverged, or the results file is damaged) and the fix (run the simulation again, and report it as a bug if it happens again), from the string table; a test has a state with a NaN value and one with an infinite position (the owner's decision of 2026-12-24)
- [ ] #8 cargo xtask check passes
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
<!-- SECTION:NOTES:END -->
