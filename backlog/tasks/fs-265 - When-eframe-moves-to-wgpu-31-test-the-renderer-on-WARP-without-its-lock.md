---
id: FS-265
title: 'When eframe moves to wgpu 31: test the renderer on WARP without its lock'
status: To Do
assignee: []
created_date: '2026-12-24T21:06:49Z'
updated_date: '2026-12-25T21:14:33Z'
labels:
  - tier-c
  - lane-results
dependencies:
  - FS-109
ordinal: 265000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
FS-109's scaffold (#23) found that WARP, the software adapter that wgpu 30 uses on Windows and that CI runs the pixel tests on, crashes the process with an access violation when several of its devices draw at once. So `formsim-render` runs `render_to_image` one call at a time: `render_with` holds a process-wide lock from the request for the device until the device is dropped, and `tests/formats.rs`, which makes its own devices, holds one of its own. The lock costs nothing in the app, which draws on eframe's one device, but it serialises image exports and the tests. When eframe moves to wgpu 31 (the renderer's wgpu follows eframe's; ADR-0003), find out whether WARP still needs the lock.

**Requirements:** none (the development process).

**Owned paths:** `crates/formsim-render/src/offscreen.rs` (the lock and its comment); `crates/formsim-render/tests/formats.rs` (its lock).

**Contracts:** none.

**Theory:** none. FS-109's pull request #23, "WARP crashes when several of its devices draw at once", has the probes that found the condition.

**Pitfalls:**
- A crash shows as the test process ending with `STATUS_ACCESS_VIOLATION`, not as a failed test.
- Force WARP on a machine with a GPU with `force_fallback_adapter`, as FS-109's reference runs did, and run the tests in parallel, as CI does.
- Without the lock the crash came in every parallel run on wgpu 30; one passing run proves nothing.

**Out of scope:** the move to wgpu 31 itself, which comes with eframe's upgrade.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 With wgpu 31, formsim-render's pixel and format tests run on WARP in parallel, without the two locks, in 5 runs in a row; if every run passes, the locks and their comments are removed, and otherwise they stay, with the wgpu version that still crashes in their comment
- [ ] #2 The pull request gives the runs and their results, and the adapter each ran on
- [ ] #3 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Public items documented; the theory chapter updated if a formula changed
- [ ] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-24 · Opus 5.5 (orchestrator) · From FS-109's review (#29): a reviewing agent once saw a segfault in 1 of 7 runs of 41 sequential render_to_image calls on the desktop NVIDIA GPU, which it could not reproduce. Keep it in mind when testing WARP without the lock on wgpu 31.

2026-12-25 · Opus 5.5 (orchestrator) · From FS-108's implementation (#40): one full `cargo xtask check` on the owner's machine (desktop GPU, the lock in place) ended in tests/pixels.rs with STATUS_ACCESS_VIOLATION; the file passed alone (31/31) and in the rerun of the full check. A second sighting of the rare crash with the lock, beside FS-109's review note.
<!-- SECTION:NOTES:END -->
