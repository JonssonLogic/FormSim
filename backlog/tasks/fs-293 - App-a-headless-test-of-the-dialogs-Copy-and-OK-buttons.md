---
id: FS-293
title: 'App: a headless test of the dialogs'' Copy and OK buttons'
status: To Do
assignee: []
created_date: '2026-12-27T07:58:58Z'
labels:
  - lane-results
  - tier-b
milestone: m-5
dependencies:
  - FS-286
ordinal: 293000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From FS-286's scaffold review (#47, round 1, follow-up). The dialogs' Copy button (FS-286) and OK button are eframe glue that no test reaches: FS-286's criterion 2 rests on the owner's check by hand. The modal's contents could move into a free function, for example `fn dialog_window(ctx: &egui::Context, dialog: &Dialog, labels: &Labels) -> bool`, which a test drives with a headless `egui::Context`. egui 0.38.1's `Context::copy_text` sends `OutputCommand::CopyText`, so a test can press Copy and check that the frame's output holds that command with `dialog.copy_text()` and that the dialog stays open, and press OK and check that it closes. Such a test still does not reach the system clipboard.

**Requirements:** none (a test of FS-286's criterion 2 and of R-UX-01's dialogs).

**To be detailed before Ready:** the function's interface and its use where the app draws its dialogs; how a test presses a button in a headless context; the criteria; the owned paths; the tier (beyond tier C, by the reviewer's estimate) and a scaffold if the tier needs one.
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
