---
id: FS-297
title: >-
  Accurate mode: 2×2 Gauss points with the full assumed shear and one thickness
  per element, and Gauss–Lobatto points through the thickness
status: To Do
assignee: []
created_date: '2027-01-02T12:34:26Z'
updated_date: '2027-01-02T12:43:35Z'
labels:
  - tier-a
  - lane-element
  - numerics
milestone: m-2
dependencies:
  - FS-210
  - FS-211
ordinal: 297000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ADR-0006's accurate mode in `formsim-element`, as the M2 sections of `docs/theory/shell.md` give it (FS-210, merged as 24d04cf): the membrane, bending and shear energies integrated at the 2×2 Gauss points, each with the weight det J there; the full assumed transverse shear of Dvorkin and Bathe, transformed with J(ξg, ηg); NIP layer states and the transverse shear stresses at each Gauss point; one thickness per element, from the area-weighted mean of the Gauss points' Δε33 (open point 5); and the forces from the power of the Gauss points, then the transpose of the drill treatment. It builds on FS-211's warped geometry, drill treatment, BWC term (which stays at the centre) and generalized rates. Also Gauss–Lobatto points through the thickness, an explicit option of both modes next to the Gauss points, which stay the default.

Split from FS-211 in the Preparation session of 2027-01-02 (FS-211's description says why).

**Requirements:** R-MAT-01 (the element's layers), R-QA-01 (patch tests and the twisted beam).

**Owned paths:** `crates/formsim-element/` (its `src/`, `tests/` and `benches/`); `CHANGELOG.md`.

**Contracts:** none; additions to formsim-element's API. The project file's fields for the mode and the thickness rule, and the results file's record of the rule and its points (the MESH record stores neither today, ADR-0010), are open point 7's contract tasks.

**Theory:** `docs/theory/shell.md#the-accurate-mode`, `#lobatto-points-through-the-thickness`, `#assumed-transverse-shear` (the full field), `#tests-of-the-m2-elements`, `#m2-reference-values`, and the M2 Pitfalls.

**Interface:** the implementer designs it (tier A), within these rules:

- `ShellParams` selects the mode (fast or accurate) and the thickness rule (Gauss or Gauss–Lobatto) as explicit choices; the existing constructor keeps its meaning (the fast mode's BLT variant with Gauss points).
- `ElementStates` of the accurate mode holds, at each of the four Gauss points, the NIP layer states and (σ31, σ23), and one thickness per element; no stabilization resultants.
- The accurate mode's rates at a Gauss point (det J, h,x̂, h,ŷ, Dᵐ, κ̇, γ̇) and the Lobatto rule's points and weights are public, so that the tests reach the chapter's values.
- `step` keeps its signature and guarantees (bit-identical for any number of threads, the order of its checks, a failed element's outputs).

**The work, in order:**

1. Gauss–Lobatto points and weights for NIP 3 to 9 (the roots of P′NIP−1 by Newton's method, the weights of the chapter), and the option in `ShellParams`, used by the layer update, the thickness and the resultants of both modes.
2. The accurate mode's rates at a Gauss point: Dᵐ(g) = Dᵐ0 plus the nonconstant membrane field, κ̇(g) = κ̇0 (with the BWC term) plus the nonconstant bending field, γ̇(g) from the covariant interpolation transformed with J(ξg, ηg); h,x̂ and h,ŷ with det J at the point.
3. The layers and the transverse shear stresses at each Gauss point, the thickness per element (tn+1 = tn exp(Δε33)), and the resultants at each point with tn+1.
4. The forces from the power of the Gauss points (the constant part with F = Σg wg f̂(g) and M = Σg wg m̂(g), the nonconstant Q recomputed at every step, the shear from (G1, G2)), then the transpose of the drill treatment; Ehg = 0.
5. The accurate mode in `step`, selected by `ShellParams`.
6. The tests of the criteria, and `benches/step.rs` with the accurate mode.
7. `CHANGELOG.md`, under "Unreleased", "### Added": formsim-element's accurate mode with 2×2 Gauss points and the assumed transverse shear, and Gauss–Lobatto points through the thickness as an option (FS-297).

**Pitfalls:**

- The BWC term stays at the centre: κ̇0 carries it, and the Gauss points add only the nonconstant fields.
- The shear at a Gauss point uses J(ξg, ηg), not J0 and not Jᵀ; all three pass the patch tests and change the twisted beam's tip values by less than 10⁻⁶, so only the constant shear state and the unit values at the Gauss point catch them.
- H and h,x̂, h,ŷ use det J at the point in the accurate mode (det J0 in the fast mode's stabilization).
- The weights are wg = det J(ξg, ηg), so Σg wg = A.
- The Q of the accurate mode are recomputed from the stresses at every step; they are not state.
- The thickness is one value per element: ẑk from tn at every Gauss point, the resultants with tn+1.
- The Gauss–Lobatto rule integrates polynomials only up to degree 2 NIP − 3 (Gauss: 2 NIP − 1).

**Open before Ready:** FS-211 done; the owner's decision on the chapter's open point 10 (the tolerances below are its recommended option).

**Out of scope:** the fast mode (FS-211); the C0 triangle (FS-212); the mass and time step (FS-213; the accurate mode keeps M1's rules); the project file's and the results file's fields (open point 7's contract tasks); the tangent (FS-301).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 At the Gauss point (−1/√3, −1/√3) of the reference element, for the chapter's test velocity, det J, h,x̂, h,ŷ, Dᵐ, κ̇ and γ̇ agree with docs/theory/shell.md#m2-reference-values within 1e-12 relative
- [ ] #2 The constant shear states w = a x̂ + b ŷ with θ = 0 give γ̇ = (a, b) at all four Gauss points of the warped reference element within 1e-12
- [ ] #3 With an elastic material, the accurate mode's linear stiffness equals the fast mode's (physical variant) within 1e-10 of the largest entry on a skewed, warped parallelogram, and on the reference element their largest difference is 3.2 % of the largest entry, to the printed digits
- [ ] #4 The accurate mode's linear stiffness of one warped element has rank 14 of 24 with the fast mode's null space; for the rigid motions of FS-105's criteria 3 and 4 applied to the warped reference element, every strain increment at every Gauss point is 0 within 1e-14 absolute after the treatment; with random velocities and stresses (SplitMix64 seed 1), the nodal forces have zero net force and zero net moment within 1e-12 of the largest nodal value, and their power equals Σg wg [f̂·Dᵐ − m̂·κ̇ + κ(f̂31 γ̇31 + f̂23 γ̇23)] at the Gauss points (shell.md#the-accurate-mode) within 1e-12 relative
- [ ] #5 MacNeal and Harder's membrane and bending patch tests pass in the accurate mode as in FS-211's criterion 7, at the four Gauss points of every element
- [ ] #6 Twisted beam in the accurate mode, with FS-211's procedure: the tip values agree within 1e-4 relative with 0.00534391, 0.00160524, 0.0051091 and 0.00125504, lie within 10 % of MacNeal and Harder's values, and springs of 1e-6 and 1e-10 instead of 1e-8 change them by less than 1e-9 relative at t = 0.32 and 1e-6 relative at t = 0.0032
- [ ] #7 The thickness is one value per element, tn+1 = tn exp(Δε33) with Δε33 = (1/A) Σg wg Δε33(g), checked on an element stretched unevenly; the accurate mode's state holds the NIP layers and (σ31, σ23) at each Gauss point, and its hourglass energy is zero
- [ ] #8 Gauss–Lobatto points and weights for NIP 3 to 9 agree with the chapter's table (Abramowitz and Stegun 1964, Table 25.6) within 1e-15 absolute, with Σ wk = 2 within 1e-15; the rule integrates polynomials up to degree 2 NIP − 3 exactly and not degree 2 NIP − 2; the layers, the thickness and the resultants of both modes use it when chosen, and the Gauss rule stays the default
- [ ] #9 The verifier's independent values (tools/refcalc/fs_297_*.py: the accurate mode's rates at the Gauss points and its nodal forces on a rotated, warped element, and the Lobatto rule) match within 1e-12 relative
- [ ] #10 The mesh pass on a warped 64 × 64 mesh with random velocities (seed 1), plastic, gives bit-identical forces, states and Δte in rayon pools of 1, 2, 3, 7 and 16 threads, in the accurate mode and with the Lobatto rule; the pull request reports benches/step.rs for the accurate mode
- [ ] #11 CHANGELOG.md has the description's line; cargo xtask check passes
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
