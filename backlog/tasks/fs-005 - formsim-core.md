---
id: FS-005
title: formsim-core
status: Done
assignee:
  - '@implementer-a'
created_date: '2026-12-11T20:00:19Z'
updated_date: '2026-12-13T12:39:10Z'
labels:
  - tier-a
  - lane-core
milestone: m-0
dependencies:
  - FS-001
  - FS-003
ordinal: 5000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The foundation crate that every numerical crate uses: shared math types with FormSim's Voigt and shear conventions, typed IDs, unit conversions, the core error type, deterministic parallel helpers (gather and ordered reduction) and test utilities (finite-difference checks and a seeded random generator). It fixes the conventions of ADR-0005 in types, so that later lanes cannot mix engineering and tensor shear or depend on the thread count. Requirements: R-EXP-02 (helpers), R-QA-01 (test utilities).

**Owned paths:** `crates/formsim-core/` (all of it); in the root `Cargo.toml`, new entries under `[workspace.dependencies]` only; `Cargo.lock`.

**Contracts:** none. The crate's API is internal, but every lane builds on it: after the merge, changes to its public items are named in the task that makes them.

**Theory:**
- ADR-0005 (`docs/decisions/0005-units-frames-precision-and-determinism.md`): units, frames, Voigt order, the shear convention and the determinism rules.
- ARCHITECTURE.md, "Threads and determinism".
- Higham 1993 (why summation order changes the result) and Steele, Lea & Flood 2014 (SplitMix64): `docs/research/README.md`.

**Interface:** dependencies nalgebra 0.35, rayon 1.12, serde 1 and thiserror 2 (ADR-0003), declared in `[workspace.dependencies]`; serde_json as a dev-dependency. Names and signatures as below; private helpers are free.

