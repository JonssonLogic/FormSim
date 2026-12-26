---
id: FS-286
title: 'App: a Copy button that copies a dialog''s message and ID'
status: To Do
assignee: []
created_date: '2026-12-25T19:53:43Z'
updated_date: '2026-12-26T20:39:19Z'
labels:
  - lane-results
milestone: m-5
dependencies:
  - FS-113
ordinal: 286000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From FS-113's scaffold review (#39, round 1). A dialog's last line gives its message ID so that a user can report it, but formsim-app's build leaves out eframe's `clipboard` feature, so the ID cannot be copied out of the window; it must be typed. With the feature, the dialog's ID line can be selectable text, or a button can copy the whole message. The feature adds crates (arboard and its platform crates), whose licences need checking under ADR-0003: for the owner, before it is added.

**Decided by the owner on 2026-12-26:** add eframe's `clipboard` feature, and give each dialog a Copy button that copies the whole message: its title, cause, fix and ID. The ID line may also be selectable text. The licences need no ADR: ADR-0003's check of 2026-12-12 ran with eframe's clipboard support, and `BSL-1.0` is on its list for `clipboard-win` and `error-code`; `arboard` and its other platform crates are MIT or Apache-2.0. `cargo deny` confirms it in the pull request. The button's label and the copied text's layout are UI strings in the app section of the string table.

**Requirements:** R-UX-01.

**Owned paths:** to be set when the task is detailed: `crates/formsim-app/` (Cargo.toml and the dialog in `src/app.rs`), the workspace's eframe entry.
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
2026-12-25 · Opus 5.5 (orchestrator) · For the owner: may eframe's clipboard feature be added? It brings arboard and its platform crates, whose licences need checking under ADR-0003.

2026-12-26 · Opus 5.5 (orchestrator) · Decided by the owner in the decisions session: option (a), eframe's clipboard feature and a Copy button per dialog that copies the whole message (title, cause, fix, ID). The licences are covered by ADR-0003 (BSL-1.0 for clipboard-win and error-code). The task still needs its criteria before Ready.
<!-- SECTION:NOTES:END -->
