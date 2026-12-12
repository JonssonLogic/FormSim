---
id: FS-011
title: Test the output that cargo xtask check prints
status: To Do
assignee: []
created_date: '2026-12-12T06:42:33Z'
labels:
  - tier-b
  - lane-process
dependencies: []
ordinal: 11000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from the review of FS-010 (#4). The `-- <step>: ok/FAILED` lines, the headers in the default mode and the one-line-per-step output of `--quiet` are printed by `run` in xtask/src/check.rs and have no automated test. Refactor the printing into a function that writes to an `impl std::io::Write` (for example `run_steps(steps, mode, &mut out)`), and test it with fake steps that pass, fail and cannot start, in both modes.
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
