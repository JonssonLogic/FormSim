---
id: FS-203
title: >-
  General return mapping (CPPM) with line search, consistent tangent and
  substepping
status: To Do
assignee: []
created_date: '2026-12-13T18:08:28Z'
updated_date: '2026-12-23T00:25:27Z'
labels:
  - tier-a
  - lane-material
  - numerics
milestone: m-2
dependencies:
  - FS-201
  - FS-202
  - FS-017
ordinal: 203000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The closest-point return mapping for any yield function behind FS-201's interface, in `formsim-material`: Newton's method on the full residual with a line search, the consistent (algorithmic) tangent that the implicit springback needs (FS-301), and substepping for large increments. The shell element of FS-211 calls it with Hill48 and Yld89. An outline: the lane's Preparation session details it before Ready.

**Requirements:** R-MAT-01 (plane-stress elastoplasticity with anisotropic criteria).

**Owned paths:** `crates/formsim-material/` (a new module; detailed before Ready).

**Contracts:** none.

**Theory:** `docs/theory/material.md`, the CPPM section that FS-200 writes.

**Interface:** detailed before Ready.

**Pitfalls:**
- The tangent check compares entry by entry (FS-017); a wrong small coupling term passes a check with one scale (FS-006, note 12).
- Never accept an unconverged result: after the substeps run out, return an error with the input state.

**Out of scope:** material axes (FS-207); the element tangent (FS-301).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 One step with E 207000 MPa, ν 0.28, σy = 286.57 + 500 ε̄p, from a virgin state with Δε = (0.004, -0.001, 0.003): the trial stress is (835.546875, 26.953125, 242.578125) MPa, exact in binary, within 1e-12 relative; Yld89 (M = 6, BH250) gives σ = (283.5022, 55.0488, 78.7489) MPa, Δλ = 0.00304698 and Δε33 = -0.00228037; Hill48 gives σ = (291.2395, 69.9659, 79.7244) MPa, Δλ = 0.00304512 and Δε33 = -0.00223222 (computed in the planning, confirmed by FS-200); the stresses within 1e-4 MPa absolute and Δλ and Δε33 within 1e-8 absolute, because the planning printed them to four and eight decimals (FS-200 prints more digits and may tighten this)
- [ ] #2 Von Mises through the general return mapping reproduces FS-104's cases A to F within 1e-12 normwise
- [ ] #3 The consistent tangent matches central differences of the update entry by entry (FS-017's rule) for elastic, plastic and table-crossing steps of all three criteria
- [ ] #4 A random-path convergence map passes: 10 000 random strain paths (SplitMix64 seed 1) converge with the line search and the substepping, and none is accepted unconverged
- [ ] #5 cargo xtask check passes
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-22 · Opus 5.5 (orchestrator) · FS-104's review left input checks for the corrector (negative ε̄pn, overflow, constants that overflow, steep segments at f64 precision) in FS-258. They apply to the general return mapping too; decide at the detailing whether FS-203 takes them over.

2026-12-23 · Opus 5.5 (orchestrator) · From FS-017's review (#17, merged as d95ecdb): the per-entry check is FdOptions { scale: FdScale::Entry, atol, .. }, with atol above the rounding of the finite differences (FdScale::Entry's doc comment; for f from an iterative solve, the error is about the solver's tolerance over h). A Voigt Vec3 does not record whether it holds a stress or a strain, so Stress2::from_voigt(&strain.to_voigt()) compiles and takes γ12 as σ12: keep Voigt vectors inside the matrix code.
<!-- SECTION:NOTES:END -->
