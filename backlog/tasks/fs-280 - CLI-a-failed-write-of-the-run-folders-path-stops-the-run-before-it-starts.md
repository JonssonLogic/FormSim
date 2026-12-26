---
id: FS-280
title: 'CLI: a failed write of the run folder''s path stops the run before it starts'
status: To Do
assignee: []
created_date: '2026-12-25T13:50:46Z'
updated_date: '2026-12-26T20:32:59Z'
labels:
  - tier-c
  - lane-api
dependencies:
  - FS-108
ordinal: 280000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From FS-108's review (#38); a question for the owner. The run folder's path on stdout is what scripts read, yet the scaffold ignores a failed write of it, as it ignores every write error, so that a closed pipe never stops a run. A script whose pipe closed then loses the path while the run goes on. Options: (a) keep ignoring it, as now; (b) stop before the run starts, with status 2, leaving the run folder with its empty log. (a) needs no work; (b) changes `run`'s step 4 and gets a test.

**Decided by the owner on 2026-12-26: (b).** When the write or the flush of the path fails in step 4, `run` stops before step 5 with status 2: no run starts and no results file is written, as status 2 promises. The failure gets a new CLI error entry with its cause and fix, on stderr (whose own write errors stay ignored) and in `log.txt`, so that the run folder left behind explains itself. Write errors on stdout or stderr after step 4 are still ignored, as now. `main.rs`'s list of status 2's causes names the new one.

**Owned paths:** `crates/formsim-cli/src/run.rs` (step 4 and its doc), `crates/formsim-cli/src/main.rs` (the doc of status 2), `crates/formsim-cli/tests/`; one new entry in the CLI section of `formsim-api`'s string table (a compatible change, ADR-0011).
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
2026-12-26 · Opus 5.5 (orchestrator) · Decided by the owner in the decisions session: option (b), stop before the run starts with status 2, with a new CLI error entry (cause and fix) on stderr and in log.txt. The orchestrator added the error entry to the option; the description now says so, with the owned paths. The task still needs its criteria before Ready.
<!-- SECTION:NOTES:END -->
