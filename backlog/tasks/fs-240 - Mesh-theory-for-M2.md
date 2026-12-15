---
id: FS-240
title: Mesh theory for M2
status: To Do
assignee: []
created_date: '2026-12-13T18:09:04Z'
updated_date: '2026-12-13T18:10:09Z'
labels:
  - tier-a
  - lane-geometry
milestone: m-2
dependencies:
  - FS-004
ordinal: 240000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The M2 sections of `docs/theory/mesh.md`, written before FS-241 starts: meshing an outline with holes (a constrained Delaunay triangulation at 2h, greedy pairing of triangles into quads, the split into an all-quad mesh, smoothing); the adaptive quadtree forest with hanging nodes and 2:1 balance; the refinement indicators (the neighbour-normal angle of SPEC.md) with look-ahead; the transfer of the state to refined elements; and the content of the `BlankState` (ADR-0004). The reference values come from a script that computes each in two ways. It is written in a Preparation session and reviewed through a pull request.

**Requirements:** R-MESH-01, R-MESH-02, R-GEO-07 (the theory behind them).

**Owned paths:** `docs/theory/mesh.md` (new sections); `tools/refcalc/fs_240_mesh_m2.py` (new); `docs/research/papers-needed.md`.

**Contracts:** none (FS-244's ADR fixes the `BlankState` content).

**Theory:** ADR-0004; `docs/research/03-rust-ecosystem-meshing-formats.md`.

**Interface:** none (a chapter and a script).

**Pitfalls:** refinement numbering must be deterministic (ARCHITECTURE.md, "Threads and determinism").

**Out of scope:** trimming (later).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 mesh.md has M2 sections on outlines with holes, the quadtree with hanging nodes and 2:1 balance, the refinement indicators and look-ahead, the state transfer and the BlankState content, each citing the original literature
- [ ] #2 The reference values come from tools/refcalc/fs_240_mesh_m2.py, which computes each in two ways
- [ ] #3 FS-241 to FS-244 link sections that exist
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->
