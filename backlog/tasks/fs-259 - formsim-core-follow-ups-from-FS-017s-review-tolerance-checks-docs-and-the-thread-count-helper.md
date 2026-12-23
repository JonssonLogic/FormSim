---
id: FS-259
title: >-
  formsim-core follow-ups from FS-017's review: tolerance checks, docs and the
  thread-count helper
status: To Do
assignee: []
created_date: '2026-12-23T00:25:09Z'
labels:
  - tier-b
  - lane-core
milestone: m-2
dependencies:
  - FS-017
ordinal: 259000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from the review of FS-017 (#17, rounds 1 and 2):

- FdOptions does not validate rtol and atol. With rtol >= 2 or an infinite atol, every finite entry passes, even one with the wrong sign. Under FdScale::Entry, a negative or NaN tolerance fails the check but reports a correct entry, because the ratios turn upside down or all tie at infinity. Rejecting such tolerances adds a panic or an error to FS-005's functions, so the detailing decides it with the owner.
- Docs that FS-017 left out of date, outside its paths:
  - the crate summary in crates/formsim-core/src/lib.rs, which describes testing without check_thread_counts;
  - ARCHITECTURE.md's formsim-core row, which lists the test utilities without the thread-count check;
  - "FS-005 provides the helpers" in ARCHITECTURE.md's "Threads and determinism", which could name check_thread_counts;
  - "Testing and validation", which could say that tangents with small coupling terms are checked with FdScale::Entry.
- FS-005's tests/par.rs keeps its own THREAD_COUNTS and its own loop over the pools; move it to check_thread_counts.
- Round 2's three Should fix points, introduced by round 1's fix:
  - testing.rs:84 and :115 say "the default of 0 suits Global". That is too broad: under the default options, f = 1e3 + 1e-4·x0 at x0 = 0.5 fails its correct gradient (error 1.24e-8 against an allowed 1e-10).
  - The comment at tests/fd_scale.rs:300-302 says "max(a, d) would be −1 for every entry"; in the first check it is −1, −0.6 and −1.
  - tests/fd_scale.rs:103 has a bare assert!(… .is_err()) with no failure message.

Owned paths, criteria and tests come with the detailing.
<!-- SECTION:DESCRIPTION:END -->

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
