---
id: FS-291
title: A command that runs the full M1 dome and its checks
status: To Do
assignee: []
created_date: '2026-12-26T06:30:48Z'
labels:
  - tier-b
  - lane-validation
dependencies:
  - FS-110
ordinal: 291000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From FS-110's review (#42, round 1). The full M1 dome (2688 elements, about 2 minutes on 16 threads) is checked only by hand: its test in `crates/formsim-api/tests/m1_dome.rs` reads a results file when `FORMSIM_DOME_RESULTS` names one, and otherwise prints a note and checks nothing. A command that runs the full dome and its checks in one step would let anyone repeat the validation log's entry, and later a scheduled job could keep the benchmark history (the plan's benchmark history in M6).

Proposal: `cargo xtask dome` (name to be settled) runs `formsim run` on `benchmarks/dome/` in release mode, then the full-dome checks on its results, and prints the log's table; CI does not run it. To be detailed before Ready: the command's name and output, whether it writes into `docs/validation/log.md` or only prints, and how it finds the run folder (the path `formsim run` prints on stdout).

**Owned paths:** `xtask/src/` (the new command); `benchmarks/dome/README.md` and `docs/validation/m1-demo.md` (the command in place of the two steps).

**Contracts:** none.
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
