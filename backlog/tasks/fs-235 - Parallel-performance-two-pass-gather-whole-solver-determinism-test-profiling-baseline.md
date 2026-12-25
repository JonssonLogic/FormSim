---
id: FS-235
title: >-
  Parallel performance: two-pass gather, whole-solver determinism test,
  profiling baseline
status: To Do
assignee: []
created_date: '2026-12-13T18:09:02Z'
updated_date: '2026-12-25T02:20:58Z'
labels:
  - tier-a
  - lane-explicit
milestone: m-2
dependencies:
  - FS-224
ordinal: 235000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The solver's parallel performance in `formsim-explicit` and the crates it calls: the two-pass gather everywhere, a determinism test of the whole solver, the speed-up with the thread count, and a profiling baseline that FS-253 and FS-601 build on. The baseline covers `formsim_core::par::ordered_sum_n`, which allocates one vector of len/1024 chunk sums per call (FS-006, note 13). An outline: the lane's Preparation session details it before Ready.

**Requirements:** R-EXP-02 (bit-identical for any thread count), R-QA-02 (runtime tracked from the start).

**Owned paths:** `crates/formsim-explicit/` and benchmarks in the crates with hot code (detailed before Ready).

**Contracts:** none.

**Theory:** ARCHITECTURE.md, "Threads and determinism" and "Performance"; ADR-0005.

**Interface:** detailed before Ready.

**Pitfalls:** measure before changing; a change to hot code shows its before and after numbers (DoD).

**Out of scope:** the S-rail performance pass (FS-253); GPU work.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A whole forming run gives bit-identical results files in pools of 1, 2, 3, 7 and 16 threads
- [ ] #2 The speed-up for 1 to 16 threads is recorded, with the profile's hot spots, including the allocation in ordered_sum_n
- [ ] #3 cargo xtask check passes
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
2026-12-19 · Opus 5.5 (orchestrator) · From FS-107's review: add a test with a counting global allocator for Bvh::closest's promise that the query allocates nothing. FS-107's baseline: about 0.71 µs per query at radius t0 on a 19 800-triangle sphere, 1.09 µs at an infinite radius, 10.6 ms to build (benches/closest.rs).

2026-12-23 · Opus 5.5 (orchestrator) · From FS-105 (#20, merged as 6b70d15; reference values #19, 2b68d15): the element pass runs check_nodes every step, and its failure scan is sequential: about 2 % of a 100 × 100 step. Baseline: 1.42 ms elastic and 7.47 ms plastic per step of 10 000 elements with NIP 7 on 16 logical CPUs (cargo bench -p formsim-element --bench step).

2026-12-24 · Opus 5.5 (orchestrator) · From FS-112 (#25, merged as aa3a6f7): the contact pass's benchmark baseline, cargo bench -p formsim-contact --bench pass: 10 000 nodes against a 19 800-triangle sphere (radius 100 mm, t0 = 1 mm, nodes 100 to 102 mm from the centre) takes 2.28 ms on 16 threads (2.16 to 2.43 ms) and 17.7 ms with RAYON_NUM_THREADS=1, on the owner's i7-11850H. The tool totals read the node-major per_tool array with stride n_tools, which a profile may want transposed.

2026-12-25 · Opus 5.5 (orchestrator) · From FS-106 (#34, merged as cfb6baa; reference values #33, b02c417; ADR-0012): (1) the solver's loops split only above MIN_TASK_LEN = 4096 entries, so the whole-solver determinism test needs a mesh with more than 2 × 4096 nodes (the dome's 121 nodes never split); (2) criterion 6's stop at the factor 0.9 rests on round-off (tests/stability.rs, step 176): a change in the order of the floating-point operations can move it or remove it (FS-271 makes the stop robust); (3) the baseline: solver_step_100x100_nip7_bh250_one_tool 4.11 ms per step (95 % interval 3.94 to 4.30 ms), 100 × 100 elements, NIP 7, one hemispherical punch in contact, rayon's default pool, Intel Core i7-11850H, 16 logical processors (cargo bench -p formsim-explicit --bench step).
<!-- SECTION:NOTES:END -->
