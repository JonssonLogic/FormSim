---
id: FS-223
title: Tool-frame search with candidate lists and Newton projection
status: To Do
assignee: []
created_date: '2026-12-13T18:08:49Z'
updated_date: '2026-12-13T18:10:00Z'
labels:
  - tier-b
  - lane-geometry
  - numerics
milestone: m-2
dependencies:
  - FS-222
ordinal: 223000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The contact search of M2 in `formsim-geom`: the hierarchy in each tool's own frame, candidate lists per node refreshed only when a node's travel relative to the tool exceeds half the margin (ARCHITECTURE.md, "Performance"), and the Newton projection onto Nagata patches for the candidates. An outline: the lane's Preparation session details it and writes the scaffold before Ready.

**Requirements:** R-GEO-06; R-QA-02 (the search benchmark).

**Owned paths:** `crates/formsim-geom/` (detailed before Ready).

**Contracts:** none.

**Theory:** `docs/theory/geometry.md`, the search section that FS-220 writes.

**Interface:** detailed before Ready.

**Pitfalls:** a refresh rule that depends on the thread count, or on hash order, breaks determinism.

**Out of scope:** the contact forces (FS-224).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The search with candidate lists returns the same closest patch point as a brute-force search over all patches for 10 000 random points (SplitMix64 seed 1), bit for bit
- [ ] #2 A search benchmark is recorded in the pull request as the baseline
- [ ] #3 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Public items documented; the theory chapter updated if a formula changed
- [ ] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [ ] #6 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
<!-- DOD:END -->
