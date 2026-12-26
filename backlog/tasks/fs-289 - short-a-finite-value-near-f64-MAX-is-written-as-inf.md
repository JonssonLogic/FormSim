---
id: FS-289
title: 'short(): a finite value near f64::MAX is written as inf'
status: To Do
assignee: []
created_date: '2026-12-26T05:05:32Z'
labels:
  - tier-c
  - lane-results
dependencies:
  - FS-108
  - FS-113
ordinal: 289000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From FS-113's review (#41, round 1). `short`, which writes a number with 4 significant digits, writes a finite value from about 1.7975e308 up as `inf`: `{:.3e}` rounds it to `1.798e308`, which reads back as infinity. Both copies follow their doc comment's own recipe, so the docs need the case, not only the bodies:

- `crates/formsim-app/src/text.rs`, `short` (labels: times, thinning, the colour bar);
- `crates/formsim-cli/src/output.rs`, `short` (progress and summary lines).

Proposal: when the rounded value is infinite and `value` is finite, return the `{:.3e}` text (`1.798e308`) instead; the docs say so, and each crate gets a unit test with `f64::MAX` and `-f64::MAX`. No run gives such a number in practice (a time or a thinning near 1.8e308 s or %), so this is a doc-and-edge fix.

**Requirements:** R-UX-03 (units and numbers shown as they are).

**Owned paths:** `crates/formsim-app/src/text.rs` (`short`, its doc and a unit test); `crates/formsim-cli/src/output.rs` (`short`, its doc and a unit test).

**Contracts:** none.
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
