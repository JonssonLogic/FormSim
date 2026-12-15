---
id: FS-243
title: >-
  Adaptive refinement in the explicit solver: indicators, look-ahead, state
  transfer
status: To Do
assignee: []
created_date: '2026-12-13T18:09:09Z'
updated_date: '2026-12-13T18:10:13Z'
labels:
  - tier-a
  - lane-explicit
  - numerics
milestone: m-2
dependencies:
  - FS-242
  - FS-224
ordinal: 243000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Adaptive refinement during forming, in `formsim-explicit` with `formsim-mesh`: the refinement indicators (the neighbour-normal angle, 5° by default), look-ahead toward the tools, the transfer of the state to the children, and the constraints of hanging nodes. On ARCHITECTURE.md's critical path (FS-224 → FS-243 → FS-252), a priority for picking work, not a chain of dependencies. An outline: the lane's Preparation session details it before Ready.

**Requirements:** R-MESH-02.

**Owned paths:** `crates/formsim-explicit/` and `crates/formsim-mesh/` (detailed before Ready).

**Contracts:** none.

**Theory:** `docs/theory/mesh.md` and `docs/theory/explicit.md`, the adaptivity sections that FS-240 and FS-230 write.

**Interface:** detailed before Ready.

**Pitfalls:** refining must not create force spikes: the transferred state and the hanging-node constraints must be consistent; refinement changes buffer sizes only between steps.

**Out of scope:** coarsening (later).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A refined patch test passes within FS-240's tolerance
- [ ] #2 Refining during a run creates no force spikes: the tool force and the energies stay within FS-230's tolerance across a refinement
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
