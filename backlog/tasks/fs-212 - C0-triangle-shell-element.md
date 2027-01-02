---
id: FS-212
title: C0 triangle shell element
status: To Do
assignee: []
created_date: '2026-12-13T18:08:41Z'
updated_date: '2027-01-02T12:43:03Z'
labels:
  - tier-b
  - lane-element
  - numerics
milestone: m-2
dependencies:
  - FS-211
ordinal: 212000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The three-node shell element with one-point quadrature of Belytschko, Stolarski and Carpenter (1984) in `formsim-element`, as `docs/theory/shell.md#the-c0-triangle` gives it (FS-210, merged as 24d04cf): the frame from the edge 1→2 with local coordinates from the centroid; 2A, B1 and B2 of the linear shape functions; constant rates, with the transverse shear of the linear fields at the centroid and the correction that removes what a constant curvature puts into it (open point 6: the form derived in the chapter); NIP layers and the transverse shear stresses at the centroid; the forces from the power, the shear forces with the curvature term; no hourglass control; and the validity rule of open point 11. A mesh pass over three-node elements with the guarantees of `step`. Three nodes define a plane (ẑI = 0), so there are no warping terms, no BWC term and no drill treatment.

**Requirements:** R-QA-01 (patch tests and the twisted beam), R-MAT-01 (the element's layers).

**Owned paths:** `crates/formsim-element/` (its `src/`, `tests/` and `benches/`); `CHANGELOG.md`.

**Contracts:** none. The three-node element type of the mesh, the results file and the explicit solver comes with open point 7's contract tasks; this task gives formsim-element the element and its mesh pass.

**Theory:** `docs/theory/shell.md#the-c0-triangle`, `#tests-of-the-m2-elements`, `#m2-reference-values` (the triangles' twisted-beam values), and the Pitfalls.

**Interface:** the scaffold gives it, written after FS-211 merges, because the triangle uses FS-211's `ShellParams` and states of the same kind. Rules for the scaffold:

- a mesh pass for triangles over `&[[NodeId; 3]]`, with the guarantees of `step`: bit-identical results for any number of threads, the order of its checks, a failed element's outputs;
- the triangle's state: NIP layer states and (σ31, σ23) at the centroid, and the thickness; no hourglass resultants;
- public pieces for the tests: the frame, 2A, B1 and B2, the rates with the transverse shear split into its two parts, the shear matrix S, and the validity check;
- the test helpers of FS-211 (the linear stiffness by central differences, the static solve with drilling springs, the rank) reused, not copied.

**Test shapes:** the equilateral triangle (0, 0, 0), (1, 0, 0), (1/2, √3/2, 0), the right triangle (0, 0, 0), (1, 0, 0), (0, 1, 0) and the obtuse triangle (0, 0, 0), (1, 0, 0), (0.8, 0.25, 0): the shapes of the chapter's time-step table, which FS-213 uses too.

**CHANGELOG.md**, under "Unreleased", "### Added": formsim-element's C0 triangle shell element of Belytschko, Stolarski and Carpenter, with one-point quadrature (FS-212).

**Pitfalls:**

- The frame comes from the edge 1→2, not from the diagonals.
- K̇ carries κ̇xy/2 off its diagonal: κ̇xy is the engineering rate (the third Voigt component), K̇ the curvature tensor.
- The shear forces include the curvature term: S is the matrix of the whole shear rate. Forces from the first part alone fail the power check.
- 2A is positive for an inverted triangle too; the validity rule compares the normal at xn+1 with ê3 at xn.
- One free triangle has rank 8 of 18, with one spurious bending mode that does not survive assembly: two triangles that form a square have rank 14 of 24. No hourglass control.
- The twisted beam's triangles need drilling springs of 10⁻¹⁴: their drilling rotations are stiff only through the angles between neighbours. At t = 0.0032, springs of 10⁻⁸ change the tip values by several per cent.

**Open before Ready:** FS-211 done; the scaffold; the owner's decisions on the chapter's open points 10 (the criteria use its recommended tolerances, with the triangles' own bound of 15 % in the twisted beam) and 11 (the criteria use the recommended rule (a)).

**Out of scope:** the triangle's mass, rotary inertia and time step (FS-213); the three-node element type in the mesh, the results file and the explicit solver (open point 7's contract tasks); the comparison with Belytschko, Stolarski and Carpenter (1984) once the owner has fetched it (open point 6).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 For a triangle and its copy rotated by 0.7 rad about (1, 2, 3)/√14 and translated by (10, −5, 3) (FS-105's rotated copy), ê1 lies along the edge 1→2, ê3 along (x2 − x1) × (x3 − x1) and ê2 = ê3 × ê1, and 2A, B1, B2 and the local coordinates from the centroid equal the unrotated triangle's within 1e-13 relative; ΣI BaI = 0, B1I x̂I = 1, B1I ŷI = 0, B2I x̂I = 0 and B2I ŷI = 1 within 1e-14 absolute
- [ ] #2 On the equilateral, right and obtuse triangles of the description and a rotated, scaled copy of the obtuse one, the curvature part of the shear, (1/12A) Σe (deᵀ K̇ de)(de,ŷ, −de,x̂), equals (B1I qI, B2I qI) with qI = ½ x̂Iᵀ K̇ x̂I for random constant K̇ (SplitMix64 seed 1) within 1e-12 relative
- [ ] #3 The Kirchhoff modes w = x², xy and y² with their Kirchhoff rotations give γ̇ = 0 within 1e-12, where the linear fields' part alone does not; the rigid motions of FS-105's criteria 3 and 4 applied to a triangle give strain increments of 0 within 1e-14 absolute; the constant shear states w = a x̂ + b ŷ with θ = 0 give γ̇ = (a, b) within 1e-12
- [ ] #4 With random velocities and stresses (SplitMix64 seed 1), the nodal forces have zero net force and zero net moment within 1e-12 of the largest nodal value, and their power equals A [f̂·Dᵐ − m̂·κ̇ + κ(f̂31 γ̇31 + f̂23 γ̇23)] within 1e-12 relative
- [ ] #5 The linear stiffness of one triangle (central differences of the mesh pass) has rank 8 of 18, its null space spanned by the six rigid-body modes, the three nodal rotations about ê3 and one bending mode; two triangles that form a square have rank 14 of 24
- [ ] #6 MacNeal and Harder's membrane and bending patch tests pass on the patch of triangles (each quadrilateral split along its diagonal from its first node) as in FS-211's criterion 7, at the centroid of every triangle
- [ ] #7 Twisted beam of triangles (each cell split along its diagonal from its first node), static, with FS-211's procedure and drilling springs of 1e-14: the tip values agree within 1e-4 relative with 0.00573757 and 0.00157200 (t = 0.32) and 0.00521036 and 0.00127616 (t = 0.0032), and lie within 15 % of MacNeal and Harder's values; springs of 1e-12 and 1e-16 instead change them by less than 1e-8 relative at t = 0.32 and 2e-5 relative at t = 0.0032
- [ ] #8 Validity: a triangle whose (x2 − x1) × (x3 − x1) at xn+1 has a component ≤ 0 along ê3 at xn fails, the inverted triangle and the collapsed one both, as a quadrilateral with a corner Jacobian ≤ 0 does (FS-105's criterion 12), and the mesh pass reports the lowest failing element; a triangle whose normal lies along the global X axis, and one rotated rigidly by 0.5 rad about an in-plane axis in one step, do not fail
- [ ] #9 The verifier's independent values (tools/refcalc/fs_212_*.py: the rates, the resultants and the nodal forces of a rotated triangle) match within 1e-12 relative
- [ ] #10 The mesh pass on a 64 × 64 mesh of squares split into triangles, with random velocities (seed 1), plastic, gives bit-identical forces and states in rayon pools of 1, 2, 3, 7 and 16 threads; the pull request reports benches/step.rs for it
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
