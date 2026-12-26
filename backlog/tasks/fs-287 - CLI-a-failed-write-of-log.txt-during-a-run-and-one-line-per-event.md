---
id: FS-287
title: 'CLI: a failed write of log.txt during a run, and one line per event'
status: To Do
assignee: []
created_date: '2026-12-25T21:14:19Z'
updated_date: '2026-12-26T20:26:29Z'
labels:
  - tier-b
  - lane-api
dependencies:
  - FS-108
ordinal: 287000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From FS-108's review (#40, round 1); a question for the owner, because the fix adds a string-table entry. A write to `log.txt` that fails during a run (a full disk, for example) is open in `log_dispatch`'s doc comment, and today:

- tracing-subscriber 0.3.24's `fmt()` sets `log_internal_errors(true)` by default, so for each event it cannot write it prints the English line `[tracing-subscriber] Unable to write an event to the Writer …` on the process's stderr: not from the string table, and past the `stderr` that `cli` is given.
- It prints that line while it holds the `Mutex<File>` guard. If stderr fails too, `eprintln!` panics and poisons the mutex; the next event then panics in `lock().expect("lock poisoned")`, and if that event comes from a `Drop` during the unwind, the process aborts instead of exiting with status 1. Found by reading; the review's silent-failure-hunter reproduced the abort in a scratch program.
- The subscriber escapes ESC and the C1 controls but not `\n`, so a message that quotes project text with a newline spans several lines of `log.txt`, although the doc comment says "one line per event".

Options: (a) `.log_internal_errors(false)`: lines are lost without a word; (b) a writer that keeps the first I/O error, and a new CLI warning entry (for example `cli.log.write`) that the run prints once at its end, with the cause and the fix; the run's status stays as the run decides. The review recommends (b). Either way, newlines in a message are escaped as `\n` so that each event stays one line.

**Decided by the owner on 2026-12-26: (b).** The writer keeps the first I/O error and prints nothing while it holds the file's lock; the run prints one CLI warning at its end, with the cause and the fix, through the string table; the run's exit status stays as the run decides. Stopping the run at the first failed log write was not chosen: the results file is what counts, and a full disk stops the run through the results writer's own error.

**Requirements:** R-UX-01 (cause and fix), R-API-02.

**Owned paths:** `crates/formsim-cli/src/run.rs` (`create_log`, `log_dispatch`), `crates/formsim-cli/tests/`; for (b), one new entry in the CLI section of `formsim-api`'s string table (a compatible change, ADR-0011).

**Contracts:** none changed; a new string-table entry is compatible (ADR-0011).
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
2026-12-26 · Opus 5.5 (orchestrator) · Decided by the owner in the decisions session: option (b), the first write error kept and one warning at the end of the run, with its cause and fix; the exit status unchanged. Newlines escaped as \n either way. The task still needs its criteria before Ready.
<!-- SECTION:NOTES:END -->
