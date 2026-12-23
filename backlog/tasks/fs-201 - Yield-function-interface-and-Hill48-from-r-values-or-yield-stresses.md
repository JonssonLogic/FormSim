---
id: FS-201
title: Yield-function interface and Hill48 from r-values or yield stresses
status: To Do
assignee: []
created_date: '2026-12-13T18:08:24Z'
updated_date: '2026-12-23T00:25:26Z'
labels:
  - tier-b
  - lane-material
  - numerics
milestone: m-2
dependencies:
  - FS-104
  - FS-200
  - FS-017
ordinal: 201000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The yield-function interface in `formsim-material` that every return mapping and the driver use, with von Mises behind it, and Hill's 1948 quadratic criterion in plane stress, built from r-values (r0, r45, r90) or from yield stresses (σ0, σ45, σ90, σb). FS-202 adds Yld89 behind the same interface; FS-203 builds the general return mapping on it. An outline: the lane's Preparation session details the interface, writes the scaffold and fixes the criteria with FS-200's values before the task becomes Ready.

**Requirements:** R-MAT-02 (Hill48 from r-values or from yield stresses).

**Owned paths:** `crates/formsim-material/` (detailed with the scaffold).

**Contracts:** none.

**Theory:** `docs/theory/material.md`, the yield-function and Hill48 sections that FS-200 writes.

**Interface:** detailed before Ready.

**Pitfalls:**
- Hill48 from r-values with σ0 = 1: G = 1/(1 + r0), H = r0/(1 + r0), F = H/r90, N = (F + G)(1 + 2r45)/2. The shear term uses tensor σ12.
- Gradient and second-derivative checks use FS-017's per-entry comparison, not `check_jacobian`'s single scale (FS-006, note 12).

**Out of scope:** Yld89 (FS-202); the return mapping (FS-203).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Hill48 from BH250's r-values (1.12, 0.88, 1.34) gives 2H = 1.056604, F + H = 0.922557 and 2N = 2.390031 (Hill 1948; computed in the planning, confirmed by FS-200) within 1e-6 relative
- [ ] #2 The same Hill48 gives σ45/σ0 = 1.10838, σ90/σ0 = 1.04113 and σb/σ0 = 1.07461 within 1e-5 relative, and Hill48 built from those yield stresses gives back the r-values
- [ ] #3 n·σ = σ̄ within 1e-14 relative for 1000 random stresses (SplitMix64 seed 1), and n at (1, 0, 0) is (1, -r0/(1 + r0), 0) = (1, -0.528302, 0)
- [ ] #4 The gradient and the second derivative match central differences entry by entry (FS-017's rule) at 100 random stresses
- [ ] #5 Von Mises behind the interface gives FS-104's cases A to F bit for bit as before
- [ ] #6 cargo xtask check passes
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
2026-12-23 · Opus 5.5 (orchestrator) · From FS-017's review (#17, merged as d95ecdb): the per-entry check is FdOptions { scale: FdScale::Entry, atol, .. }, with atol above the rounding of the finite differences (FdScale::Entry's doc comment; for f from an iterative solve, the error is about the solver's tolerance over h). A Voigt Vec3 does not record whether it holds a stress or a strain, so Stress2::from_voigt(&strain.to_voigt()) compiles and takes γ12 as σ12: keep Voigt vectors inside the matrix code.
<!-- SECTION:NOTES:END -->
