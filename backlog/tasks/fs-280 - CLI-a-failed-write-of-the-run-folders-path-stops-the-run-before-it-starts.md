---
id: FS-280
title: 'CLI: a failed write of the run folder''s path stops the run before it starts'
status: To Do
assignee: []
created_date: '2026-12-25T13:50:46Z'
updated_date: '2026-12-27T07:59:15Z'
labels:
  - tier-c
  - lane-api
dependencies:
  - FS-108
  - FS-287
ordinal: 280000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From FS-108's review (#38). The run folder's path on stdout is what scripts read, yet `run` ignores a failed write of it, as it ignores every write error, so that a closed pipe never stops a run. A script whose pipe closed then loses the path while the run goes on. Options: (a) keep ignoring it, as now; (b) stop before the run starts, with status 2, leaving the run folder with its log.

**Decided by the owner on 2026-12-26: (b).** When the write or the flush of the path fails in step 4, `run` stops before step 5 with status 2: no run starts and no results file is written, as status 2 promises. The failure gets a new CLI error entry with its cause and fix, on stderr (whose own write errors stay ignored) and in `log.txt`, so that the run folder left behind explains itself. Write errors on stdout or stderr after step 4 are still ignored, as now. `main.rs`'s list of status 2's causes names the new one.

The scaffold (#46, merged as 7eb4df8, shared with FS-287 and FS-288) holds the step's two functions and `output::message` with `todo!()` bodies, the entry `cli.folder.write`, four ignored unit tests and one ignored integration test. FS-280 comes after FS-287, whose writer carries the error's line into `log.txt`.

**Requirements:** R-UX-01 (cause and fix), R-UX-04 (strings in the table), R-API-02.

**Owned paths:** `crates/formsim-cli/src/run.rs` (`print_folder`, `folder_write_lines`, `run`'s step 4 and its doc); `crates/formsim-cli/src/output.rs` (`message`); `crates/formsim-cli/src/main.rs` (the module doc's stdout and status 2); `crates/formsim-cli/tests/folder_write.rs` (only its `#[ignore]`); `crates/formsim-cli/tests/dependencies.rs` (only `OPEN_SCAFFOLDS`); `CHANGELOG.md`. The entry `cli.folder.write` is done in the scaffold; change it only with the owner.

**Contracts:** the CLI's exit statuses keep their meaning: status 2 is "no run started", and this adds a cause to it. The new string-table entry is compatible (ADR-0011).

**Interface:** the scaffold:

```rust
// crates/formsim-api/src/strings/cli.rs, done:
FOLDER_WRITE = "cli.folder.write", "cannot write the run folder's path {folder} to stdout: {error}",
    fix: "let stdout go to a terminal, to a file that can be written or to a program that reads it, and run the project again";

// crates/formsim-cli/src/output.rs, todo!():
pub(crate) fn message(entry: &'static Entry, args: &[Arg<'_>]) -> String;

// crates/formsim-cli/src/run.rs, todo!():
pub(crate) fn print_folder(stdout: &mut (dyn Write + Send), folder: &Path) -> io::Result<()>;
pub(crate) fn folder_write_lines(folder: &Path, error: &io::Error) -> Vec<String>;

// #[ignore = "FS-280"]; remove the attributes and change nothing else in them:
// output.rs: the_message_of_an_error_is_its_cause_and_fix_without_the_id
// run.rs: the_folders_path_is_written_with_a_newline_and_then_flushed,
//   a_failed_write_or_flush_of_the_folders_path_is_returned,
//   a_failed_write_of_the_folders_path_gives_the_error_with_its_cause_fix_and_folder
// tests/folder_write.rs (Windows only):
//   a_stdout_that_cannot_be_written_stops_the_run_before_it_starts_with_status_2
```

**The work, in order:**

1. `message`, `print_folder` and `folder_write_lines`, as their doc comments say.
2. `run`: make the log's dispatcher (FS-287's `log_writer_dispatch`) right after step 3, before step 4, so that step 4 can log. Step 4 becomes `print_folder(stdout, prepared.folder())`. On its error: write `message(cli::FOLDER_WRITE, …)` into `log.txt` as one ERROR event, inside `tracing::dispatcher::with_default` with the dispatcher; print `folder_write_lines` on stderr, also with `--quiet`; then FS-287's `print_log_warning`; and return status 2. Steps 5 to 8 do not change.
3. The doc comments: `run`'s step 4 and its paragraph on write errors (a failed write of the path stops the run; later write errors on stdout and stderr are still ignored); `main.rs`'s stdout ("nothing when the log file cannot be created" gains the new case) and its status 2, whose causes name "the run folder's path could not be written to stdout".
4. `CHANGELOG.md`, under "Unreleased", a heading "### Changed": `formsim run` stops with status 2, before the run starts, when it cannot write the run folder's path to stdout, with the error on stderr and in `log.txt` (FS-280).
5. Remove "FS-280" from `OPEN_SCAFFOLDS` in `tests/dependencies.rs`, every `scaffold for FS-280` attribute, and the `#[ignore = "FS-280"]` of `tests/folder_write.rs`, which the check reads too.