```rust
pub mod math {
    pub type Vec2 = nalgebra::Vector2<f64>;
    pub type Vec3 = nalgebra::Vector3<f64>;
    pub type Mat2 = nalgebra::Matrix2<f64>;
    pub type Mat3 = nalgebra::Matrix3<f64>;

    /// In-plane stress in Voigt order (11, 22, 12); s12 is the tensor component σ12.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    #[repr(C)]
    pub struct Stress2 { pub s11: f64, pub s22: f64, pub s12: f64 }

    /// In-plane strain in Voigt order (11, 22, 12); g12 is the engineering shear γ12 = 2·ε12.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    #[repr(C)]
    pub struct Strain2 { pub e11: f64, pub e22: f64, pub g12: f64 }

    impl Stress2 {
        /// From a 2×2 tensor; s12 is the mean of t[(0, 1)] and t[(1, 0)].
        pub fn from_tensor(t: &Mat2) -> Self;
        pub fn to_tensor(&self) -> Mat2;
        /// Components in the frame whose axis 1 lies at `theta` (radians, counterclockwise
        /// about the shell normal) from the current axis 1.
        pub fn rotated(&self, theta: f64) -> Self;
        /// Principal values (major, minor), major >= minor.
        pub fn principal(&self) -> (f64, f64);
        /// sqrt(s11² − s11·s22 + s22² + 3·s12²).
        pub fn von_mises(&self) -> f64;
        /// Work per unit volume: s11·e11 + s22·e22 + s12·g12.
        pub fn work(&self, strain: &Strain2) -> f64;
    }

    impl Strain2 {
        /// From a 2×2 tensor; g12 is twice the mean of t[(0, 1)] and t[(1, 0)].
        pub fn from_tensor(t: &Mat2) -> Self;
        pub fn to_tensor(&self) -> Mat2;
        pub fn rotated(&self, theta: f64) -> Self;
        pub fn principal(&self) -> (f64, f64);
    }
}

pub mod id {
    /// Defines a typed u32 index, for example `define_id!(FaceId, "A face of a tool.")`.
    /// Usable from crates that do not depend on serde themselves.
    #[macro_export]
    macro_rules! define_id { /* ... */ }
    // Each ID: Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default,
    // #[repr(transparent)], serialised as a bare number, and:
    //   pub struct NodeId(pub u32);
    //   pub const fn new(raw: u32) -> Self;
    //   pub const fn index(self) -> usize;
    //   pub fn try_from_index(index: usize) -> Result<Self, CoreError>;
    define_id!(NodeId, "A node of a mesh.");
    define_id!(ElemId, "An element of a mesh.");
    define_id!(ToolId, "A tool of a process.");
}

pub mod units {
    //! FormSim's unit system (ADR-0005): mm, tonne, s, N, MPa.
    pub const MM_PER_M: f64 = 1.0e3;
    pub const N_MM_PER_J: f64 = 1.0e3;
    pub const GRAMS_PER_TONNE: f64 = 1.0e6;
    pub fn m_to_mm(length_m: f64) -> f64;
    /// kg/m³ to t/mm³: 7850 → 7.85e-9.
    pub fn density_kg_m3_to_t_mm3(density: f64) -> f64;
    pub fn tonne_to_gram(mass_t: f64) -> f64;
}

pub mod error {
    #[derive(Clone, Debug, PartialEq, thiserror::Error)]
    #[non_exhaustive]
    pub enum CoreError {
        /// An index does not fit in a u32 ID; `kind` names the ID type.
        IdOverflow { kind: &'static str, index: usize },
        /// Slot `slot` names node `node`, but the adjacency has `n_nodes` nodes.
        NodeOutOfRange { slot: usize, node: u32, n_nodes: usize },
    }
}

pub mod par {
    /// Items per chunk in ordered reductions. Fixed, so results do not depend on threads.
    pub const REDUCTION_CHUNK: usize = 1024;

    /// Node-to-slot adjacency (compressed rows). A slot is one (element, local node) pair:
    /// the position of one contribution in the per-slot buffer that `gather` reads.
    #[derive(Clone, Debug)]
    pub struct Adjacency { /* private */ }

    impl Adjacency {
        /// `slot_nodes[s]` is the node that slot `s` contributes to.
        pub fn from_slot_nodes(n_nodes: usize, slot_nodes: &[NodeId]) -> Result<Self, CoreError>;
        pub fn n_nodes(&self) -> usize;
        pub fn n_slots(&self) -> usize;
        /// The slots of `node`, in ascending order.
        pub fn slots_of(&self, node: NodeId) -> &[u32];
    }

    /// Overwrites out[n] with the sum of contributions[s] over the slots s of node n,
    /// added in ascending slot order starting from +0.0, in parallel over nodes.
    /// Panics before the loop if contributions.len() != n_slots or out.len() != n_nodes.
    pub fn gather<const D: usize>(adjacency: &Adjacency, contributions: &[[f64; D]], out: &mut [[f64; D]]);

    /// Σ f(i) for i in 0..len: each chunk of REDUCTION_CHUNK consecutive indices is summed
    /// in order from +0.0 (chunks in parallel), then the chunk sums in order from +0.0.
    pub fn ordered_sum(len: usize, f: impl Fn(usize) -> f64 + Sync) -> f64;
    /// The same, for D components at once (for example a total force).
    pub fn ordered_sum_n<const D: usize>(len: usize, f: impl Fn(usize) -> [f64; D] + Sync) -> [f64; D];
}

pub mod testing {
    /// SplitMix64 (Steele, Lea & Flood 2014): a seeded generator whose stream never changes.
    #[derive(Clone, Debug)]
    pub struct SplitMix64 { /* private */ }
    impl SplitMix64 {
        pub fn new(seed: u64) -> Self;
        pub fn next_u64(&mut self) -> u64;
        /// (next_u64() >> 11) as f64 · 2⁻⁵³, in [0, 1).
        pub fn next_f64(&mut self) -> f64;
        /// lo + (hi − lo)·next_f64().
        pub fn uniform(&mut self, lo: f64, hi: f64) -> f64;
    }

    /// Default: rel_step 1e-6, rtol 1e-6, atol 0.
    #[derive(Clone, Copy, Debug)]
    pub struct FdOptions { pub rel_step: f64, pub rtol: f64, pub atol: f64 }

    /// Central differences with the step h_j = rel_step · max(|x_j|, 1).
    pub fn fd_gradient(f: impl Fn(&[f64]) -> f64, x: &[f64], rel_step: f64) -> Vec<f64>;
    /// J[(i, j)] = ∂f_i/∂x_j by central differences, with the same step rule.
    pub fn fd_jacobian(f: impl Fn(&[f64]) -> Vec<f64>, x: &[f64], rel_step: f64) -> nalgebra::DMatrix<f64>;

    /// Passes when |a − d| <= atol + rtol·scale for every entry, where a is the analytic
    /// and d the finite-difference value, and scale is the largest |a| or |d| of all entries.
    pub fn check_gradient(f: impl Fn(&[f64]) -> f64, gradient: &[f64], x: &[f64], options: FdOptions) -> Result<(), FdMismatch>;
    pub fn check_jacobian(f: impl Fn(&[f64]) -> Vec<f64>, jacobian: &nalgebra::DMatrix<f64>, x: &[f64], options: FdOptions) -> Result<(), FdMismatch>;

    /// The worst entry (largest error / allowed); row is 0 for a gradient.
    #[derive(Clone, Debug, PartialEq, thiserror::Error)]
    pub struct FdMismatch { pub row: usize, pub col: usize, pub analytic: f64, pub finite_difference: f64, pub error: f64, pub allowed: f64 }
}
```

