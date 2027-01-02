---
id: FS-283
title: 'App: fonts for the characters that egui''s default fonts lack'
status: To Do
assignee: []
created_date: '2026-12-25T19:53:36Z'
updated_date: '2027-01-02T12:19:34Z'
labels:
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

**Decided by the owner on 2026-12-26: 1, as a fallback font.** The app ships a font that has the missing characters and adds it after egui's default fonts, so that egui's look stays and only characters the defaults lack come from it. The string table's texts keep their notation. Loading a system font at run time was not chosen: the rendering would depend on the machine, and `tests/fonts.rs` could not check it the same way everywhere. When the task is detailed: choose the font (its coverage of every character the app shows, its size), and write the amendment of ADR-0003 that names it and its licence (most likely OFL-1.1, already an exception for egui's fonts) for the owner to approve before the task is Ready. A test or a look in the app checks that the combining macron sits over ε, since egui lays text out without full shaping.

**Requirements:** R-UX-04.

**Owned paths:** to be set when the task is detailed: `crates/formsim-app/` (the font, its loading and `tests/fonts.rs`), the third-party notices for the font's licence.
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

2026-12-26 · Opus 5.5 (orchestrator) · Decided by the owner in the decisions session: option 1, a font shipped as a fallback after egui's defaults; the texts keep their notation. The font and its licence exception (an amendment of ADR-0003) come to the owner when the task is detailed, before Ready.

2027-01-02 · Opus 5.5 (orchestrator) · For the owner: the decided order cannot draw the macron of ε̄p. The scaffold's reference implementation (DejaVu Sans 2.37 after egui's default fonts) showed that egui 0.38 takes a letter and the combining marks after it from one font, the first of the family that has the letter (segment_into_runs and Family::resolve_cluster in epaint 0.38.1), and drops a mark that this font lacks. ε comes from Ubuntu Light, which has no U+0304, so ε̄p shows as εp whatever font comes after it. With DejaVu Sans first, the macron is drawn over ε (checked: it spans x 1 to 7 over ε's 0 to 7, above it). The choices go to the owner: DejaVu Sans first in both families (every text in DejaVu Sans, egui's look changes), a subset of DejaVu Sans with the Greek letters and the combining marks first and the whole font last (Latin keeps Ubuntu Light; a modified font file, which ADR-0003's amendment must allow), or the order as decided with ε̄p drawn as εp. The scaffold, with the font file, the amendment of ADR-0003 and the tests, waits on the local branch task/FS-283-scaffold; it no longer shares FS-284's pull request. Its font test must also check the drawn glyphs: egui gives a shaped mark's glyph the character of its cluster's letter, so a test of the characters alone does not see a dropped mark.
<!-- SECTION:NOTES:END -->
