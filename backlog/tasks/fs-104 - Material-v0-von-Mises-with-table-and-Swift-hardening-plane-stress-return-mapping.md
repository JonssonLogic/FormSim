---
id: FS-104
title: >-
  Material v0: von Mises with table and Swift hardening, plane-stress return
  mapping
status: Done
assignee:
  - '@implementer-a'
created_date: '2026-12-13T18:08:02Z'
updated_date: '2026-12-22T14:14:33Z'
labels:
  - tier-b
  - lane-material
  - numerics
milestone: m-1
dependencies:
  - FS-005
ordinal: 104000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The material of M1 in `formsim-material`: isotropic plane-stress elasticity, the von Mises yield function, isotropic hardening from a table or Swift's law, and the plane-stress return mapping of Simo and Taylor (1986) that `docs/theory/material.md` specifies, solved with Newton's method safeguarded by bisection. The shell element calls it once per integration point and time step (FS-105), so it is hot code: no allocation, no panic. The scaffold (`FS-104: Scaffold`) holds the types, the signatures, the BH250 curve as test data and the acceptance tests, including a uniaxial material-point driver; the work is the function bodies and a benchmark.

**Requirements:** R-MAT-01 (plane-stress elastoplasticity; M1 uses the element frame as the material frame), R-MAT-02 (von Mises), R-MAT-03 (tabulated and Swift hardening; uniaxial tension reproduces the BH250 curve).

**Owned paths:** `crates/formsim-material/src/elastic.rs`, `hardening.rs` and `von_mises.rs` (the function bodies, and private helpers in these files); `crates/formsim-material/benches/` (new) with its `[[bench]]` entry in `crates/formsim-material/Cargo.toml`. `crates/formsim-material/tests/` may gain tests, but the scaffold's tests are only un-ignored, never changed. Shared files (implementer.md's hard rules): criterion's lines in Cargo.toml (a dev-dependency of formsim-material, ADR-0003, and its `[workspace.dependencies]` entry if no merged task has added it yet) and Cargo.lock.

**Contracts:** none.

**Theory:** `docs/theory/material.md`, all of it: Conventions, Elasticity, Von Mises yield function, Hardening, Return mapping, Uniaxial check, Reference values and Pitfalls. ADR-0005 for the Voigt order and the shear convention.

**Interface:** the scaffold, merged before this task is Ready (names as merged):

```rust
// elastic.rs
pub struct Elastic { /* E, ν: private, valid by construction */ }
impl Elastic {
    /// E > 0 and 0 <= ν < 0.5, both finite.
    pub fn new(e: f64, nu: f64) -> Result<Self, MaterialError>;
    pub fn youngs_modulus(&self) -> f64;
    pub fn poisson_ratio(&self) -> f64;
    /// G = E / (2(1 + ν)).
    pub fn shear_modulus(&self) -> f64;
    /// C Δε, plane stress, with engineering shear strain (material.md#elasticity).
    pub fn stress_increment(&self, d_eps: &Strain2) -> Stress2;
}

// hardening.rs
pub struct HardeningTable { /* (ε̄p, σy) points, valid by construction */ }
impl HardeningTable {
    /// The rules of material.md#hardening; the error names the first point that breaks one.
    pub fn new(points: Vec<(f64, f64)>) -> Result<Self, MaterialError>;
    pub fn points(&self) -> &[(f64, f64)];
}
pub struct Swift { /* K, ε0, n */ }
impl Swift {
    /// K > 0, ε0 > 0, 0 <= n < 1, all finite.
    pub fn new(k: f64, eps0: f64, n: f64) -> Result<Self, MaterialError>;
}
pub enum Hardening { Table(HardeningTable), Swift(Swift) }
/// σy and H = dσy/dε̄p at one ε̄p; beyond_table when ε̄p lies past the last table point.
pub struct YieldPoint { pub stress: f64, pub slope: f64, pub beyond_table: bool }
impl Hardening {
    /// At ε̄p >= 0. Between table points the slope is that of the segment that starts at or
    /// before ε̄p; past the last point the last segment continues.
    pub fn at(&self, eps_p: f64) -> YieldPoint;
}

// von_mises.rs
/// The state at one integration point: in-plane stress (MPa) and ε̄p.
pub struct PointState { pub stress: Stress2, pub eps_p: f64 }
pub struct Update {
    pub state: PointState,
    /// Δε̄p of the step; 0 for an elastic step.
    pub d_eps_p: f64,
    /// Δε33 of the step, elastic and plastic parts (material.md#return-mapping, step 5).
    pub d_eps33: f64,
    /// The plastic multiplier Δγ in 1/MPa; 0 for an elastic step.
    pub d_gamma: f64,
    /// The new ε̄p lies past the last table point.
    pub beyond_table: bool,
}
pub struct VonMises { pub elastic: Elastic, pub hardening: Hardening }
impl VonMises {
    /// One step of the return mapping of material.md: elastic predictor, yield check without
    /// tolerance, plastic corrector solved by Newton's method with a bisection bracket.
    pub fn update(&self, state: &PointState, d_eps: &Strain2) -> Result<Update, MaterialError>;
}

// error.rs
pub enum MaterialError {
    InvalidElastic { e: f64, nu: f64 },
    InvalidTable { index: usize, rule: TableRule },
    InvalidSwift { k: f64, eps0: f64, n: f64 },
    /// A component of the state or the increment is NaN or infinite.
    NotFinite { state: PointState, d_eps: Strain2 },
    /// No convergence in 50 iterations; carries the input so that the caller can report it.
    NotConverged { state: PointState, d_eps: Strain2 },
}
pub enum TableRule { TooFewPoints, FirstStrainNotZero, StrainNotIncreasing, StressNotPositive, StressDecreasing, NotFinite }
```

