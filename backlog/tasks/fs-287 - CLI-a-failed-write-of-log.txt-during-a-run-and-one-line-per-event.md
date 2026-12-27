---
id: FS-287
title: 'CLI: a failed write of log.txt during a run, and one line per event'
status: Ready
assignee: []
created_date: '2026-12-25T21:14:19Z'
updated_date: '2026-12-27T07:59:14Z'
labels:
  - tier-b
  - lane-api
dependencies:
  - FS-108
ordinal: 287000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From FS-108's review (#40, round 1). A write to `log.txt` that fails during a run (a full disk, for example) is open in `log_dispatch`'s doc comment, and today:

- tracing-subscriber 0.3.24's `fmt()` sets `log_internal_errors(true)` by default, so for each event it cannot write it prints the English line `[tracing-subscriber] Unable to write an event to the Writer …` on the process's stderr: not from the string table, and past the `stderr` that `cli` is given.
- It prints that line while it holds the `Mutex<File>` guard. If stderr fails too, `eprintln!` panics and poisons the mutex; the next event then panics in `lock().expect("lock poisoned")`, and if that event comes from a `Drop` during the unwind, the process aborts instead of exiting with status 1. Found by reading; the review's silent-failure-hunter reproduced the abort in a scratch program.
- The subscriber escapes ESC and the C1 controls but not `\n`, so a message that quotes project text with a newline spans several lines of `log.txt`, although the doc comment says "one line per event".

Options: (a) `.log_internal_errors(false)`: lines are lost without a word; (b) a writer that keeps the first I/O error, and a new CLI warning entry that the run prints once at its end, with the cause and the fix; the run's status stays as the run decides. Either way, newlines in a message are escaped as `\n` so that each event stays one line.

**Decided by the owner on 2026-12-26: (b).** The writer keeps the first I/O error and prints nothing while it holds the file's lock; the run prints one CLI warning at its end, with the cause and the fix, through the string table; the run's exit status stays as the run decides. Stopping the run at the first failed log write was not chosen: the results file is what counts, and a full disk stops the run through the results writer's own error.

