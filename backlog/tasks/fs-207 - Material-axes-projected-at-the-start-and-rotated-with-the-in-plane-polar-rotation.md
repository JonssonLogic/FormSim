---
id: FS-207
title: >-
  Material axes, projected at the start and rotated with the in-plane polar
  rotation
status: To Do
assignee: []
created_date: '2026-12-13T18:08:35Z'
updated_date: '2026-12-23T00:25:27Z'
labels:
  - tier-a
  - lane-material
  - numerics
milestone: m-2
dependencies:
  - FS-203
  - FS-105
  - FS-017
ordinal: 207000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The material frame of ADR-0005 for the shell element: the rolling direction projected onto the blank at the start, then rotated with the in-plane polar rotation of the deformation, so that anisotropic criteria act in the material's axes and stresses turn with the material, not with side 1–2 of the element (M1's simplification, material.md#conventions). M1 results can change with it. An outline: the lane's Preparation session details it before Ready.

**Requirements:** R-MAT-04 (a rolling direction, set at the start and rotated with the in-plane polar rotation), R-MAT-01 (the material integrated in the corotational material frame).

**Owned paths:** `crates/formsim-material/` and `crates/formsim-element/` (detailed before Ready; the element's frame handling changes).

**Contracts:** none.

**Theory:** `docs/theory/material.md`, the material-axes section that FS-200 writes; ADR-0005.

**Interface:** detailed before Ready.

**Pitfalls:**
- Under large in-plane shear the polar rotation differs from the rotation of side 1–2; a test with shear strains well above 10 % shows the difference.
- The tangent check compares entry by entry (FS-017; FS-006, note 12).

**Out of scope:** the element formulations themselves (FS-211, FS-212).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Off-axis single-element tests pass: uniaxial tension at 0°, 45° and 90° to the rolling direction gives the r-values and the yield-stress ratios σθ/σ0 of Hill48 and Yld89 for BH250 (FS-201's and FS-202's values) within 1e-5 absolute, the precision to which those values are printed
- [ ] #2 Under simple shear F = [[1, γ], [0, 1]] up to γ = 0.3, the material axes turn by the polar rotation, atan(γ/2) clockwise (0.148889947609 rad at γ = 0.3), within the tolerance that FS-200's material-axes section derives: 1e-10 rad absolute if the rotation comes from a closed-form polar decomposition of the total deformation, where only rounding remains, or the incremental update's stated error otherwise; the element frame of M1 departs from it by far more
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-23 · Opus 5.5 (orchestrator) · From FS-017's review (#17, merged as d95ecdb): the per-entry check is FdOptions { scale: FdScale::Entry, atol, .. }, with atol above the rounding of the finite differences (FdScale::Entry's doc comment; for f from an iterative solve, the error is about the solver's tolerance over h). A Voigt Vec3 does not record whether it holds a stress or a strain, so Stress2::from_voigt(&strain.to_voigt()) compiles and takes γ12 as σ12: keep Voigt vectors inside the matrix code. In FS-207, give stress and strain each its own Voigt rotation matrix: they differ by the factor 2 on the shear.
<!-- SECTION:NOTES:END -->
