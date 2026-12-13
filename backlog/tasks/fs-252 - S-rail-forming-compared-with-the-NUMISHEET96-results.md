---
id: FS-252
title: S-rail forming compared with the NUMISHEET'96 results
status: To Do
assignee: []
created_date: '2026-12-13T18:09:14Z'
updated_date: '2026-12-13T18:10:17Z'
labels:
  - tier-a
  - lane-validation
  - numerics
milestone: m-2
dependencies:
  - FS-251
  - FS-243
  - FS-254
ordinal: 252000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
M2's validation: the NUMISHEET'96 S-rail formed in FormSim and compared with the published experiments and simulations (draw-in, thinning along sections), with the report in `docs/validation/`. Comparisons with other codes (FS-254) are reported in the private folder only. The NUMISHEET'96 proceedings are on the papers-needed list. An outline: the Preparation session details it before Ready.

**Requirements:** R-QA-01 (forming benchmarks), R-QA-03 (public validation uses published benchmarks only).

**Owned paths:** `docs/validation/` (the S-rail report; detailed before Ready).

**Contracts:** none.

**Theory:** the NUMISHEET'96 benchmark specification (`docs/research/papers-needed.md`).

**Interface:** none.

**Pitfalls:** no commercial code is named as a reference in the public report (CLAUDE.md).

**Out of scope:** the performance pass (FS-253).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The public report in docs/validation compares FormSim's S-rail with the published NUMISHEET'96 data, with the tolerances the Preparation session sets
- [ ] #2 The comparison with the private reference runs is in the private folder, and nothing of it in the repository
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
