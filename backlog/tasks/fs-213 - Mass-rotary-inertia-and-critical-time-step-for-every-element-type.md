---
id: FS-213
title: Mass, rotary inertia and critical time step for every element type
status: To Do
assignee: []
created_date: '2026-12-13T18:08:42Z'
updated_date: '2027-01-02T12:43:38Z'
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
The lumped mass, the rotary inertia and the element time step of the C0 triangle (FS-212) in `formsim-element`, as `docs/theory/shell.md#mass-and-time-step-of-every-element-type` gives them: nodal mass ρ t0 A0/3; rotary inertia α m with α = max(t0²/12, A0/4) (open point 8); and Δte = Ls/c with Ls = 2A/max(L1, L2, L3), the current A and the 3-D edge lengths at xn+1. The triangles' mesh pass returns Δte as `step` does. The quadrilateral keeps M1's rules in both variants of the fast mode (and in FS-297's accurate mode). Then the check of the rules against the eigenvalues: the highest frequency of free elements and small meshes, with the lumped mass and the rotary inertia, against the chapter's table, which shows that the step at factor 0.9 is stable on meshes.

**Requirements:** R-EXP-01 (the time step behind the energy monitoring), R-QA-01.

**Owned paths:** `crates/formsim-element/` (its `src/` and `tests/`); `CHANGELOG.md`.

**Contracts:** none.

**Theory:** `docs/theory/shell.md#mass-and-time-step-of-every-element-type`, `#mass-and-rotary-inertia`, `#time-step`, and `#m2-reference-values` (time step and mass).

**Interface:** the scaffold gives it, written after FS-212 merges.

**The eigenvalue check:** the highest ω of K φ = ω² M φ, with K the linear elastic stiffness by central differences of the mesh pass (FS-211's helper), M the lumped mass with the rotary inertia, free boundaries, E = 207 000 MPa, ν = 0.28, steel density; reported as ω Ls/c with the smallest Ls of the mesh, at t/a = 0.001 and 0.1. The meshes are those of the chapter's table: a single unit square; the three triangles of FS-212's description; n × n unit squares (n = 2 and 4) with the nodes (i, j, 0); 2 × 2 parallelograms at 45° with the nodes (i + j, j, 0); the square meshes split into triangles along each square's diagonal from its first node; and the 4 × 4 mesh on the saddle z = 0.2 (x − 2)(y − 2). The step at factor 0.9 is stable while ω Ls/c < 2/0.9 = 2.222.

**CHANGELOG.md**, under "Unreleased", "### Added": the C0 triangle's lumped mass, rotary inertia and critical time step (FS-213).

**Pitfalls:**

- The time step uses the current geometry, the mass and the rotary inertia the initial one (t0 and A0), as in M1.
- The triangle's rotary inertia uses A0/4, not the quadrilateral's A0/8 (open point 8).
- Ls of a triangle is 2A/max L, its smallest altitude; the quadrilateral's A/max L would halve its step.
- A single free element may exceed 2.222 (the exception in explicit.md#central-differences); only meshes of more than one element must stay below it.

**Open before Ready:** FS-212 done; the scaffold.

**Out of scope:** mass scaling (FS-232); the explicit solver's use of triangles (open point 7's contract tasks); the accurate mode's column of the table, which equals the fast mode's on these parallelogram meshes (FS-297's criterion 3).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 For the chapter's reference triangle (nodes 1, 2 and 3 of the reference element) with ρ = 7.85e-9 t/mm³ and c = 5349080.22333455 mm/s: A, max L, Ls, Δte, α, me and the nodal m and I at t0 = 1 mm and 0.8 mm agree with shell.md#m2-reference-values within 1e-12 relative
- [ ] #2 The reference quadrilateral's values of the same table hold for both variants of the fast mode within 1e-12 relative, and FS-105's mass and time-step tests pass unchanged
- [ ] #3 The triangles' mesh pass returns Δte = Ls/c at xn+1, equal bit for bit to the triangle's time-step function; a triangle deformed between steps changes its Δte but not its nodal mass or rotary inertia, which use t0 and A0
- [ ] #4 The highest frequency of the description's eigenvalue check, as ω Ls/c, agrees with shell.md's table within 5e-7 absolute (its printed digits) at t/a = 0.001 and 0.1: the single square 2.262742 = 2√(1 + ν) in both variants; the equilateral, right and obtuse triangles 2.4, 2.160346 and 2.260685; 2 × 2 and 4 × 4 unit squares 2.036280 and 2.013533 (physical variant) and 2.030812 and 2.010452 (BLT variant with rm = rb = rw = 0.05, the project default); the same meshes as triangles 2.072326 and 2.045424; 2 × 2 parallelograms at 45° 2.122569 (physical variant) and 2.106146 (BLT variant); every mesh of more than one element below 2/0.9
- [ ] #5 The warped 4 × 4 mesh on the saddle z = 0.2 (x − 2)(y − 2) gives ω Ls/c = 1.907328 at t/a = 0.001 in the physical variant, within 5e-7 absolute (tools/refcalc/fs_210_shell_m2.py, section 8)
- [ ] #6 CHANGELOG.md has the description's line; cargo xtask check passes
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
