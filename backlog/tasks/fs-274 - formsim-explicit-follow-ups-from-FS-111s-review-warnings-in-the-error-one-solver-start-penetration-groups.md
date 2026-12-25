---
id: FS-274
title: >-
  formsim-explicit follow-ups from FS-111's review: warnings in the error, one
  solver start, penetration groups
status: To Do
assignee: []
created_date: '2026-12-25T09:29:23Z'
labels:
  - tier-b
  - lane-explicit
milestone: m-2
dependencies:
  - FS-111
ordinal: 274000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-ups in formsim-explicit from FS-111's review (#36), where the facade meets FS-106's solver:

1. **The run's warnings in its error.** `ExplicitError` does not carry the run's warnings, so a failed run's beyond-table warning reaches only the log, never the run's diagnostics (ADR-0011, point 5, accepted by the owner until this task). Carry them, so that formsim-api puts them among a failed run's diagnostics as it does for a completed run.
2. **No English log line of its own.** `solver.rs` logs `Warning`'s English text with `tracing::warn!`, outside the string table (R-UX-04), and the facade logs the warning's diagnostic again after a completed run, so `log.txt` has it twice. Drop formsim-explicit's line together with 1.
3. **One solver start per run.** `Project::prepare_run` checks the setup with `Solver::new`, and FS-106's `run` starts the solver again: the setup's checks, the lumped masses, the tools' search structures and the first contact pass run twice. Let `run` take the checked start, or let the check be cheaper than a start.
4. **The initial penetrations in their groups.** The facade groups them into "behind the surface" (gap below −t0/2) and "within half the thickness" as formsim-explicit's own message does; a formsim-explicit function that gives the groups keeps that rule in one place.

**Requirements:** R-UX-01, R-UX-04.

**Owned paths:** to be set when the task is detailed: `crates/formsim-explicit/src/` (error, solver, run), and the call sites in `crates/formsim-api/src/` (run and its mapping).

**Contracts:** formsim-api's public API (ADR-0011) should not change; if it must, the task gets the `contract` label. `ExplicitError` is internal.

**Pitfalls:** FS-106's criterion 11 (one beyond-table warning per run, in the summary) and FS-111's warning tests must hold unchanged.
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
