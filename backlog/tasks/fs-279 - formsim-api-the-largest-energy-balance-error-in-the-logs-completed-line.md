---
id: FS-279
title: 'formsim-api: the largest energy balance error in the log''s completed line'
status: To Do
assignee: []
created_date: '2026-12-25T13:50:44Z'
updated_date: '2026-12-26T19:19:32Z'
labels:
  - tier-c
  - lane-api
  - contract
dependencies:
  - FS-108
ordinal: 279000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From FS-108's review (#38). With `--quiet`, the largest energy balance error of a completed run is in neither stderr nor `log.txt`, though it tells whether the run can be trusted (ADR-0011, `Outcome::Completed`): the facade's `api.log.run_completed` gives no balance figure. Add it to that line, as `cli.run.completed` gives it on stderr. Changing an entry's text is a change of formsim-api's contract (ADR-0011, Compatibility), so the owner approves the new text first.

**Requirements:** R-API-02.

**Owned paths:** to be set when the task is detailed: `crates/formsim-api/src/` (the log line and its entry).

**Contracts:** formsim-api v0's string table (ADR-0011).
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
2026-12-26 · Opus 5.5 (orchestrator) · ADR-0013 (FS-290): this task waits for M2's decision on the energy balance figure a run reports (FS-230, FS-234). The log's completed line then gives the same figure as `formsim run`'s `cli.run.completed`; until then neither line changes.
<!-- SECTION:NOTES:END -->
