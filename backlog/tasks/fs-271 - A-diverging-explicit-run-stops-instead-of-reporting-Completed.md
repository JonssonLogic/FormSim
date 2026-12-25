---
id: FS-271
title: A diverging explicit run stops instead of reporting Completed
status: To Do
assignee: []
created_date: '2026-12-25T02:20:38Z'
labels:
  - tier-a
  - lane-explicit
  - numerics
milestone: m-2
dependencies:
  - FS-106
ordinal: 271000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A diverging explicit run can report Completed. In FS-106's stability test (`crates/formsim-explicit/tests/stability.rs`) a single free square at the time-step factor 0.9 grows, its Δt grows with it, and a 1 ms run passes its end time at step 174, two steps before the element collapses at step 176 and the failure checks of explicit.md#central-differences fire. The results then look like a finished run. The stop that FS-106 does give rests on round-off too (the verifier's finding 3 in #33): the square's dilatation settles into a period-2 cycle, and only a shape mode seeded by round-off throws it out, so a change in the order of the floating-point operations (FS-235) can move the stop or remove it. The owner decided on 2026-12-25 that a further stop goes into this follow-up task, not into FS-106; until it is done, the doc of `Outcome::Completed` says that it does not certify the result.

**Candidates** (to be weighed when the task is detailed): stop when the balance error (explicit.md#energies) exceeds a limit far above any physical run, for example 1; stop when Δt grows past a multiple of the first step, which a forming run, whose elements only stretch and thin, does not reach; or both. The limits are tolerances, so they go into an ADR that the owner approves.

**Requirements:** R-EXP-01, R-EXP-03.

**Owned paths:** `crates/formsim-explicit/` (the failure checks and their tests); explicit.md#central-differences for the new check.

**Contracts:** `ExplicitError` gains a variant, which FS-111's exhaustive mapping then needs.

**Pitfalls:** the balance error is large at the first contact while every energy is small (FS-106's dome: 2.37 % in step 991); a limit must not fire there. The check must not depend on round-off: a test should start the square off its symmetry, not rely on round-off to break it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An ADR (Needs owner: yes) fixes the stop's limits; the owner approves it before the implementation
- [ ] #2 At the time-step factor 0.9, the single free square of FS-106's criterion 6, started off its symmetry, stops with an error before its end time of 1 ms, instead of completing
- [ ] #3 FS-106's dome smoke test and its energy test still complete: the stop does not fire at the first contact
- [ ] #4 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Public items documented; the theory chapter updated if a formula changed
- [ ] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [ ] #6 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
- [ ] #7 Student-facing errors are dialogs with cause and fix; UI strings are in the string table
<!-- DOD:END -->
