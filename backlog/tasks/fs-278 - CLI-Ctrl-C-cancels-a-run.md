---
id: FS-278
title: 'CLI: Ctrl-C cancels a run'
status: To Do
assignee: []
created_date: '2026-12-25T13:50:33Z'
labels:
  - tier-c
  - lane-api
dependencies:
  - FS-108
ordinal: 278000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From FS-108's scaffold (#38). Today Ctrl-C kills `formsim run`, and the results file then reads as a run that did not finish (R-EXP-03). With a handler, the progress callback returns `Control::Cancel`, the facade ends the run after the current step, which it writes as the last state, and the CLI prints `cli.run.cancelled`, which the scaffold added for this. The exit status of a cancelled run is to be settled (1, or 130 as shells give for SIGINT). A handler needs a dependency, such as the `ctrlc` crate, or code per platform: ask the owner before adding one.

**Requirements:** R-API-02, R-EXP-03.

**Owned paths:** to be set when the task is detailed: `crates/formsim-cli/src/` (the handler, the callback and the status).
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
