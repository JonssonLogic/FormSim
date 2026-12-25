---
id: FS-280
title: 'CLI: should a failed write of the run folder''s path stop the run?'
status: To Do
assignee: []
created_date: '2026-12-25T13:50:46Z'
labels:
  - tier-c
  - lane-api
  - needs-owner
dependencies:
  - FS-108
ordinal: 280000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From FS-108's review (#38); a question for the owner. The run folder's path on stdout is what scripts read, yet the scaffold ignores a failed write of it, as it ignores every write error, so that a closed pipe never stops a run. A script whose pipe closed then loses the path while the run goes on. Options: (a) keep ignoring it, as now; (b) stop before the run starts, with status 2, leaving the run folder with its empty log. (a) needs no work; (b) changes `run`'s step 4 and gets a test.

**Owned paths:** `crates/formsim-cli/src/run.rs` (step 4), if (b).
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
