---
id: FS-288
title: 'CLI: a panic inside the run exits with status 1 and a message'
status: To Do
assignee: []
created_date: '2026-12-25T21:14:30Z'
updated_date: '2026-12-26T20:31:48Z'
labels:
  - tier-b
  - lane-api
dependencies:
  - FS-108
  - FS-287
ordinal: 288000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From FS-108's review (#40, round 1); a question for the owner, because the fix adds a string-table entry. A panic inside the run (a solver bug) ends `formsim run` with Rust's status 101 and its English panic message, after stdout has named the run folder. `main.rs`'s contract gives status 1 for "the run started and did not complete", and scripts test for it.

Proposal: `run` catches a panic of `prepared.run` (`std::panic::catch_unwind`), writes it to `log.txt` as an ERROR line and to stderr as a new CLI error entry (for example `cli.run.panic`: the cause, a bug in FormSim, and the fix, report it with the log file), and returns status 1. The results stay readable up to the last state written, as for a solver failure. It depends on FS-287, so that a failing log write cannot turn the panic's handling into an abort.

**Decided by the owner on 2026-12-26:** the proposal, with status 1. A separate status for an internal error was not chosen: it would change the CLI's exit-status contract, and status 1 ("the run started and did not complete") covers the case; the message says that it is a bug.

**Requirements:** R-UX-01, R-API-02.

**Owned paths:** `crates/formsim-cli/src/run.rs`, `crates/formsim-cli/tests/`; one new entry in the CLI section of `formsim-api`'s string table (a compatible change, ADR-0011).

**Contracts:** none changed; a new string-table entry is compatible (ADR-0011).

**Pitfalls:** a test needs a panic inside the run that no valid project gives; a test-only hook in the CLI is a hidden convention unless the task names it. Settle how the test makes the panic when the task is detailed.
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-26 · Opus 5.5 (orchestrator) · Decided by the owner in the decisions session: option (a), the proposal: catch the panic, an ERROR line in log.txt and a new CLI error entry on stderr with its cause and fix, exit status 1. How a test makes the panic is settled when the task is detailed.
<!-- SECTION:NOTES:END -->
