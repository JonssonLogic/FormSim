---
id: FS-017
title: >-
  formsim-core follow-ups: tangent checks that catch wrong small entries, a
  determinism helper and Voigt vectors
status: Done
assignee:
  - '@implementer-a'
created_date: '2026-12-13T12:38:57Z'
updated_date: '2026-12-23T00:25:29Z'
labels:
  - tier-a
  - lane-core
milestone: m-1
dependencies:
  - FS-005
ordinal: 17000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Three additions to `formsim-core` that later lanes' tests need, from FS-005's review and handoff and from FS-006's notes 10 and 12:

1. **Tangent checks that catch wrong small entries.** `check_gradient` and `check_jacobian` judge every entry against one scale, the largest |a| or |d| of all entries, so a wrong entry that is small next to the largest one passes: in a consistent tangent, a coupling term several orders smaller than the diagonal can be wrong, or have the wrong sign, and the check still passes. A per-entry scale, as an option, catches it. A per-row scale would not, because the wrong term usually shares its row with the diagonal. FS-201, FS-203 and FS-207 depend on it (FS-006, note 12).
2. **A determinism helper.** A function that runs a closure in rayon pools of 1, 2, 3, 7 and 16 threads and compares the results bit for bit, which shortens every crate's determinism test (ADR-0005; FS-005's handoff).
3. **Voigt vectors.** Conversions between `Stress2`/`Strain2` and a Voigt `Vec3`, for the matrix forms of the return mapping and the element (FS-006, note 10).

The task changes public items of formsim-core, named under Interface. The defaults keep FS-005's behaviour, so no existing call or test changes.

**Requirements:** R-QA-01 (the tangent checks of the material-point and element rungs), R-EXP-02 (bit-identical results for any thread count).

**Owned paths:** `crates/formsim-core/src/testing.rs`, `crates/formsim-core/src/math.rs`, and new tests in `crates/formsim-core/tests/`. FS-005's tests stay as they are.

**Contracts:** none. Public items of formsim-core change as listed under Interface; FS-005's items keep their behaviour.

**Theory:** ADR-0005 (the Voigt order and the shear convention; determinism and its tests); ARCHITECTURE.md, "Threads and determinism" and "Testing and validation"; FS-005's task (the comparison and step rules of the finite-difference checks).

**Interface:** names and signatures as below; private helpers are free.

```rust
pub mod testing {
    /// How check_gradient and check_jacobian scale the allowed error.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub enum FdScale {
        /// One scale for every entry: the largest |a| or |d| of all entries (FS-005's rule).
        #[default]
        Global,
        /// Each entry against its own size: allowed = atol + rtol·max(|a|, |d|) of the entry.
        Entry,
    }

    /// Default: rel_step 1e-6, rtol 1e-6, atol 0, scale Global.
    #[derive(Clone, Copy, Debug)]
    pub struct FdOptions { pub rel_step: f64, pub rtol: f64, pub atol: f64, pub scale: FdScale }

    // FdMismatch keeps its fields; `allowed` becomes the allowed error of the reported entry.

    /// The thread counts of the determinism tests: ADR-0005's 1 and 16, and 2, 3 and 7.
    pub const THREAD_COUNTS: [usize; 5] = [1, 2, 3, 7, 16];

    /// Runs `f` once in a new rayon pool of each size in THREAD_COUNTS, in that order, and
    /// compares each result with the 1-thread result bit for bit (f64::to_bits). Returns the
    /// 1-thread result.
    ///
    /// # Errors
    /// The first difference found, as a ThreadMismatch.
    ///
    /// # Panics
    /// If a pool cannot be built.
    pub fn check_thread_counts(f: impl Fn() -> Vec<f64> + Sync) -> Result<Vec<f64>, ThreadMismatch>;

    #[derive(Clone, Debug, PartialEq, thiserror::Error)]
    pub enum ThreadMismatch {
        /// The result with `threads` threads has another length than the 1-thread result.
        Length { threads: usize, expected: usize, found: usize },
        /// The first index whose bits differ from the 1-thread result.
        Value { threads: usize, index: usize, expected: f64, found: f64 },
    }
}

pub mod math {
    impl Stress2 {
        /// (σ11, σ22, σ12): the tensor shear, as stored.
        pub fn to_voigt(&self) -> Vec3;
        pub fn from_voigt(v: &Vec3) -> Self;
    }
    impl Strain2 {
        /// (ε11, ε22, γ12): the engineering shear, as stored, never halved.
        pub fn to_voigt(&self) -> Vec3;
        pub fn from_voigt(v: &Vec3) -> Self;
    }
}
```