The material does not know the element or the integration point: the element adds both when it reports a `MaterialError` (FS-105; material.md#pitfalls). The material works on the fields of `Stress2` and `Strain2`; it needs no Voigt `Vec3` conversions (FS-006, note 10: FS-017 adds them for later tasks).

**Benchmark:** `benches/return_mapping.rs` with criterion: one elastic and one plastic update with the BH250 curve. The pull request records the numbers as the baseline (FS-235 tracks them).

**Pitfalls:** those of `docs/theory/material.md#pitfalls`, and:
- The yield check compares σ̄(σ*) with σy(ε̄pn), the hardening at the start of the step, with no tolerance; the corrector evaluates σy and H at ε̄pn + Δε̄p.
- The table lookup runs in every Newton iteration: use a binary search (`partition_point`), not a linear scan over 251 points.
- At a table point, the slope is that of the segment that starts there, so σy is continuous but H jumps; the bracket keeps Newton's method from cycling at the kink.
- Never accept an unconverged result: after 50 iterations return `NotConverged`.
- The case tables in the tests come from the theory chapter, not from the code's output; never adjust them to make a test pass.

**Out of scope:** Hill48 and Yld89 (FS-201, FS-202), the general return mapping with its consistent tangent (FS-203), the other hardening laws and the extrapolation rule (FS-204), material axes (FS-207), the material library and its JSON (FS-206).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Cases A to F of material.md#reference-values give σn+1 within 1e-12 normwise (|σ - σref| <= 1e-12 |σref|, Euclidean norm of the three components), and Δε̄p, Δε33 and Δγ within 1e-12 relative; in case D, Δε̄p and Δγ are exactly 0 and σ12 is exactly 60 MPa
- [x] #2 In every plastic case σ̄(σn+1) = σy(ε̄pn + Δε̄p) within 1e-12 relative and ε̄pn+1 = ε̄pn + Δε̄p; only case E reports beyond_table, with ε̄pn+1 = 0.219900887922152 within 1e-12 relative (material.md#reference-values)
- [x] #3 The yield check has no tolerance and uses σy(ε̄pn): case D stays elastic although σ̄* = 331.86 MPa exceeds σy(0) = 300 MPa; a state on the yield surface with a zero increment, and one with an unloading increment, stay elastic with Δγ = 0 and the state unchanged except for the elastic stress change
- [x] #4 Elastic: G = 80859.375 MPa for E 207000 and ν 0.28, within 1e-15 relative; C applied to (0, 0, 1e-3) gives (0, 0, G·1e-3) and to (1e-3, 0, 0) gives (1, ν, 0)·E·1e-3/(1 - ν²), within 1e-15 relative; Elastic::new rejects E 0 and -1, ν -0.01 and 0.5, and NaN or infinite values
- [x] #5 Table hardening: at() returns the table values exactly at the points and linear interpolation between them; the slope at a point is that of the segment that starts there; at the last point beyond_table is false, past it the last segment continues with beyond_table true; HardeningTable::new rejects, naming the index and the rule, one point, a first ε̄p of 0.001, a repeated ε̄p, a decreasing ε̄p, σy of 0, a decreasing σy and a NaN, and accepts a flat segment
- [x] #6 Swift with K 609 MPa, ε0 0.0101 and n 0.167 gives σy = 282.708562321901 MPa and H = 4674.488109678957 MPa at ε̄p = 0, and σy = 544.2466088368976 MPa and H = 178.1791485507977 MPa at ε̄p = 0.5 (Swift 1952, computed by the orchestrator), within 1e-12 relative; Swift::new rejects K 0, ε0 0, n -0.1, n 1 and NaN
- [x] #7 Uniaxial driver (material.md#uniaxial-check) with the BH250 curve from tests/data/bh250.csv, in tension and in compression, in steps of Δε11 = ±0.001 up to ε̄p = 0.6: at every plastic step |σ11| = σy(ε̄p) within 1e-8 relative, Δε22ᵖ/Δε11ᵖ = -0.5 within 1e-6 absolute (the driver leaves |σ22| ≤ 1e-9 |σ11|, which tilts the flow direction by about 1e-9; the rest is room for the cancellation in Δεᵖ = Δε − C⁻¹Δσ when the plastic part of a step is small), ε̄p = Σ|Δε11ᵖ| within 1e-9 relative, and beyond_table from the first step past ε̄p = 0.5
- [x] #8 Robustness: from 1000 random admissible states (SplitMix64 seed 1) with increments of up to 0.05 per component, which cross many points of the BH250 curve, every update converges, σ̄(σn+1) <= σy(ε̄pn+1)·(1 + 1e-12), and ε̄p never decreases; a NaN or infinite component in the state or the increment returns NotFinite with the input
- [x] #9 cargo xtask check passes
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
Scaffold merged as f7c195a (#11), after two review rounds: 26 acceptance tests; a reference implementation outside the repository passes them, and 26 likely mistakes each fail one. For the implementation review: no test can force NotConverged, so the reviewer reads that path (an unconverged result is never returned).

2026-12-15 · Opus 5.5 (orchestrator) · Claimed. Branch: task/FS-104-material-v0. Agent: implementer-b. Verifier started at the claim (numerics).

2026-12-15 · Sonnet 5.5 · von Mises material of M1 in formsim-material: Elastic, HardeningTable and Swift validation, Hardening::at (partition_point), VonMises::update with the rtsafe corrector (von_mises.rs), the criterion benchmark `benches/return_mapping.rs`, and tests/overflow.rs · all 29 formsim-material tests pass (26 scaffold acceptance tests un-ignored, 3 added); cargo xtask check green; baseline 32.6 ns elastic and 742 ns plastic update with BH250 · follow-up: none required; FS-203 replaces the corrector with the general return mapping and adds the consistent tangent; the added overflow tests are the only ones that reach `NotConverged` · none · cargo test -p formsim-material; cargo bench -p formsim-material --bench return_mapping

2026-12-22 · Opus 5.5 (orchestrator) · Escalation: two consecutive 'changes requested' verdicts on tier B's work (#13, rounds 1 and 2), so implementer-a takes over on task/FS-104-material-v0, and the count starts again. Round 2's Must fix: tests whose inputs make the round-1 arm run out of evaluations (the round-1 input no longer tells the arms apart). The verifier's #15 is approved at be8f37f. FS-017's implementer waits while this fix round runs, to keep three implementers.

2026-12-22 · Opus 5.5 (orchestrator) · The scaffold's note that no test can force NotConverged is out of date: tests/overflow.rs and tests/corrector.rs reach it.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged as 6b79759 (#13), after three review rounds and an escalation from tier B to tier A; the verifier's reference values merged as 08ec0c4 (#15). Elasticity, table and Swift hardening, and the plane-stress von Mises return mapping with a bracketed Newton corrector in formsim-material; cases A to F agree with the verifier within 3.9e-15. Follow-ups: FS-258 (input checks, contract), and notes on FS-200 (material.md) and FS-203.
<!-- SECTION:FINAL_SUMMARY:END -->
