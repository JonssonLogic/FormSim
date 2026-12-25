---
id: FS-282
title: 'Renderer::set_state: write each state into the existing buffers'
status: To Do
assignee: []
created_date: '2026-12-25T19:53:33Z'
labels:
  - tier-b
  - lane-results
milestone: m-4
dependencies:
  - FS-113
ordinal: 282000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From FS-109's review and FS-113's scaffold (#39). For each state of the animation, the app calls `Renderer::set_shell`, which uploads the whole mesh again, its topology included, though only the node positions and the values change from state to state. A `Renderer::set_state(positions, values)` that writes into the existing buffers would make each step cheaper, and would avoid a new allocation per step, which in wgpu-core 30 can lose the device when memory runs out. The app's step 6 then uploads the topology once per file and the state for each step. It changes formsim-render's public API (a new method), so it is a compatible addition.

**Requirements:** R-RES-01.

**Owned paths:** to be set when the task is detailed: `crates/formsim-render/src/renderer.rs`, and the upload in `crates/formsim-app/src/app.rs`.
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
