---
id: FS-251
title: The S-rail and the public multi-punch demo set up in FormSim
status: To Do
assignee: []
created_date: '2026-12-13T18:09:12Z'
updated_date: '2026-12-13T18:10:15Z'
labels:
  - tier-b
  - lane-validation
milestone: m-2
dependencies:
  - FS-241
  - FS-255
  - FS-211
  - FS-224
  - FS-231
  - FS-232
ordinal: 251000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The two public forming models in FormSim: the NUMISHEET'96 S-rail and the public multi-punch demo of FS-255, with their tools brought in through the STEP/IGES converter `formsim-occt` (FS-521), their setups and their runs. The runs go through `formsim-api`, driven by the models' own scripts or tests, because the project schema v0 has no friction, symmetry plane or sequence of motions; FS-501 adds them to the project file in M5, and the Preparation session decides how the M2 features reach the facade until then. The plan makes this task depend on FS-521, an M5 task in the converter lane, which runs in parallel after M0; the M2 Preparation session schedules FS-520 and FS-521 in time, or this task uses another public route for the tools. Private models are set up locally only, outside the repository, and are not part of this task. An outline: the Preparation session details it before Ready.

**Requirements:** R-PROC-02 (the multi-punch demo runs with sequential and overlapping strokes), R-QA-01 (forming benchmarks).

**Owned paths:** `benchmarks/` (the two models' folders; detailed before Ready).

**Contracts:** none of its own.

**Theory:** none beyond the solver's chapters.

**Interface:** none.

**Pitfalls:** public validation uses published benchmarks only (R-QA-03); nothing from private models enters the repository.

**Out of scope:** the comparison with published data (FS-252).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Both public models run to the end in FormSim through formsim-api
- [ ] #2 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [ ] #5 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
<!-- DOD:END -->