**Pitfalls:**
- The integration test runs only on Windows, which CI uses: there, a stdout that is a read-only file fails each write with ERROR_ACCESS_DENIED (os error 5). On Unix, Rust's stdout takes a closed or unwritable handle (EBADF) as a successful write, so no test there can see the failure.
- Rust's stdout also takes a missing handle (ERROR_INVALID_HANDLE on Windows) as a successful write: such a run goes on, as before. The docs promise the stop only for a write or a flush that reports an error.
- The log line has no message ID, as the facade's own failure lines in `log.txt` have none; `message` gives exactly the cause and the fix.
- `io::stdout()` is line-buffered, but the explicit flush stays: the flush's error is the one a closed pipe often gives.
- Status 2 promises that no run started: return before step 5, and before anything opens a results file.

**Out of scope:** write errors on stdout and stderr after step 4; FS-287's writer; FS-288's panic.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 print_folder writes the path and a newline, then flushes; the first error of the write or the flush comes back, and no flush follows a failed write (the_folders_path_is_written_with_a_newline_and_then_flushed, a_failed_write_or_flush_of_the_folders_path_is_returned)
- [ ] #2 output::message gives an entry's cause and fix without the ID and unescaped, and folder_write_lines gives cli.folder.write's lines with the run folder as the location (the_message_of_an_error_is_its_cause_and_fix_without_the_id, a_failed_write_of_the_folders_path_gives_the_error_with_its_cause_fix_and_folder)
- [ ] #3 When a write or the flush of the path reports an error, formsim run stops before the run starts, with status 2: an empty stdout, the error's two lines on stderr also with --quiet, only log.txt in the run folder, and the log's one ERROR line equal to stderr's first line without the ID; then print_log_warning (a_stdout_that_cannot_be_written_stops_the_run_before_it_starts_with_status_2, on Windows)
- [ ] #4 Write errors on stdout and stderr after step 4 are still ignored; run's doc (step 4) and main.rs's doc of stdout and of status 2 name the new case; CHANGELOG.md has the description's line under Changed; FS-280 is gone from OPEN_SCAFFOLDS
- [ ] #5 cargo xtask check passes
<!-- AC:END -->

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

2026-12-27 · Opus 5.5 (orchestrator) · Description, criteria and the scaffold's pull request, #46, shared with FS-287 and FS-288. Now depends on FS-287, whose writer carries this error into log.txt, so that the three change run.rs one after the other.

2026-12-27 · Opus 5.5 (orchestrator) · Round 1 of #46 approved with Should fix points, applied before the merge: the scaffold check also reads tests/, takes all of a task number's digits, counts only marks that name a task, and forbids a bare #[ignore], so the steps no longer edit OPEN_SCAFFOLDS' doc comment; the writer's tests are stronger; FS-287 gains print_log_warning, called at all three exits (FS-287, FS-280, FS-288), and keeps log_internal_errors(true) in place of false, so that an event that cannot be formatted still leaves a line; a compile_error! stops a build with panic = "abort". The criteria say so.

2026-12-27 · Opus 5.5 (orchestrator) · The scaffold merged as 7eb4df8 (#46) after two review rounds. The task meets the readiness rule except its dependency: it becomes Ready when FS-287 is Done.
<!-- SECTION:NOTES:END -->
