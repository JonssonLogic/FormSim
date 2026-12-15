---
id: FS-231
title: >-
  Tool kinematics: several punches, sequences and ramps, force-controlled
  blankholders
status: To Do
assignee: []
created_date: '2026-12-13T18:08:54Z'
updated_date: '2026-12-13T18:10:04Z'
labels:
  - tier-b
  - lane-explicit
  - numerics
milestone: m-2
dependencies:
  - FS-106
  - FS-230
ordinal: 231000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Tool motion beyond M1 in `formsim-explicit`: several punches and blankholders moving in sequence or overlapping, prescribed curves with smooth ramps and start times, and force-controlled blankholders (ADR-0004's `ForceControlled(curve, axis, mass)`). An outline: the lane's Preparation session details it and writes the scaffold before Ready.

**Requirements:** R-PROC-01 (fixed, prescribed or force-controlled tools), R-PROC-02 (several punches and blankholders, in sequence or overlapping).

**Owned paths:** `crates/formsim-explicit/` (detailed before Ready).

**Contracts:** none (the project schema's motions come with FS-501).

**Theory:** `docs/theory/explicit.md`, the kinematics sections that FS-230 writes.

**Interface:** detailed before Ready.

**Pitfalls:** positions come from the curves, never from integrating velocities (explicit.md#tool-motion); a force-controlled tool's own mass sets its stability.

**Out of scope:** the punch timeline in the UI (FS-502).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Prescribed motions with start times follow their curves within 1e-12 relative, in sequence and overlapping
- [ ] #2 A force-controlled blankholder reaches its target force within FS-230's tolerance and time
- [ ] #3 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Public items documented; the theory chapter updated if a formula changed
- [ ] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->
