---
id: FS-220
title: Geometry theory for M2
status: To Do
assignee: []
created_date: '2026-12-13T18:08:44Z'
updated_date: '2026-12-13T18:09:56Z'
labels:
  - tier-a
  - lane-geometry
milestone: m-2
dependencies:
  - FS-004
ordinal: 220000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The M2 sections of `docs/theory/geometry.md`, written before FS-221 starts: the content of `.fsgeo` (triangle meshes with exact CAD normals at their vertices, vertices duplicated across sharp edges with a weld map, the blank's outline loops with holes, face groups, millimetres); Nagata patches (Nagata 2005) with crease handling and the degenerate cases of Neto, Oliveira and Menezes; the projection onto a patch by Newton's method; and the search in the tool frame with candidate lists. The reference values (sphere and cylinder tessellations whose error falls with the element size, projections) come from a script that computes each in two ways. It is written in a Preparation session and reviewed through a pull request. Contact itself is FS-230's chapter (explicit.md).

**Requirements:** R-GEO-01, R-GEO-06, R-GEO-07 (the theory behind them).

**Owned paths:** `docs/theory/geometry.md` (new sections); `tools/refcalc/fs_220_geometry_m2.py` (new); `docs/research/papers-needed.md`.

**Contracts:** none (FS-221's ADR fixes `.fsgeo`).

**Theory:** the literature above; `docs/research/03-rust-ecosystem-meshing-formats.md`; ADR-0008.

**Interface:** none (a chapter and a script).

**Pitfalls:** Nagata patches are defined per triangle from its vertex normals: a crease needs duplicated vertices with their own normals, or the patch bulges across the edge.

**Out of scope:** STEP and IGES conversion (FS-520, FS-521).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 geometry.md has M2 sections on the .fsgeo content, Nagata patches with creases and degenerate cases, the Newton projection and the candidate-list search, each citing the original literature
- [ ] #2 The reference values come from tools/refcalc/fs_220_geometry_m2.py, which computes each in two ways, including the convergence of the patch error with the element size on a sphere and a cylinder
- [ ] #3 FS-221 to FS-223 link sections that exist
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->