**Pitfalls:**
- Rayon's `sum()` and `reduce()` combine partial results in a tree whose shape depends on work stealing, and floating-point addition is not associative: results change with the thread count. Use the fixed chunks above.
- Do not rely on `Iterator::sum` for f64 either: its start value is not part of this contract (recent Rust starts from −0.0). Fold explicitly from +0.0.
- Shear: rotating and taking principal values of a strain uses γ12/2; of a stress, σ12. A test that passes for stresses can still hide a factor of 2 for strains.
- The rotation sign: the new axis 1 lies at +θ, counterclockwise. Uniaxial stress (1, 0, 0) seen at θ = 45° has s12 = −0.5, not +0.5.
- `index as u32` truncates silently; `try_from_index` must return `IdOverflow` instead.
- `#[macro_export]` macros expand in other crates: reach serde and the crate's own items through `$crate` (for example a `#[doc(hidden)]` re-export and hand-written `Serialize`/`Deserialize` impls), because `#[serde(crate = "...")]` takes a string literal, in which `$crate` does not expand.
- Determinism tests build their own pools (`rayon::ThreadPoolBuilder::new().num_threads(n).build()` and `install`). Never configure the global pool in a test: tests run in parallel in one process.
- Finite differences: a fixed absolute step fails for large |x| through rounding; a too small relative step amplifies rounding too. Keep the documented step rule.

**Out of scope:**
- Polar decomposition, yield functions and element kinematics: their crates (FS-104, FS-105, FS-207).
- Parsing decimal input with a comma or a point: the app (FS-502).
- Benchmarks of `gather` and `ordered_sum`: FS-235 records the performance baseline.
- Sparse matrices: `formsim-implicit` (FS-302).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Stress2::rotated(π/4) maps (1, 0, 0) to (0.5, 0.5, −0.5) and (0, 0, 1) to (1, −1, 0); Strain2::rotated(π/4) maps (1, 0, 0) to (0.5, 0.5, −1) and (0, 0, 1) to (0.5, −0.5, 0) (ADR-0005; computed by the orchestrator), within 1e-15 absolute; rotating by θ and then −θ returns the input within 1e-14 relative for 100 random states and angles (SplitMix64 seed 1)
- [x] #2 Strain2::from_tensor of a tensor with ε12 = 0.3 gives g12 = 0.6 and to_tensor gives back ε12 = 0.3; Stress2 keeps s12 = σ12; both round trips are exact for 100 random symmetric tensors (seed 1)
- [x] #3 principal(): Strain2 (0, 0, 0.2) gives (0.1, −0.1) and Stress2 (0, 0, 0.2) gives (0.2, −0.2), within 1e-15 absolute; major >= minor for 100 random states (seed 1), including states with e11 < e22
- [x] #4 Stress2::von_mises gives σ for (σ, 0, 0), √3·τ for (0, 0, τ) and σ for (σ, σ, 0), within 1e-14 relative; work of (1, 2, 3) on (4, 5, 6) is exactly 32
- [x] #5 NodeId, ElemId and ToolId: try_from_index(u32::MAX as usize + 1) returns CoreError::IdOverflow; try_from_index(7) gives index() 7; IDs order by their number; serde_json writes NodeId(7) as 7 and reads it back; define_id! works in a test crate module without its own serde import
- [x] #6 units: m_to_mm(1.0) = 1000, density_kg_m3_to_t_mm3(7850.0) = 7.85e-9 and tonne_to_gram(2.5e-6) = 2.5, each within 1e-15 relative (ADR-0005)
- [x] #7 gather overwrites out[n] with the sum of node n's contributions in ascending slot order from +0.0, bit for bit against a sequential reference written in the test, on a 3 × 3 quad mesh with contributions ±10^u (u uniform in [−8, 8], seed 1); a node without slots gets +0.0 even if out held NaN before; a slot node >= n_nodes gives CoreError::NodeOutOfRange
- [x] #8 ordered_sum and ordered_sum_n equal, bit for bit, a sequential reference written in the test (chunks of 1024 indices summed in order from +0.0, then the chunk sums in order from +0.0) for len 0, 1, 1023, 1024, 1025 and 100 000, with values ±10^u (u uniform in [−8, 8], seed 1)
- [x] #9 1 thread and 16 threads give bit-identical results: gather on a 316 × 316 quad mesh, ordered_sum and ordered_sum_n run in rayon pools of 1, 2, 3, 7 and 16 threads (ThreadPoolBuilder::install, never the global pool) and agree bit for bit with each other and with the sequential reference
- [x] #10 check_gradient with the default options passes for f(x) = Σ sin(x_i)·x_((i+1) mod 6) with its analytic gradient at x = (0.3, −1.1, 0.7, 1.9, −0.4, 0.05), and fails, reporting col k, when component k is doubled or negated, for every k
- [x] #11 check_gradient with the default options passes for f(x) = ½Σx_i² + x0·x1 at x = (1e8, −2e8, 3e8), where a fixed step of 1e-6 would fail (relative error 0.04; computed by the orchestrator)
- [x] #12 check_jacobian passes for F(x) = (x0·x1, sin x2 + x0², e^x1·x2) at x = (0.5, −0.3, 1.2) with its analytic Jacobian, and fails for the transposed Jacobian
- [x] #13 SplitMix64::new(0) yields 0xE220A8397B1DCDAF, 0x6E789E6AA1B965F4 and 0x06C45D188009454F (Steele, Lea & Flood 2014; computed independently by the orchestrator), and its first next_f64 after new(0) is 0.8833108082136426
- [x] #14 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance tests pass, with the evidence in the pull request
- [x] #2 cargo xtask check is green
- [x] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [x] #4 Public items documented; the theory chapter updated if a formula changed
- [x] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-12 · Opus 5.5 (orchestrator) · Wrote the task description: owned paths, theory links (ADR-0005, ARCHITECTURE.md) and 14 acceptance criteria · Stays To Do: tier A needs no scaffold, so it becomes Ready when FS-003 is Done · Set Ready in the board commit after #6 merges; then a Work session runs it with implementer-a · none · backlog task FS-005 --plain

