---
id: FS-294
title: 'App: the system message box''s layout in the string table'
status: To Do
assignee: []
created_date: '2026-12-27T07:59:02Z'
labels:
  - lane-results
  - tier-c
milestone: m-5
dependencies:
  - FS-286
ordinal: 294000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From FS-286's scaffold review (#47, follow-up of rounds 1 and 2). `native_description` (`crates/formsim-app/src/app.rs`) builds the text of the system's message box with `format!`: the dialog's message, an empty line and its ID line. FS-286 put the layout of the copied text in the string table (`app.dialog.copy_text`, `{title}\n{message}\n{id_line}`), so this layout can move there too, as an entry with the text `{message}\n\n{id_line}`, so that a translation can change it. The code predates FS-286.

**Requirements:** R-UX-04 (every UI string in one table).

**Contracts:** none; a new entry in the app section is a compatible change (ADR-0011).

**To be detailed before Ready:** the entry's ID; the criteria; the owned paths (`crates/formsim-app/src/app.rs` and the app section of `crates/formsim-api/src/strings/app.rs`); tier C, and whether it needs a scaffold.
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
