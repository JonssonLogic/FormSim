---
id: FS-253
title: Performance pass on the S-rail and the proposed performance budget
status: To Do
assignee: []
created_date: '2026-12-13T18:09:16Z'
updated_date: '2026-12-13T18:10:18Z'
labels:
  - tier-a
  - lane-validation
milestone: m-2
dependencies:
  - FS-252
ordinal: 253000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The first performance pass on the reference case of ARCHITECTURE.md, the S-rail at the Standard level: cycles per second and wall time recorded, the hot spots profiled and improved where the measurements show it, and the four numbers of the performance budget proposed for the owner's approval (ARCHITECTURE.md, "Performance budget"). Comparisons with other codes' timings stay in the private folder. An outline: the Preparation session details it before Ready.

**Requirements:** R-QA-02 (runtime tracked; a slowdown above 5 % flagged).

**Owned paths:** the crates with hot code and `docs/validation/` (detailed before Ready).

**Contracts:** the budget's numbers act as tolerances, so the owner approves each.

**Theory:** ARCHITECTURE.md, "Performance".

**Interface:** none.

**Pitfalls:** measure on the owner's reference laptop; record before and after numbers for every change.

**Out of scope:** GPU work; selective mass scaling (phase 2).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The S-rail's cycles per second and wall time at the Lecture and Standard levels are recorded in docs/validation/bench-history.csv
- [ ] #2 The four numbers of the performance budget are proposed for the owner's approval
- [ ] #3 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [ ] #5 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
<!-- DOD:END -->
