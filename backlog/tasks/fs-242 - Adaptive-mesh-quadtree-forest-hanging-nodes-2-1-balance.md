---
id: FS-242
title: 'Adaptive mesh: quadtree forest, hanging nodes, 2:1 balance'
status: To Do
assignee: []
created_date: '2026-12-13T18:09:07Z'
updated_date: '2026-12-13T18:10:12Z'
labels:
  - tier-a
  - lane-geometry
milestone: m-2
dependencies:
  - FS-241
ordinal: 242000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The adaptive mesh structure in `formsim-mesh`: a forest of quadtrees over the blank's elements, refinement 1 → 4 up to two levels by default and three at most, at most one hanging node per edge (2:1 balance), and deterministic numbering of the children. An outline: the lane's Preparation session details it before Ready.

**Requirements:** R-MESH-02.

**Owned paths:** `crates/formsim-mesh/` (detailed before Ready).

**Contracts:** none.

**Theory:** `docs/theory/mesh.md`, the quadtree section that FS-240 writes.

**Interface:** detailed before Ready.

**Pitfalls:** deterministic numbering of the children (ARCHITECTURE.md); proptest with a fixed seed and its regression files.

**Out of scope:** the indicators and the state transfer in the solver (FS-243).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Property tests (proptest, fixed seed) pass: after any sequence of refinements the forest keeps 2:1 balance, at most one hanging node per edge and at most the level limit, and the numbering is deterministic
- [ ] #2 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Public items documented; the theory chapter updated if a formula changed
- [ ] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->
