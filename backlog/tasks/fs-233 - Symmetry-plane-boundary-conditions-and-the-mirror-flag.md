---
id: FS-233
title: Symmetry-plane boundary conditions and the mirror flag
status: To Do
assignee: []
created_date: '2026-12-13T18:08:58Z'
updated_date: '2026-12-13T18:10:06Z'
labels:
  - tier-b
  - lane-explicit
  - numerics
  - contract
milestone: m-2
dependencies:
  - FS-106
  - FS-230
ordinal: 233000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
An optional symmetry plane in `formsim-explicit`: the boundary conditions on the blank's nodes in the plane, and a mirror flag in the results so that the viewer shows the full part (FS-401). An outline: the lane's Preparation session details it and writes the scaffold before Ready.

**Requirements:** R-PROC-04 (an optional symmetry plane, with mirrored display).

**Owned paths:** `crates/formsim-explicit/` (detailed before Ready).

**Contracts:** the mirror flag changes the results content, which is part of the results contract (ADR-0010 and its rule for changes); the pull request carries the `contract` label.

**Theory:** `docs/theory/explicit.md`, the symmetry section that FS-230 writes.

**Interface:** detailed before Ready.

**Pitfalls:** a node in the plane keeps its in-plane translation and the rotation about the plane's normal free; the others are fixed.

**Out of scope:** the mirrored display (FS-401).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A half model of a symmetric dome gives the full model's result within FS-230's tolerance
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