2026-12-13 · Opus 5.5 (orchestrator) · Ready: FS-003 is Done (#6), so ADR-0005 and ADR-0003 are Accepted. A Work session runs it with implementer-a.

2026-12-13 · Opus 5.5 (orchestrator) · Claimed. Branch: task/FS-005-formsim-core. Agent: implementer-a.

2026-12-13 · Opus 5.5 · formsim-core filled: `math` (Stress2, Strain2), `id` (define_id!, NodeId, ElemId, ToolId), `units`, `error` (CoreError), `par` (Adjacency, gather, ordered_sum, ordered_sum_n) and `testing` (SplitMix64, fd_gradient, fd_jacobian, check_gradient, check_jacobian); nalgebra, rayon, serde, thiserror and serde_json (dev) in the workspace dependencies · all 14 criteria met; 70 tests pass in tests/math.rs, id.rs, units.rs, par.rs, testing.rs and 1 doctest; cargo xtask check green · follow-up: (1) for FS-235: ordered_sum_n allocates one Vec of len/1024 chunk sums per call, a candidate if the benchmarks show it; (2) a helper in `testing` that runs a closure in pools of 1 and 16 threads would shorten each crate's determinism test (ADR-0005), a new task if wanted · open questions: none · `cargo test -p formsim-core`; `cargo xtask check -q`

2026-12-13 · Opus 5.5 (orchestrator) · Review round 1 on #9 (head f8f4957): changes requested, one Must fix (criterion 5's guard: a `::serde::` path in `define_id!` still passed the suite) and eight Should fix points; the implementer fixes them. The reviewer accepted the implementer's choices within the interface: (1) criterion 1's round trip is relative to the largest component of the state; (2) `fd_gradient` and `fd_jacobian` keep the step rule and divide by the stored distance (x_j + h_j) − (x_j − h_j) instead of 2·h_j, and `check_gradient` and `check_jacobian` fail any non-finite entry and leave such entries out of the scale; (3) `Adjacency::from_slot_nodes` returns `IdOverflow { kind: "slot" }` beyond 2³² slots; (4) two versions of syn, a cargo-deny warning only. Criterion 13's source, corrected: its values are SplitMix64 with Stafford's Mix13 finaliser, as in JDK 8's SplittableRandom and Vigna's splitmix64.c; the reviewer found that Figure 16 of Steele, Lea & Flood (2014) prints MurmurHash3's finaliser instead. The values stand.

2026-12-13 · Opus 5.5 (orchestrator) · Review round 2 on #9 (head cc86c2e): approve; merged as c9bb535. The fix round renamed serde inside formsim-core: serde 1 is declared in `[workspace.dependencies]` as `serde_renamed`, and the plain `serde = "1"` entry was dropped because an unused workspace entry makes cargo warn on every build (the reviewer accepted this: a workspace key is not a contract, and main never had the plain entry). The first task whose crate uses serde directly adds a plain `serde = "1"` entry to its owned paths (FS-006, note 11). Follow-ups: FS-017 (the comparison rule's single scale, and a determinism helper); FS-006 notes 10 to 13 (Voigt conversions for FS-104, the serde entry, tangent checks, FS-235's allocation).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged as c9bb535 (#9). formsim-core: ADR-0005's Voigt and shear types, typed IDs, units, CoreError, deterministic gather and ordered sums (bit-identical for 1 to 16 threads), SplitMix64 and finite-difference checks; 75 tests, two review rounds.
<!-- SECTION:FINAL_SUMMARY:END -->
