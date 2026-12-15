---
id: FS-222
title: Nagata patches with crease handling and degenerate cases
status: To Do
assignee: []
created_date: '2026-12-13T18:08:48Z'
updated_date: '2026-12-15T18:55:29Z'
labels:
  - tier-a
  - lane-geometry
  - numerics
milestone: m-2
dependencies:
  - FS-221
ordinal: 222000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Smooth tool surfaces in `formsim-geom`: Nagata (2005) patches over the tool triangles from their vertex normals, with creases kept sharp through duplicated vertices, the degenerate cases of Neto, Oliveira and Menezes handled, and the closest-point projection by Newton's method. Contact uses them from FS-224 on (ADR-0008). An outline: the lane's Preparation session details it before Ready.

**Requirements:** R-GEO-06 (exact normals; edges sharper than the crease angle kept sharp).

**Owned paths:** `crates/formsim-geom/` (a new module; detailed before Ready).

**Contracts:** none.

**Theory:** `docs/theory/geometry.md`, the Nagata sections that FS-220 writes.

**Interface:** detailed before Ready.

**Pitfalls:** the projection's Newton iteration needs a safeguard at patch borders; a point may project onto a neighbouring patch.

**Out of scope:** the search structure (FS-223).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Sphere and cylinder tessellations at three element sizes: the distance from the patches to the analytic surface falls with the element size at the rate FS-220's section states
- [ ] #2 The projection returns the closest point on the patch surface within FS-220's tolerance, checked against a dense sampling of the patches
- [ ] #3 Creases stay sharp, and the degenerate cases of FS-220's section give finite, continuous patches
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
Owner decision of 2026-12-15 (FS-107's scaffold, #12): detect a vertex where two fans of triangles meet, such as the common tip of two cones. FS-107 accepts such a vertex in M1, with a pseudo-normal that mixes the two fans (geometry.md, "Normals"). A pinch on the open boundary is already safe, since contact treats a vertex on a boundary edge as no contact.
<!-- SECTION:NOTES:END -->
