---
id: FS-017
title: >-
  formsim-core testing: wrong small entries in tangent checks, and a determinism
  helper
status: To Do
assignee: []
created_date: '2026-12-13T12:38:57Z'
updated_date: '2026-12-13T12:39:09Z'
labels:
  - lane-core
milestone: m-1
dependencies:
  - FS-005
ordinal: 17000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-ups from FS-005 (#9): two additions to `formsim_core::testing` that the later lanes' tests need. To Do: preparation details the interface, the acceptance criteria with sources and tolerances, the tier and the owned paths (`crates/formsim-core/`) before it becomes Ready. It changes public items of formsim-core, so the task names them.

1. **Wrong small entries in tangent checks.** `check_gradient` and `check_jacobian` judge every entry against one scale, the largest |a| or |d| of all entries. A wrong entry that is small next to the largest one therefore passes: in a consistent tangent, a coupling term several orders smaller than the diagonal can be wrong, or have the wrong sign, and the check still passes. This matters for the tangent checks of FS-104, FS-105, FS-207 and FS-302 (FS-005's round 1 verdict). Options to weigh: a per-entry or per-row scale as an option in `FdOptions`, or a second check with its own documented rule; either way the finite-difference error at small entries must stay below the allowed error, which the task shows with a test.
2. **A determinism helper.** Each crate's determinism test (ADR-0005) runs a closure in rayon pools of 1, 2, 3, 7 and 16 threads (`ThreadPoolBuilder::install`, never the global pool) and compares the results bit for bit. A helper in `testing` that does this would shorten each such test (FS-005's handoff note).
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Public items documented; the theory chapter updated if a formula changed
- [ ] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->
