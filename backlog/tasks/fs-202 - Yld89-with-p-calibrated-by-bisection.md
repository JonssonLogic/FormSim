---
id: FS-202
title: Yld89 with p calibrated by bisection
status: To Do
assignee: []
created_date: '2026-12-13T18:08:26Z'
updated_date: '2026-12-13T18:09:44Z'
labels:
  - tier-a
  - lane-material
  - numerics
milestone: m-2
dependencies:
  - FS-201
ordinal: 202000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Barlat and Lian's (1989) Yld89 criterion in `formsim-material`, behind FS-201's interface: the constants a, c and h from the r-values, p calibrated by bisection on r45, the exponent M (6 for steels, 8 for aluminium), and the gradient and second derivative. FS-603's earing test compares it with Hill48 later. An outline: the lane's Preparation session details it before Ready.

**Requirements:** R-MAT-02 (Barlat Yld89).

**Owned paths:** `crates/formsim-material/` (a new module; detailed before Ready).

**Contracts:** none.

**Theory:** `docs/theory/material.md`, the Yld89 section that FS-200 writes.

**Interface:** detailed before Ready.

**Pitfalls:**
- The bisection for p must bracket the root and state its tolerance; p does not follow from a closed form.
- High exponents: evaluate |K1 ± K2|^M in a scaled form, or large stresses overflow and small ones lose digits.
- Gradient and second-derivative checks use FS-017's per-entry comparison (FS-006, note 12).

**Out of scope:** Yld2000-2d (phase 2); the return mapping (FS-203).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Yld89 for BH250 with M = 6 has a = 0.899942, c = 1.100058, h = 0.960498 and p = 0.904851, and p = 0.919304 with M = 8 (Barlat and Lian 1989; computed in the planning, confirmed by FS-200), within 1e-6 relative
- [ ] #2 σθ/σ0 at θ = 0°, 15°, 30°, 45°, 60°, 75° and 90° is 1, 1.01676, 1.05505, 1.08350, 1.07854, 1.05396 and 1.04113, and rθ is 1.12, 1.05289, 0.92399, 0.88, 1.00459, 1.22572 and 1.34, within 1e-5 absolute (the values are printed to five decimals, which round to 5e-6; FS-200 prints more digits and may tighten this)
- [ ] #3 Equibiaxial σb/σ0 = 1.03718 and rb = 0.78520; plane strain σy/σx = 0.53101 and σx/σ0 = 1.13592; pure shear τ/σ0 = 0.60790; each within 1e-5 absolute, for the same reason
- [ ] #4 At σ = (300, 100, 50) MPa, σ̄ = 278.2611 MPa within 1e-6 relative and n = (0.900810, -0.127219, 0.414801) within 1e-6 absolute per component (the printed digits round to 5e-5 MPa and 5e-7)
- [ ] #5 Consistency: M = 2 reproduces Hill48 within 1e-12 relative at 1000 random stresses; isotropic constants give τ/σ0 = 0.55836 with M = 6 and 0.57735 with M = 2, within 1e-5 absolute (five decimals); n·σ = σ̄ within 1e-14 relative
- [ ] #6 The gradient and the second derivative match central differences entry by entry (FS-017's rule) at 100 random stresses
- [ ] #7 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Public items documented; the theory chapter updated if a formula changed
- [ ] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->
