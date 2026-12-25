---
id: FS-281
title: 'App: reopen the window with a new device after a lost device'
status: To Do
assignee: []
created_date: '2026-12-25T19:53:30Z'
labels:
  - tier-b
  - lane-results
milestone: m-5
dependencies:
  - FS-113
ordinal: 281000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From FS-113's scaffold (#39) and the owner's decision of 2026-12-25. Today a lost graphics device (a driver reset, a removed GPU, or an out-of-memory upload, which loses the device in wgpu-core 30) shows the system's message box with the cause and the fix, then closes the window, and the user starts FormSim again. Once the app holds more state than an open results file (the setup UI of M5), it should instead reopen its window in the same process with a new device: eframe's `run_native` can run again on the same thread. The open project and its settings must survive the new window; the results file is opened again.

**Requirements:** R-UX-01.

**Owned paths:** to be set when the task is detailed: `crates/formsim-app/src/app.rs` (the lost-device step and `run`).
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
