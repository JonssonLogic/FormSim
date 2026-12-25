---
id: FS-272
title: The solver rejects a mesh whose elements are not consistently oriented
status: To Do
assignee: []
created_date: '2026-12-25T02:20:39Z'
labels:
  - tier-b
  - lane-explicit
milestone: m-2
dependencies:
  - FS-106
ordinal: 272000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
FS-106's start check takes each element's frame from its own diagonals, so a clockwise element (its corners in the opposite order to its neighbours') passes it, and its normal points the other way. FS-103's mesher guarantees the orientation, so no mesh in M1 has such an element, but meshes from elsewhere (FS-241's mesher, adaptive refinement in FS-243, an imported mesh) may. FS-106's reviewer proposed the check: in a consistently oriented mesh, every interior edge is traversed in opposite directions by its two elements. The solver's setup (or the mesh crate, which FS-111 could call before a run) rejects a mesh that breaks it, with an error that names the element and its neighbour, and the fix.

**Requirements:** R-UX-01 (cause and fix).

**Owned paths:** to be set when the task is detailed: the check in `crates/formsim-explicit/src/setup.rs` and its `SetupError` variant, or in `formsim-mesh` beside FS-103's quality report; the tests.

**Contracts:** none of the file formats; an error variant that FS-111's exhaustive mapping then needs.

**Pitfalls:** an edge shared by more than two elements, or a boundary edge, has no partner; a mesh with two disconnected parts may be oriented differently in each, and both orientations of a single part are valid as long as the tools' normals agree (explicit.md#contact-in-m1).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A mesh with one element whose corner order is reversed is rejected before the first step, with an error that names the element and a neighbour, and the fix
- [ ] #2 FS-103's rectangle and circle meshes, and a mesh of two disconnected parts, each consistently oriented, pass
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
- [ ] #7 Student-facing errors are dialogs with cause and fix; UI strings are in the string table
<!-- DOD:END -->
