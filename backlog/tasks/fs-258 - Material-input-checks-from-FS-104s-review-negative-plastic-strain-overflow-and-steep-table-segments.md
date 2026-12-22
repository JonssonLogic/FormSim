---
id: FS-258
title: >-
  Material input checks from FS-104's review: negative plastic strain, overflow
  and steep table segments
status: To Do
assignee: []
created_date: '2026-12-22T14:14:20Z'
labels:
  - tier-b
  - lane-material
  - contract
milestone: m-2
dependencies:
  - FS-104
ordinal: 258000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from the review of FS-104 (#13, rounds 1 to 3). Each point needs the owner's decision when the task is detailed, because a new error variant or table rule changes formsim-material's public API (a contract):

- **A negative finite ε̄pn** is accepted, as the scaffold's doc allows, and gives Ok results on a yield surface with σy < 0. On material.md's table from zero stress with Δε = (0.01, 0, 0), ε̄pn = −0.1 gives σ̄ = 55.19 MPa with σy(ε̄pn+1) = −55.19 MPa. Rejecting it needs a new MaterialError variant.
- **Overflow from finite input** is reported as NotConverged. An explicit check after the predictor and before each Ok, with its own error or a wider NotFinite, would name the cause, and would cover the elastic branch when σy(ε̄pn) is infinite.
- **Constants whose arithmetic overflows** pass validation: a table segment with an infinite slope such as [(0, 300), (1e-307, 400)], E near f64::MAX, Swift with K > 1e154. A new TableRule would reject them.
- **Very steep table segments reach the precision of f64.** On [(0, 250), (0.022, 250), (0.02206, 9680), (0.037, 9680)] (a slope of about 760 E), 31 of 20 000 random admissible steps return NotConverged: in some, no f64 Δγ meets |F| ≤ 1e-12 σy²/3. Options: a bound on the slope in the table's validation, or a stop when the bracket has collapsed. No realistic table is affected. The choice also goes into material.md (FS-200).
- **A test comment:** crates/formsim-material/tests/corrector.rs:132-133 says "38 fail (the code of review round 1)"; round 1's actual code fails 8.

FS-203 replaces the corrector with the general return mapping, so these checks may belong there; decide when FS-203 is detailed. Owned paths, criteria and tests come with the detailing.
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
