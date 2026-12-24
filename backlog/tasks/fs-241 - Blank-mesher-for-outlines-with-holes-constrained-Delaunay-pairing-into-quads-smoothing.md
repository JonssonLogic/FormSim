---
id: FS-241
title: >-
  Blank mesher for outlines with holes: constrained Delaunay, pairing into
  quads, smoothing
status: To Do
assignee: []
created_date: '2026-12-13T18:09:05Z'
updated_date: '2026-12-24T22:18:16Z'
labels:
  - tier-a
  - lane-geometry
milestone: m-2
dependencies:
  - FS-221
  - FS-240
ordinal: 241000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The general blank mesher in `formsim-mesh`: an outline with holes from `.fsgeo` meshed by a constrained Delaunay triangulation at 2h, greedy pairing into quads, the split into an all-quad mesh and smoothing, with M1's quality report (FS-103). It uses spade and robust (ADR-0003). An outline: the lane's Preparation session details it before Ready.

**Requirements:** R-MESH-01 (an all-quad mesh at a target size, with a quality report), R-GEO-07 (holes kept through meshing).

**Owned paths:** `crates/formsim-mesh/` (detailed before Ready).

**Contracts:** none.

**Theory:** `docs/theory/mesh.md`, the sections that FS-240 writes.

**Interface:** detailed before Ready.

**Pitfalls:** the result must not depend on hash order or on the thread count; holes must survive the pairing and the smoothing.

**Out of scope:** adaptivity (FS-242, FS-243).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The S-rail blank and a plate with holes mesh with every element valid and every element's size within ±20 % of the target (R-MESH-01)
- [ ] #2 The holes keep their outlines through meshing (R-GEO-07)
- [ ] #3 Meshing twice, or with any thread count, gives the same mesh
- [ ] #4 cargo xtask check passes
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-24 · Opus 5.5 (orchestrator) · From FS-103's review (#26, merged as ff56c6f): QuadMesh::boundary_nodes has no test with neighbouring elements of opposite orientation, or with an edge that three elements name. The structured meshes never have them, but this task's unstructured meshes rely on the unordered-pair rule in its doc comment: test both.
<!-- SECTION:NOTES:END -->
