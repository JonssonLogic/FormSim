---
id: FS-211
title: >-
  Fast mode: the drill treatment, the BWC correction, the constant assumed shear
  and physical stabilization, with M1's element as its BLT variant
status: To Do
assignee: []
created_date: '2026-12-13T18:08:39Z'
updated_date: '2027-01-02T12:43:02Z'
labels:
  - tier-a
  - lane-element
  - numerics
milestone: m-2
dependencies:
  - FS-105
  - FS-203
  - FS-210
ordinal: 211000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ADR-0006's fast mode in `formsim-element`, upgraded from M1 as the M2 sections of `docs/theory/shell.md` give it (FS-210, merged as 24d04cf): the warped geometry (J, det J, the hourglass vector γ = τ/4, the exact derivatives h,x̂ and h,ŷ, the fibre tilts at the corners); the BWC warping correction of the curvature rates; the drill treatment of warped elements (the rigid spin removed and the fibre rotation, with its transpose on the forces); the constant part of Dvorkin and Bathe's assumed transverse shear in place of BT's shear; and Belytschko and Leviathan's physical stabilization, with six resultants, in place of BLT's hourglass control. M1's element stays as the fast mode's BLT variant, exactly as M1 computes it (BT shear, no BWC term, no drill treatment, BLT's hourglass control with rm, rb and rw), chosen by an explicit option. On ARCHITECTURE.md's critical path (FS-106 → FS-211 → FS-224).

**The split:** the original FS-211 held both modes, and its Pitfalls asked the Preparation session to split it. This task is the fast mode. FS-297 is the accurate mode (2×2 Gauss points, the full assumed shear, one thickness per element) with Gauss–Lobatto points through the thickness; it builds on this task's geometry, treatment, BWC term and generalized rates.

**Existing projects keep M1's element.** A project file of version 0 means M1's element (ADR-0009: a default changed later must not change what an existing project means), so `ShellParams::new(nip, rm, rb, rw)` keeps its meaning, the BLT variant, and formsim-api's run, FS-105's tests and the M1 dome are unchanged. The physical variant gets its own constructor. How a project selects the physical variant or the accurate mode is open point 7's contract work, which comes with the owner's decision on how M2's settings reach the facade.