**The rule under `FdScale::Entry`:** each entry's allowed error is atol + rtol·s, where s is the larger of |a| and |d| leaving out a value that is not finite (0 when neither is finite), so `allowed` stays finite. An entry passes when a and d are finite and |a − d| <= allowed. Of the failing entries, the one with the largest error/allowed is reported; an allowed error of 0 or a NaN error counts as infinite, and of equal ranks the first (row-major) is reported. Under `FdScale::Global` everything stays as in FS-005, including the report of the largest error.

**Pitfalls:**
- Keep `FdScale::Global` the default, so that every existing call keeps FS-005's rule and FS-005's tests pass unchanged. `FdMismatch`'s doc comments say "atol + rtol·scale, the same for every entry" and "(largest error / allowed)"; correct both for the two scales.
- Under `Entry`, atol is not 0 in practice: the finite-difference rounding error at an entry is about eps·|f|/h, and it is set by the size of f's values, not by the entry. In the Jacobian example below it is about 1.2e-8 at the small entries, against an allowed 1e-6 (computed by the orchestrator). Say this in `FdScale::Entry`'s doc comment.
- The determinism helper compares bits, not values: `==` treats −0.0 and +0.0 as equal and NaN as unequal to itself.
- Build each pool per call, with `ThreadPoolBuilder::new().num_threads(n).build()` and `install`; never `build_global`, because tests run in parallel in one process.
- The Voigt vector of a strain keeps γ12: halving it there would hide the factor of 2 that ADR-0005's two types keep visible.

**Out of scope:** the tangent checks of particular crates (their tasks); changing FS-005's tests to use the helper.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 check_jacobian with FdScale::Entry, rtol 1e-6 and atol 1e-6 rejects, reporting row 0 and col 1, the Jacobian of F(x) = (1e3·x0 + 1e-4·x1·x2, 1e3·x1 − 1e-4·x0², 1e3·x2 + 1e-4·sin x0) at x = (0.5, −0.3, 1.2) with J[0][1] = −1.2e-4 instead of 1.2e-4, and accepts the correct Jacobian; the same wrong Jacobian passes with the default options (FdScale::Global: error 2.4e-4 against an allowed 1.0e-3; computed by the orchestrator), and a test shows it
- [x] #2 check_gradient with FdScale::Entry, rtol 1e-6 and atol 1e-6 rejects the gradient of f(x) = 1e3·x0² + 1e-4·x1 at x = (1, 1) with its second component negated, reporting col 1, and accepts the correct gradient (2000, 1e-4); the default options accept both (allowed 2e-3; computed by the orchestrator)
- [x] #3 Under FdScale::Entry, FdMismatch::allowed is atol + rtol·max(|a|, |d|) of the reported entry, and of several failing entries the largest error/allowed is reported: in the Jacobian example with J[0][0] = 1000.002 and J[0][1] = −1.2e-4, Entry (rtol 1e-6, atol 1e-6) reports (0, 1) and the default options report (0, 0) (computed by the orchestrator)
- [x] #4 Under FdScale::Entry, a zero entry whose finite difference is 0 passes with atol = 0, and an entry with a NaN or infinite analytic value fails with a finite allowed error
- [x] #5 FdOptions::default() has scale FdScale::Global, and FS-005's tests in crates/formsim-core/tests/ pass unchanged
- [x] #6 check_thread_counts returns, bit for bit, the sequential reference for a closure that returns ordered_sum and ordered_sum_n of 100 000 values ±10^u (u uniform in [−8, 8], SplitMix64 seed 1) followed by gather of random contributions on a 100 × 100 quad mesh
- [x] #7 check_thread_counts reports ThreadMismatch::Value { threads: 2, index: 0, expected: 1.0, found: 2.0 } for a closure that returns vec![rayon::current_num_threads() as f64], ThreadMismatch::Length { threads: 2, expected: 1, found: 2 } for one that returns vec![0.0; rayon::current_num_threads()], and a Value mismatch at 2 threads for one that returns +0.0 with 1 thread and −0.0 otherwise
- [x] #8 Stress2 { s11: 1.0, s22: 2.0, s12: 3.0 }.to_voigt() and Strain2 { e11: 1.0, e22: 2.0, g12: 3.0 }.to_voigt() are both (1, 2, 3), with γ12 not halved; from_voigt(to_voigt(x)) is x bit for bit for 100 random states of each type (seed 1)
- [x] #9 For 100 random stress and strain pairs (seed 1), |σ.work(ε) − σ.to_voigt().dot(&ε.to_voigt())| <= 1e-15·(|s11·e11| + |s22·e22| + |s12·g12|): two orders of summing three products differ by at most about 6.7e-16 of that sum
- [x] #10 cargo xtask check passes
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
2026-12-13 · Opus 5.5 (orchestrator) · Detailed: a per-entry scale, not a per-row one, because a wrong coupling term shares its row with the diagonal; the Voigt conversions of FS-006's note 10 are added here; a rayon pool that cannot be built panics, since no test can recover from it. Ready: tier A, and FS-005 is Done.

