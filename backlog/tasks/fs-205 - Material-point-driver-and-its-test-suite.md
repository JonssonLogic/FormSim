---
id: FS-205
title: Material-point driver and its test suite
status: To Do
assignee: []
created_date: '2026-12-13T18:08:31Z'
updated_date: '2026-12-13T18:09:47Z'
labels:
  - tier-b
  - lane-material
  - numerics
milestone: m-2
dependencies:
  - FS-203
ordinal: 205000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A material-point driver in `formsim-material` that runs a material through prescribed stress or strain paths (uniaxial at an angle to the rolling direction, equibiaxial, plane strain, shear), and the suite of material-point tests built on it, the second rung of the verification ladder (R-QA-01). An outline: the lane's Preparation session details it before Ready.

**Requirements:** R-QA-01 (material points), R-MAT-02, R-MAT-03.

**Owned paths:** `crates/formsim-material/` (a driver module and its tests; detailed before Ready).

**Contracts:** none.

**Theory:** `docs/theory/material.md`, the driver section that FS-200 writes, and `#uniaxial-check`.

**Interface:** detailed before Ready.

**Pitfalls:**
- An r-value is a ratio of plastic strain increments, not of total strains; the elastic part must come off first.

**Out of scope:** single-element tests (FS-207, FS-211).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Uniaxial tension at 0°, 45° and 90° to the rolling direction returns the input r-values 1.12, 0.88 and 1.34 for Hill48 and Yld89, within 1e-6 absolute (the driver's stopping rule, as in FS-104's criterion 7, and the bisection for Yld89's p leave far smaller errors)
- [ ] #2 Uniaxial tension along the rolling direction reproduces the BH250 curve within 1e-8 relative
- [ ] #3 The equibiaxial and plane-strain points of FS-202 come out of the driver within 1e-5 absolute, the precision to which FS-202 prints them
- [ ] #4 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Public items documented; the theory chapter updated if a formula changed
- [ ] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->
