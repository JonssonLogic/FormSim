---
id: FS-283
title: 'App: fonts for the characters that egui''s default fonts lack'
status: To Do
assignee: []
created_date: '2026-12-25T19:53:36Z'
updated_date: '2026-12-25T19:54:44Z'
labels:
  - needs-owner
  - lane-results
milestone: m-5
dependencies:
  - FS-113
ordinal: 283000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From FS-113's scaffold (#39). egui 0.38's default fonts, the only fonts formsim-app's build has, lack U+2192 (→), U+0304 (the combining macron of ε̄p) and U+207F (a superscript n), and egui draws a missing character as an empty box. FS-113's texts avoid U+2192, and `tests/fonts.rs` checks every character of the app section and of the `api.results.*` entries. M5's setup UI will show the project's diagnostics, whose texts use U+0304 and U+207F. For the owner to choose:

1. The app loads a font that has them: a crate that ships one, or a font file in the repository, with its licence checked under ADR-0003.
2. Those texts change, which is a contract change of the string table (ADR-0011).

Then `tests/fonts.rs` covers every section the app shows.

**Requirements:** R-UX-04.

**Owned paths:** to be set when the task is detailed: `crates/formsim-app/` (the fonts and `tests/fonts.rs`), or the API section of the string table.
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
2026-12-25 · Opus 5.5 (orchestrator) · For the owner: which way for the characters egui's default fonts lack: a font that has them (a crate or a font file, its licence checked under ADR-0003), or changed texts in the API section (a contract change). Needed before M5's setup UI shows the project's diagnostics.
<!-- SECTION:NOTES:END -->
