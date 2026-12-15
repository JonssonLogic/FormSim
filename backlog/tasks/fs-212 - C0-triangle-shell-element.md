---
id: FS-212
title: C0 triangle shell element
status: To Do
assignee: []
created_date: '2026-12-13T18:08:41Z'
updated_date: '2026-12-13T18:09:54Z'
labels:
  - tier-b
  - lane-element
  - numerics
milestone: m-2
dependencies:
  - FS-211
ordinal: 212000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The C0 triangular shell element of Belytschko, Stolarski and Carpenter (1984) in `formsim-element`, for the triangles that meshes of complex outlines contain. An outline: the lane's Preparation session details it and writes the scaffold before Ready.

**Requirements:** R-QA-01 (the patch test).

**Owned paths:** `crates/formsim-element/` (detailed before Ready).

**Contracts:** none.

**Theory:** `docs/theory/shell.md`, the C0 triangle section that FS-210 writes.

**Interface:** detailed before Ready.

**Pitfalls:** detailed with the theory section.

**Out of scope:** mass and time step for every element type (FS-213).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The membrane and bending patch tests pass on a mesh of triangles within FS-210's tolerance
- [ ] #2 cargo xtask check passes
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