The scaffold (#46, merged as 7eb4df8, shared with FS-280 and FS-288, since all three change `run.rs`) holds the writer, its dispatcher, `print_log_warning` and the warning's lines with `todo!()` bodies, the entry `cli.log.write`, and eleven ignored tests. FS-287 comes first of the three: FS-280 and FS-288 log their errors through this writer.

**Requirements:** R-UX-01 (cause and fix), R-UX-04 (strings in the table), R-API-02.

**Owned paths:** `crates/formsim-cli/src/run.rs` (the writer, `log_writer_dispatch`, `log_write_lines`, `run`'s steps 3, 6 and 7, and the removal of `log_dispatch`); `crates/formsim-cli/src/output.rs` (`warning_lines`); `crates/formsim-cli/tests/dependencies.rs` (only `OPEN_SCAFFOLDS`); `CHANGELOG.md`. The entry `cli.log.write` in `formsim-api`'s string table is done in the scaffold; change it only with the owner.

**Contracts:** none changed; the new string-table entry is compatible (ADR-0011).

**Interface:** the scaffold:

```rust
// crates/formsim-api/src/strings/cli.rs, done:
LOG_WRITE = "cli.log.write", "the log file {file} is incomplete: writing to it failed: {error}",
    fix: "check that the disk has free space and that FormSim may write to the run folder; the results and the exit status do not depend on the log";

// crates/formsim-cli/src/output.rs, todo!():
pub(crate) fn warning_lines(entry: &'static Entry, args: &[Arg<'_>], file: Option<&Path>) -> Vec<String>;

// crates/formsim-cli/src/run.rs, todo!():
#[derive(Clone)]
pub(crate) struct LogWriter { shared: Arc<Mutex<LogFile>> }
struct LogFile { file: Box<dyn Write + Send>, first_error: Option<io::Error> }
impl LogWriter {
    pub(crate) fn new(file: impl Write + Send + 'static) -> Self;
    pub(crate) fn take_first_error(&self) -> Option<io::Error>;
}
impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for LogWriter { type Writer = LogEvent<'a>; }
pub(crate) struct LogEvent<'a> { writer: &'a LogWriter }
impl Write for LogEvent<'_> { /* write, flush */ }
pub(crate) fn log_writer_dispatch(writer: LogWriter) -> tracing::Dispatch;
pub(crate) fn print_log_warning(writer: &LogWriter, log: &Path, quiet: bool, stderr: &mut (dyn Write + Send));
pub(crate) fn log_write_lines(log: &Path, error: &io::Error) -> Vec<String>;

// #[ignore = "FS-287"]; remove the attributes and change nothing else in them:
// output.rs: a_warning_of_the_command_line_has_its_cause_fix_and_file
// run.rs: the_writer_dispatch_writes_one_line_per_event_without_colours_from_info_on,
//   each_event_is_one_line_with_its_line_breaks_escaped,
//   an_event_is_written_whole_into_a_file_that_takes_part_of_each_write,
//   an_event_that_cannot_be_formatted_still_leaves_a_line,
//   a_failed_write_is_kept_and_the_later_events_are_still_written,
//   the_first_error_is_kept_not_a_later_one, a_failed_flush_is_kept_and_reported_as_a_success,
//   a_poisoned_lock_neither_panics_nor_loses_an_event,
//   a_failed_log_write_gives_the_warning_with_its_cause_fix_and_log_file,
//   the_log_warning_is_printed_once_and_not_with_quiet
```

**The work, in order:**

1. `warning_lines`, as `error_lines` but with `Severity::Warning`; its doc comment gives the first line. (`output::message`, next to it, is FS-280's.)
2. `LogWriter`, `LogEvent`, `log_writer_dispatch`, `print_log_warning` and `log_write_lines`, as their doc comments say.
3. `run`: wrap the file from `create_log` (step 3) in a `LogWriter`, keep one clone, and give the other to `log_writer_dispatch` in place of `log_dispatch` (step 6). After step 7, the run's diagnostics: `print_log_warning` of the kept clone, the log file's path, `--quiet` and stderr, before the line after the run (step 8). The exit status does not change.
4. Remove `log_dispatch` and FS-108's test of it, `the_log_has_one_line_per_event_without_colours_from_info_on`: the scaffold's `the_writer_dispatch_writes_one_line_per_event_without_colours_from_info_on` is the same test through the writer and replaces it. This task decides that; it weakens nothing.
5. The doc comments: the module, `run` (steps 3, 6, 7 and 8, and the paragraph on write errors: the log's are reported once, as the warning) and `LogWriter` say what the code does.
6. `CHANGELOG.md`, under "Unreleased", a heading "### Fixed": a failed write of `log.txt` gives one warning with its cause and fix at the end of the run, instead of a line per lost event on stderr; each event in `log.txt` stays on one line, with its line breaks written as `\n` (FS-287).
7. Remove "FS-287" from `OPEN_SCAFFOLDS` in `tests/dependencies.rs`, and every `scaffold for FS-287` attribute.

**Pitfalls:**
- The `fmt` layer formats each event into one buffer and writes it with one `write_all` through a writer from `make_writer`; the buffer ends in the event's newline. Escape every `\r`, and every `\n` but that last byte.
- `write` returns `Ok(buf.len())`: the length of the buffer it was given, not of the escaped line. `write_all` slices its buffer by the count, so a longer count panics inside the subscriber.
- Hold the lock only to write to the file and to keep the error; nothing in the writer writes to stderr or panics. A poisoned lock is used as it is (`PoisonError::into_inner`): a panic elsewhere must not turn the log into a second panic, which during an unwind aborts the process (FS-288 relies on this).
- No `BufWriter`: a buffered line would be lost in an abort, and its error would come late. Write each escaped line with one `write_all`: a file that takes only part of a write, as a nearly full disk can, must still get the whole line.
- `log_internal_errors(true)` is the subscriber's default; write it out, so that it stays. An event that cannot be formatted then leaves the subscriber's own line in the log, not nothing; the subscriber would print on stderr only if the writer returned an error, which it never does. (Chosen after round 1 of #46; `false` would lose such an event without a trace.)
- `print_log_warning`'s test checks the warning once and not with `--quiet`; where `run` calls it (after step 7, before the line after the run) is read in review, since no test fills a disk.

**Out of scope:** FS-280's error and FS-288's panic, which use this writer; the facade's log lines; the results writer's own errors; errors that the system reports only when the file is synced or closed (a network drive, a quota): the writer never syncs, and dropping a `File` ignores the close's error, while the results writer syncs at its end for this reason.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each event is one line of log.txt, put into the file with one write_all: inside it every \r and \n is written as the two characters \r or \n, every other character as it is, and the event's own newline ends the line (each_event_is_one_line_with_its_line_breaks_escaped, an_event_is_written_whole_into_a_file_that_takes_part_of_each_write)
- [ ] #2 The first failed write or flush is kept, shared by the writer's clones and taken out by take_first_error, and after a take the next failure is kept anew; the layer gets Ok, for a write with the length of its own buffer, and later events are still written (a_failed_write_is_kept_and_the_later_events_are_still_written, the_first_error_is_kept_not_a_later_one, a_failed_flush_is_kept_and_reported_as_a_success)
- [ ] #3 A poisoned lock neither panics nor loses an event, in a write or a flush (a_poisoned_lock_neither_panics_nor_loses_an_event)
- [ ] #4 log_writer_dispatch writes INFO and up, one line per event with the UTC time, without colours or targets, with log_internal_errors(true), so that an event that cannot be formatted still leaves a line (the_writer_dispatch_writes_one_line_per_event_without_colours_from_info_on, an_event_that_cannot_be_formatted_still_leaves_a_line); run uses it, and log_dispatch with FS-108's test of it is gone
- [ ] #5 A failed log write gives the warning cli.log.write with its cause, fix and log file (a_failed_log_write_gives_the_warning_with_its_cause_fix_and_log_file, a_warning_of_the_command_line_has_its_cause_fix_and_file); print_log_warning prints it once and not with --quiet (the_log_warning_is_printed_once_and_not_with_quiet); run calls it after the run's diagnostics and before the line after the run, and the exit status stays the run's
- [ ] #6 The doc comments of the module, run and LogWriter say what the code does; CHANGELOG.md has the description's line under Fixed; FS-287 is gone from OPEN_SCAFFOLDS
- [ ] #7 cargo xtask check passes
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
2026-12-26 · Opus 5.5 (orchestrator) · Decided by the owner in the decisions session: option (b), the first write error kept and one warning at the end of the run, with its cause and fix; the exit status unchanged. Newlines escaped as \n either way. The task still needs its criteria before Ready.

2026-12-27 · Opus 5.5 (orchestrator) · Description, criteria and the scaffold's pull request, #46, shared with FS-280 and FS-288 since all three change run.rs. Implemented first of the three: FS-280 → FS-287, FS-288 → FS-280.

2026-12-27 · Opus 5.5 (orchestrator) · Round 1 of #46 approved with Should fix points, applied before the merge: the scaffold check also reads tests/, takes all of a task number's digits, counts only marks that name a task, and forbids a bare #[ignore], so the steps no longer edit OPEN_SCAFFOLDS' doc comment; the writer's tests are stronger; FS-287 gains print_log_warning, called at all three exits (FS-287, FS-280, FS-288), and keeps log_internal_errors(true) in place of false, so that an event that cannot be formatted still leaves a line; a compile_error! stops a build with panic = "abort". The criteria say so.

2026-12-27 · Opus 5.5 (orchestrator) · The scaffold merged as 7eb4df8 (#46) after two review rounds; round 1's ten Should fix points and three follow-ups went in before the merge, and round 2 approved them. Ready. FS-280 and FS-288 wait for it.
<!-- SECTION:NOTES:END -->
