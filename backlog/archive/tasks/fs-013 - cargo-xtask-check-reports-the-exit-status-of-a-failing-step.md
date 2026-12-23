---
id: FS-013
title: cargo xtask check reports the exit status of a failing step
status: To Do
assignee: []
created_date: '2026-12-12T06:42:34Z'
updated_date: '2026-12-23T22:52:50Z'
labels:
  - tier-c
  - lane-process
dependencies: []
ordinal: 13000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from the review of FS-010 (#4). A step that fails without printing anything shows only `-- <step>: FAILED`. Add the exit code (or the signal) to the FAILED line, in both modes.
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
2026-12-23 · Opus 5.5 (orchestrator) · Merged into FS-011 by the owner's decision of 2026-12-23: both change the FAILED line in xtask/src/check.rs. FS-011's description and criterion 4 hold this task's work. Archived.
<!-- SECTION:NOTES:END -->
