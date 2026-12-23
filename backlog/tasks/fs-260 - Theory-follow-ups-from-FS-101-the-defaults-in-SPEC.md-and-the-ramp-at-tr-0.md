---
id: FS-260
title: 'Theory follow-ups from FS-101: the defaults in SPEC.md, and the ramp at tr = 0'
status: To Do
assignee: []
created_date: '2026-12-23T06:57:17Z'
labels:
  - tier-c
  - lane-explicit
milestone: m-1
dependencies:
  - FS-101
ordinal: 260000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from the review of FS-101 (#16), now that ADR-0009 is accepted and SPEC.md holds the defaults:

- docs/theory/explicit.md (the stroke with smooth ramps) and docs/theory/shell.md (hourglass coefficients) say that the defaults "go into SPEC.md with the project schema (FS-101)". Point both at SPEC.md's Defaults and give the values: speed 2000 mm/s, ramp time 1 ms, hourglass coefficients 0.05 within 0 < r <= 0.1.
- explicit.md's ramp formulas divide by tr: s(t) = (V/2)(t - (tr/π) sin(π t/tr)) is 0/0 at tr = 0, which ADR-0009 allows (tr >= 0; a ramp time of 0 means no ramp). State the limit for tr = 0: s(t) = V t for 0 <= t <= T = S/V, then S, with the velocity jumping to V at t = 0 and to 0 at T.

Documentation only; FS-106 implements the tr = 0 case (see its note). Owned paths: docs/theory/explicit.md and docs/theory/shell.md.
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
