---
id: FS-213
title: Mass, rotary inertia and critical time step for every element type
status: To Do
assignee: []
created_date: '2026-12-13T18:08:42Z'
updated_date: '2026-12-13T18:09:55Z'
labels:
  - tier-b
  - lane-element
  - numerics
milestone: m-2
dependencies:
  - FS-211
  - FS-212
ordinal: 213000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The lumped mass, the rotary inertia and the element time step for every element type and mode of FS-211 and FS-212, in `formsim-element`, extending M1's rules for the BT element (shell.md#mass-and-rotary-inertia and #time-step). An outline: the lane's Preparation session details it and writes the scaffold before Ready.

**Requirements:** R-EXP-01 (the time step behind the energy monitoring), R-QA-01.

**Owned paths:** `crates/formsim-element/` (detailed before Ready).

**Contracts:** none.

**Theory:** `docs/theory/shell.md`, the mass and time-step sections that FS-210 extends.

**Interface:** detailed before Ready.

**Pitfalls:** the time step uses the current geometry and the mass the initial one, as in M1.

**Out of scope:** mass scaling (FS-232).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each element type's time step matches the analytical value of FS-210's section within 1e-12 relative, and its mass and rotary inertia the formulas there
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
