---
id: FS-262
title: >-
  formsim-element follow-ups from FS-105's review: step's preconditions, finite
  element state, criterion 8's limit
status: To Do
assignee: []
created_date: '2026-12-23T07:15:58Z'
updated_date: '2026-12-25T02:20:59Z'
labels:
  - tier-b
  - lane-element
milestone: m-2
dependencies:
  - FS-105
ordinal: 262000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from the review of FS-105 (#20, two rounds) and its verifier (#19):

- The precondition sentence in `step`'s doc says the states "must come from ElementStates::new or from passes that returned Ok", but the public `_mut` accessors also set them. Say what is required instead: finite values with t > 0 (round 2's Should fix).
- The pass does not check an element's own state (t, σ23, σ31 and the hourglass resultants Q) for finite values. Decide whether it should, and where (the pass or FS-106's loop).
- Criterion 8's limit on the net interior force (1e-9 of the largest nodal force) holds by a factor of only about 6.5 at the scale s = 1e-6, and fails at s = 1e-5; the residual comes from the formulation and grows with s. A test at another scale needs a limit that scales with s.
- docs/theory/shell.md could name the element without a frame (a zero-length side 1-2, ElementError::Degenerate) beside the corner Jacobians.

Owned paths, criteria and tests come with the detailing.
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
2026-12-25 · Opus 5.5 (orchestrator) · From FS-106 (#34, merged as cfb6baa; reference values #33, b02c417; ADR-0012): still open. Until the element pass checks the element state for finite values, the solver's non-finite acceleration check is the backstop.
<!-- SECTION:NOTES:END -->