**Requirements:** R-MAT-01 (the element's layers), R-QA-01 (patch tests and the twisted beam; the obstacle course follows in FS-303).

**Owned paths:** `crates/formsim-element/` (its `src/`, `tests/` and `benches/`); `CHANGELOG.md`.

**Contracts:** none. `ShellParams::new` keeps its signature and meaning; the new items are additions to formsim-element's API.

**Theory:** `docs/theory/shell.md#m2-the-two-quadrilateral-modes`, `#warped-geometry`, `#the-bwc-warping-correction`, `#the-drill-treatment-of-warped-elements`, `#assumed-transverse-shear` (its constant part), `#physical-stabilization`, `#the-fast-mode`, `#tests-of-the-m2-elements`, `#m2-reference-values`, and the M2 Pitfalls.

**Interface:** the implementer designs it (tier A), within these rules:

- `ShellParams` holds the fast mode's variant, physical or BLT, as an explicit choice (an enum, not a flag hidden in the coefficients); `ShellParams::new(nip, rm, rb, rw)` gives the BLT variant as today, and a new constructor gives the physical variant, which has no coefficients.
- `ElementStates` holds six stabilization resultants per element for the physical variant (Qᵐx, Qᵐy, Qᵇx, Qᵇy, Qˢx, Qˢy) and BLT's five for the BLT variant; `step` checks that the states fit the parameters, as it checks the NIP today.
- The pieces that the chapter's reference values name are public, so that the tests reach them: the warped geometry (the six sums, j1, j2, det J at a point, γ, h,x̂ and h,ŷ, the tilts tx and ty, Bᶜ1 and Bᶜ2), the drill treatment (Ω and the treated velocities, and the transpose of the forces), the rates (Dᵐ, κ̇ with the BWC term, γ12 to γ23, γ̇0, q̇ᵐ, q̇ᵇ, q̇ˢ), and the stabilization (Hxx, Hyy, Hxy, Km, Kb, ksx, ksy, the forces of the resultants).
- The mesh pass `step` keeps its signature and its guarantees: bit-identical results for any number of threads, the order of its checks, a failed element's outputs.

**The work, in order:**

1. The warped geometry and the BWC vectors, tested against the chapter's table.
2. The drill treatment and its transpose, tested by the treated velocities of the test velocity, the zero moment about ẑ of the mapped forces, and the power of the mapped forces on the nodal velocities against that of f̄ and m̄ on the treated velocities.
3. The rates of the fast mode from the treated velocities: Dᵐ, κ̇ with the BWC term, the constant assumed shear γ̇0, and q̇ᵐ, q̇ᵇ and q̇ˢ.
4. The physical stabilization: H with J0, Km, Kb, ks, the resultants in rate form with t = tn and the midpoint geometry, the forces at xn+1, and ΔEhg with the mean resultants.
5. The fast mode's step (shell.md#the-fast-mode, steps 1 to 7) in `step`, selected by `ShellParams`; the BLT variant is M1's code path, unchanged.
6. The tests of the criteria, including the linear stiffness of the twisted beam by central differences of `step` (ε = 10⁻⁸), its drilling springs and a dense solve (nalgebra is in the workspace; add it as a dev-dependency of formsim-element if the tests need it). Put these helpers (the linear stiffness by central differences, the assembly, the static solve with drilling springs, the rank) in a test module that FS-297, FS-212 and FS-213 reuse.
7. The benchmark `benches/step.rs` for both variants: the BLT variant before and after, and the physical variant.
8. `CHANGELOG.md`, under "Unreleased", "### Added": formsim-element's fast mode with the BWC correction, the drill treatment of warped elements, the assumed transverse shear and the physical stabilization of Belytschko and Leviathan; M1's element stays available as the BLT variant (FS-211).

**Pitfalls:** the chapter's M2 Pitfalls, in particular:

- The treated velocities go into every rate, and the transpose of the treatment onto every force; a rate from the raw velocities makes a warped element resist a rigid spin.
- The tilts use det J at the corner, not det J0; the BWC vectors use A² of the centre.
- γ = τ/4: with τ, the generalized rates are four times and the stiffness sixteen times too large.
- The edges 1→2 and 4→3 run along +ξ, 1→4 and 2→3 along +η; γ12 carries the weight (1 − η) and γ43 the weight (1 + η).
- The physical stabilization uses the elastic moduli (open point 3) and H with J0 (open point 9).
- The twisted beam is a static test, and a mesh with six degrees of freedom per node is singular about its normals: it needs drilling springs (10⁻⁸ times the largest rotational diagonal entry, about the mean nodal normal); explicit runs need none.
- The patch tests, the rank and the twisted beam miss some errors in the nonconstant fields (shell.md, "Tests of the reference values"): the unit values and the constant shear state catch them.
- Ehg can be slightly negative when elements thin.
- M1's tests pin M1's element: they run against the BLT variant unchanged. A test that cannot keep its behaviour retires only with an ADR that names it.

**Open before Ready:** the owner's decision on the chapter's open point 10 (the tolerances and procedures below are its recommended option), and on whether this task waits for the material lane (FS-203, see the note of 2027-01-02).

**Out of scope:** the accurate mode and Gauss–Lobatto points (FS-297); the C0 triangle (FS-212); the mass and time step of every element type (FS-213; the quadrilateral's stay M1's); the project file's fields for the mode and the variant (open point 7's contract tasks); the tangent (FS-301); anisotropic materials in the layers (FS-203).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 On the reference element, the warped geometry and the BWC values of docs/theory/shell.md#m2-reference-values agree within 1e-12 relative, or to the printed digits where fewer are given: the six sums, A/4, j1, j2, det J at the corners, γ, Bᶜ1, Bᶜ2, tx, ty, and κ̇ of a unit spin without the treatment
- [ ] #2 For the chapter's test velocity, Ω, θ̄z, θ̄x, θ̄y, Dᵐ, κ̇ (BWC term, treated), γ12, γ43, γ14, γ23, γ̇0, q̇ᵐ, q̇ᵇ and q̇ˢ agree with the table within 1e-12 relative, and the BLT variant gives the table's M1 κ̇ and BT shear within 1e-12 relative
- [ ] #3 Hxx, Hyy and Hxy (with J0), Km, Kb, ksx and ksy at t = 1 mm and 0.8 mm agree with the table within 1e-12 relative
- [ ] #4 For the rigid motions of FS-105's criteria 3 and 4 applied to the warped reference element, every strain increment and every generalized rate of the physical stabilization is 0 within 1e-14 absolute after the treatment; with random velocities, stresses and resultants (SplitMix64 seed 1), the nodal forces after the transpose have zero net force and zero net moment about the centroid, drilling moments included, within 1e-12 of the largest nodal value, and their power equals A [f̂·Dᵐ − m̂·κ̇ + κ(f̂31 γ̇31 + f̂23 γ̇23)] + Qᵐ·q̇ᵐ + Qᵇ·q̇ᵇ + Qˢ·q̇ˢ with the treated rates (shell.md#the-fast-mode) within 1e-12 relative
- [ ] #5 The constant shear states w = a x̂ + b ŷ with θ = 0 give γ̇0 = (a, b) within 1e-12 on the warped reference element; the Kirchhoff modes w = x², xy and y² with their Kirchhoff rotations give γ̇0 = 0 within 1e-12, where the BLT variant gives the chapter's BT values to the printed digits
- [ ] #6 The physical variant's linear stiffness of one warped element (central differences of step) has rank 14 of 24, its null space spanned by the six rigid-body modes and the four nodal rotations about the corner normals
- [ ] #7 MacNeal and Harder's membrane and bending patch tests pass in the physical variant with FS-105's procedure (the exact field times s = 1e-6 imposed in one increment): stresses and moments within 1e-6 relative of s times σx = σy = 1333.333333, τ = 400, mx = my = 1.111111111e-7 and mxy = 3.333333333e-8 in every element, transverse shear strains within 1e-6 of the largest nodal rotation, and at each inner node the net force within 1e-9 of the largest nodal force (membrane) and the net moment within 1e-8 of the largest nodal moment (bending)
- [ ] #8 Twisted beam, physical variant, static, with the linear stiffness by central differences of step (ε = 1e-8) and drilling springs of 1e-8: the tip values agree within 1e-4 relative with 0.00534391 and 0.00160524 (t = 0.32, P = 1) and 0.0051091 and 0.00125504 (t = 0.0032, P = 1e-6), and lie within 10 % of MacNeal and Harder's 5.424e-3, 1.754e-3, 5.256e-3 and 1.294e-3; springs of 1e-6 and 1e-10 instead change them by less than 1e-9 relative at t = 0.32 and 1e-6 relative at t = 0.0032
- [ ] #9 The BLT variant is M1's element: ShellParams::new keeps its signature and meaning, every test of FS-105 passes unchanged against it, and formsim-api's run and the M1 dome's checks give the same results as before
- [ ] #10 The physical variant keeps its six resultants in ElementStates between steps, in rate form with t = tn and the midpoint geometry (a two-step test against the formulas), and reports ΔEhg of shell.md#physical-stabilization as its hourglass energy
- [ ] #11 The verifier's independent values (tools/refcalc/fs_211_*.py: the treated rates, the stabilization's resultants and forces, and the fast mode's nodal forces on a rotated, warped element) match within 1e-12 relative
- [ ] #12 The mesh pass on a warped 64 × 64 mesh with random velocities (seed 1), plastic, gives bit-identical forces, states, Δte and hourglass energies in rayon pools of 1, 2, 3, 7 and 16 threads, in both variants
- [ ] #13 The pull request reports benches/step.rs before and after for the BLT variant, and for the physical variant
- [ ] #14 CHANGELOG.md has the description's line; cargo xtask check passes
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
2026-12-23 · Opus 5.5 (orchestrator) · From FS-102 (#18, merged as ad9c8d4; ADR-0010 accepted): the MESH record stores neither the integration rule nor the ζk. The Lobatto option needs them as an appended array (compatible, but a contract change: label contract).

2027-01-02 · Opus 5.5 (orchestrator) · Detailed from the chapter (#48, 24d04cf) and split: the fast mode here, the accurate mode with Gauss-Lobatto points in FS-297. Tier A: no scaffold. Before Ready: the owner's decision on open point 10 (the criteria use its recommended option) and on the dependency on FS-203. For the owner: FS-211 depends on FS-203 (the material's general return mapping) because the plan had the element call it with Hill48 and Yld89; that puts the whole material lane (FS-200, FS-201, FS-203) in front of the critical path. Recommended: drop FS-203 from FS-211's dependencies, keep the layers on von Mises as in M1, and let FS-203 make the element call the general return mapping once both are done.
<!-- SECTION:NOTES:END -->
