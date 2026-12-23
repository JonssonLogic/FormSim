---
id: FS-105
title: >-
  Element v0: the one-point BT shell with hourglass control, lumped mass and
  time step
status: Done
assignee:
  - '@implementer-a'
created_date: '2026-12-13T18:08:05Z'
updated_date: '2026-12-23T07:16:01Z'
labels:
  - tier-a
  - lane-element
  - numerics
milestone: m-1
dependencies:
  - FS-104
ordinal: 105000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The Belytschko–Lin–Tsay (BT) shell element of `docs/theory/shell.md` in `formsim-element`: the corotational frame from the diagonals, the strain rates at the midpoint configuration, NIP Gauss points through the thickness with FS-104's material, the resultants and nodal forces, the hourglass control of Belytschko, Lin and Tsay (1984) with the warping terms of their eq. B.11 and the conjugate moments, the lumped mass and rotary inertia, the element time step and the validity check. Also the pass over a whole mesh, in parallel, which the explicit loop (FS-106) calls each step: it writes each element's nodal forces into its own slots for `formsim_core::par::gather` and records failures per element. M1 builds the element without the BWC warping correction (FS-211, M2) and uses the element frame as the material frame (FS-207 brings ADR-0005's material frame).

**Requirements:** R-MAT-01 (the material integrated in the corotational frame), R-QA-01 (the single-element and patch-test rungs), R-EXP-02 (the mesh pass is bit-identical for any thread count).

**Owned paths:** `crates/formsim-element/` (all of it). Shared files (implementer.md's hard rules): the Cargo.toml lines and Cargo.lock for rayon and for criterion (a dev-dependency, ADR-0003, with its `[workspace.dependencies]` entry if no merged task has added it yet).

**Contracts:** none. FS-106 builds on the public API: after the merge, changes to it are named in the task that makes them.

**Theory:** `docs/theory/shell.md`, every section from "Nodal variables and element state" to "Pitfalls" (the BWC section only says what M1 leaves out); `docs/theory/material.md#conventions` (the element frame is the material frame in M1); `docs/theory/explicit.md#central-differences` (which configurations the loop passes in); ADR-0005 and ADR-0006. The hourglass control follows note 1 of FS-006: BLT 1984 with the (B.11) warping terms and the conjugate moments, without BWC; it uses the elastic E and G (note 8).

**Interface:** the implementer designs it; FS-106 needs, in some form:

```rust
/// Per-element parameters: NIP (3 to 9) and the hourglass coefficients rm, rb, rw. The
/// fields are private; `new` rejects a NIP outside 3..=9 and a coefficient that is negative
/// or not finite.
pub struct ShellParams { /* nip, rm, rb, rw */ }
impl ShellParams { pub fn new(nip: usize, rm: f64, rb: f64, rw: f64) -> Result<Self, ElementError>; }

/// The state of all elements: thickness, the in-plane stress and ε̄p at every integration
/// point (formsim_material::PointState), the transverse shear stresses and the five hourglass
/// resultants, in flat arrays indexed by element.
pub struct ElementStates { /* ... */ }

/// Lumped nodal masses (ρ t0 A0 / 4 per node per element) and rotary inertias.
pub fn lumped_mass(nodes: &[Vec3], elements: &[[NodeId; 4]], density: f64, t0: f64) -> (Vec<f64>, Vec<f64>);

/// Each element's Δte = Ls/c at the given nodes (shell.md#time-step), with c from the
/// elastic constants and the density. FS-106 calls it at x0 for the first step, and
/// FS-111 for the mesh preview; `step` returns the same values at x_{n+1}.
pub fn time_steps(nodes: &[Vec3], elements: &[[NodeId; 4]], elastic: &Elastic, density: f64, out: &mut [f64]);

/// One step for every element, in parallel: strain increments at the midpoint of x_n and
/// x_{n+1} from the half-step velocities, the material update, forces and moments at
/// x_{n+1} written to the element's four slots (6 components each, global axes), Δte at
/// x_{n+1} and the hourglass energy increment per element. A failure (a corner Jacobian
/// <= 0, a material error) is recorded per element; the result names the lowest failing
/// element, with the integration point for a material error.
pub fn step(/* elements, x_n, x_{n+1}, v, ω, Δt, material, density, params, states, outputs */) -> Result<(), ElementError>;
```

Gauss–Legendre points come from Newton's method on the Legendre polynomial (shell.md#through-thickness-integration), not from a table in the code; the tests compare them with shell.md's table.

**Benchmark:** a criterion benchmark of `step` on a 100 × 100 mesh with the BH250 curve, elastic and plastic, NIP 7; the pull request records the numbers as the baseline (FS-235).

**Pitfalls:** those of `docs/theory/shell.md#pitfalls`, and:
- Midpoint configuration for the rates, x_{n+1} for the forces, t_n for the heights ẑk, t_{n+1} for the resultants, t0 for the mass: a test catches each mix-up (rigid rotation, objectivity, bending).
- The third Voigt component of Dᵐ and κ̇ is the engineering shear 2d12, which FS-104's `Strain2::g12` expects; σ12 is the tensor component.
- The mesh pass writes only its own slots and per-element outputs; never accumulate into shared arrays, and report the lowest failing element so that the report does not depend on the thread count.
- No allocation inside the pass; the buffers are sized before it.
- Elastic tests: M1's material is von Mises with hardening, so a test makes it elastic with the flat table [(0, 10⁶), (1, 10⁶)] MPa, whose yield stress no point reaches.
- The tangent is not part of M1. Any derivative check compares entry by entry with `FdOptions { scale: FdScale::Entry, atol, .. }` from FS-017, with atol above the rounding of the finite differences, not with the default single scale (FS-006, note 12).

**Out of scope:** the BWC warping correction, the physical hourglass stabilization of Belytschko and Leviathan (1994), the 2×2 mode, the C0 triangle (FS-211 to FS-213); tangents (FS-301); mass scaling (FS-232); the material frame (FS-207).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Reference element of shell.md#reference-values: ê1, ê2, ê3, x̂, ŷ, ẑ (zw = -0.05), A = 2.895, B1, B2, τ, BB, max LI, Ls and CM, CB, CW at t = 1 mm and 0.8 mm within 1e-13 relative; ΣI BaI = 0, B1I x̂I = 1, B1I ŷI = 0, B2I x̂I = 0, B2I ŷI = 1, BaI hI = 0, τI x̂I = τI ŷI = ΣI τI = 0 within 1e-14 absolute
- [x] #2 Rotated copy (rotation by 0.7 rad about (1, 2, 3)/√14, translation (10, -5, 3)): the frame equals shell.md's ê1′, ê2′, ê3′, and x̂, ŷ, ẑ, A, B, τ and Ls equal the unrotated element's values, within 1e-13 relative
- [x] #3 Rigid motion of the warped reference element with ω̂Δt = (0.003, 0.01, 0.02) and v0Δt = (0.5, -0.2, 0.1): without the warping terms the membrane hourglass rates times Δt are (-0.002, 0.0006) within 1e-15 absolute; with them every hourglass rate and every strain increment (membrane, curvature, transverse shear) is 0 within 1e-14 absolute
- [x] #4 Rigid rotations by the Cayley transform (shell.md#which-configuration) with w = (0.3, -0.2, 0.5) and (0.003, 0.01, 0.02), plus a translation, give strain increments of 0 within 1e-14 absolute; a prestressed element, elastic through the flat table at 10⁶ MPa, rotated through 2π in 1000 such steps keeps its element-frame stresses and its thickness within 1e-9 relative (evaluated at x_{n+1} instead, the strain error is about Δθ²/2 = 2e-5 per step)
- [x] #5 Hourglass forces of the warped reference element with random resultants (SplitMix64 seed 1): net force and net moment about the centroid 0 within 1e-12 of the largest nodal value, and ΣI (f̂I·v̂I + m̂I·θ̂I) = Q·q̇ within 1e-12 relative for random velocities (shell.md#hourglass-control)
- [x] #6 Internal power with random stresses at every integration point and random nodal velocities: ΣI (f̂I·v̂I + m̂I·θ̂I) = A [f̂·Dᵐ - m̂·κ̇ + κ(f̂31 γ̇31 + f̂23 γ̇23)] within 1e-12 relative (shell.md#nodal-forces)
- [x] #7 Gauss–Legendre points and weights for NIP 3 to 9 equal shell.md's table (Abramowitz and Stegun 1964, Table 25.4) within 1e-15 absolute, with Σ wk = 2 within 1e-15; ShellParams::new rejects NIP 2 and 10, and a negative or NaN hourglass coefficient
- [x] #8 Patch tests on MacNeal and Harder's (1985) distorted five-element patch (0.24 × 0.12, interior nodes (0.04, 0.02), (0.18, 0.03), (0.16, 0.08), (0.08, 0.08), t 0.001, E 1e6, ν 0.25), each applied in one step with the scale s = 1e-6: the membrane field u = s·1e-3 (x + y/2), v = s·1e-3 (y + x/2) gives in every element, in global axes, σxx = σyy = (4000/3) s and σxy = 400 s within 1e-6 relative, and a net internal force at each interior node below 1e-9 of the largest nodal force; the rotations θx = ∂w/∂y, θy = -∂w/∂x of w = s·1e-3 (x² + xy + y²)/2 give in every element, in global axes, mxx = myy = (1/9)e-6 s and mxy = (1/30)e-6 s (shell.md's m̂ = -∫ẑσ dẑ) within 1e-6 relative
- [x] #9 Bending sign and integration: a uniform curvature increment κ = (κ, 0, 0) on a flat element, elastic through the flat table at 10⁶ MPa, gives m̂11 = -E t³ κ / (12 (1 - ν²)) and m̂22 = ν m̂11 within 1e-12 relative, for NIP 3 to 9
- [x] #10 Single element against the material point: a flat square held fixed (x_{n+1} = x_n = x0, so that only the velocities change), with v_I = (ε̇1 x0I, ε̇2 y0I, 0) and ω_I = (0, κ̇ x0I, 0), plastic over 20 steps (BH250 curve), gives at every integration point the stress and ε̄p of FS-104's update applied to Δt (Dᵐ + ζk tn/2 κ̇) with Dᵐ = (ε̇1, ε̇2, 0) and κ̇ = (κ̇, 0, 0), within 1e-12 relative (the stress normwise: the norm of the difference over the norm of the reference), and t_{n+1} = t_n exp(½ Σk wk Δε33,k)
- [x] #11 Mass and time step of the reference element with ρ = 7.85e-9 t/mm³ and t0 = 1 mm: me = 2.272575e-8 t, αe = 0.361875 mm², Ie = 8.22388078125e-9 t·mm², c = 5349080.223334549 mm/s and Δte = 2.331176058335199e-7 s (shell.md formulas, computed by the orchestrator), each within 1e-12 relative; time_steps at x_{n+1} equals the Δte that step returns, bit for bit; a square of side a = 2.5 mm gives A·BB = 2, τ = h, Ls = a, Δte = a/c, CM = rm E t/4, CB = rb E t³/96 and CW = rw κ G t³/(6a²), and under the twist w = kxy with k = 0.01, q̇ᵂ = k a² (shell.md), each within 1e-13 relative, a few ulps of the arithmetic
- [x] #12 Validity: an element with a corner Jacobian <= 0 at x_{n+1} (inverted, and non-convex) fails, and the mesh pass reports the lowest failing element; a material error is reported with its element and integration point
- [x] #13 The verifier's independent values (tools/refcalc/fs_105_*.py: strain rates, resultants, nodal forces and hourglass forces on a rotated, warped element, checked by the internal-power identity) match within 1e-12 relative
- [x] #14 The mesh pass on a 64 × 64 mesh with random velocities (seed 1), plastic, gives bit-identical forces, states, Δte and hourglass energies in rayon pools of 1, 2, 3, 7 and 16 threads
- [x] #15 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance tests pass, with the evidence in the pull request
- [x] #2 cargo xtask check is green
- [x] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [x] #4 Public items documented; the theory chapter updated if a formula changed
- [x] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [x] #6 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-22 · Opus 5.5 (orchestrator) · Ready: FS-104 merged (6b79759), and a tier-A task needs no scaffold.

2026-12-22 · Opus 5.5 (orchestrator) · Claimed. Branch: task/FS-105-element-v0. Agent: implementer-a. Verifier started at the claim (numerics).

2026-12-22 · Opus 5.5 (orchestrator) · Paused at the owner's request. The implementer pushed WIP 59dbe27 on task/FS-105-element-v0: the whole element and tests for criteria 1–12 and 14 are written and compile, but no test and no cargo xtask check has run yet. Remaining: run the tests and fix, get cargo xtask check green, criterion 13's test from the verifier's values, the benchmark baseline, the PR. Its choices for the reviewer: StepOutputs::beyond_table() per element (FS-106 criterion 11), ElementError::Degenerate, step panics on mismatched array sizes. The verifier pushed WIP 5054802 on verify/FS-105-element-v0: 124 checks pass; remaining are a check of the exact gradients on the warped midpoint configuration, a read-through, and the PR. Its notes: criterion 3's test must take the reference element as the midpoint configuration (x_n = x, x_(n+1) = x + Δu is off by 2e-5 in the rates); criterion 8's 1e-9 limit on the interior force holds by a factor of only 6.5. Once #17 merges, FdScale::Entry exists for the tangent checks.

2026-12-23 · Opus 5.5 (orchestrator) · New session: the paused agents are gone. Branches freed; a new implementer-a continues on task/FS-105-element-v0 from WIP 59dbe27, and a new verifier on verify/FS-105-element-v0 from WIP 5054802.

2026-12-23 · Opus 5.5 · finished FS-105 from WIP 59dbe27: ran the tests and fixed the 2π test's velocities, made fmt and clippy pass, wrote criterion 13's test from the verifier's #19, put the determinism test on FS-017's `check_thread_counts`, ran a mutation check and added three targeted tests, and measured the benchmark baseline · all 42 formsim-element tests pass, `cargo xtask check` is green, and the baseline is 1.42 ms elastic and 7.47 ms plastic per step of 10 000 elements with NIP 7 · follow-up: FS-106 uses `step`, `time_steps` (at x0), `lumped_mass`, `ElementStates` and `StepOutputs::beyond_table` (one warning per run). Criterion 8's limit on the interior force holds by a factor of only about 6.5 (the verifier's finding), so a different scale s needs a new limit. shell.md could name the degenerate element (no frame) beside the corner Jacobians · open questions: none · `cargo test -p formsim-element`; `cargo bench -p formsim-element --bench step`
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged as 6b70d15 (#20) after two review rounds, with the verifier's reference values as 2b68d15 (#19). The one-point BT shell with BLT 1984 hourglass control, lumped mass, the critical time step and a deterministic allocation-free mesh pass; baseline 1.42 ms elastic and 7.47 ms plastic per 10 000-element step. Follow-ups: FS-262, notes on FS-106, FS-111 and FS-235.
<!-- SECTION:FINAL_SUMMARY:END -->