2026-12-19 · Opus 5.5 (orchestrator) · Claimed. Branch: task/FS-017-core-follow-ups. Agent: implementer-a.

2026-12-22 · Opus 5.5 · formsim-core's `testing` gains `FdScale` as `FdOptions::scale`: `Global`, the default and FS-005's rule, and `Entry`, which allows each entry atol + rtol·max(|a|, |d|) and reports the worst error/allowed. It also gains `THREAD_COUNTS`, `check_thread_counts` and `ThreadMismatch`. `math` gains `to_voigt` and `from_voigt` for `Stress2` and `Strain2`, with γ12 as stored · all 10 criteria met; 110 tests pass in formsim-core, 35 of them new in `tests/fd_scale.rs`, `tests/thread_counts.rs` and `tests/voigt.rs` plus one doctest, and FS-005's tests are unchanged; `cargo xtask check` is green · follow-up: (1) FS-201, FS-203 and FS-207 check tangents with `FdOptions { scale: FdScale::Entry, atol, .. }`, with atol above the rounding of the finite differences (see `FdScale::Entry`'s doc comment); FS-105's pitfall and FS-006's note 12, which say not to rely on `check_jacobian` alone while FS-017 is open, can now point to `FdScale::Entry`. (2) The crate summary in `lib.rs` describes `testing` without the thread-count check; `lib.rs` is outside this task's paths. (3) FS-005's `tests/par.rs` keeps its own loop over the thread counts; moving it to the helper was out of scope · open questions: none · `cargo test -p formsim-core --test fd_scale --test thread_counts --test voigt`; `cargo xtask check -q`

2026-12-22 · Opus 5.5 (orchestrator) · Paused. #17's round 1 verdict approved ec9e28a with five Should fix points; the implementer fixed them in fb8d36e (115 tests, CI green; the commit subject says four tests where it adds five, as the round comment notes). Next: a short round 2 re-review of fb8d36e, then the merge. Follow-ups to file at the merge: validate FdOptions' tolerances; update lib.rs's crate summary and ARCHITECTURE.md for check_thread_counts and FdScale; move FS-005's tests/par.rs to the helper; for FS-201, FS-203 and FS-207, a Voigt Vec3 does not record whether it is a stress or a strain; after the merge, point FS-105's pitfall and FS-006's note 12 at FdScale::Entry.

2026-12-23 · Opus 5.5 (orchestrator) · New session: branch freed; a new reviewer re-reviews fb8d36e (round 2).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged as d95ecdb (#17), after two review rounds. FdScale::Entry for per-entry tangent checks, check_thread_counts for bit-identical results across rayon pools, and Voigt conversions of Stress2 and Strain2. Follow-ups in FS-259; notes on FS-201, FS-203, FS-207 and FS-006.
<!-- SECTION:FINAL_SUMMARY:END -->
