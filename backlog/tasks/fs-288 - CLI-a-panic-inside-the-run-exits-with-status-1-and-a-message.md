---
id: FS-288
title: 'CLI: a panic inside the run exits with status 1 and a message'
status: To Do
assignee: []
created_date: '2026-12-25T21:14:30Z'
updated_date: '2026-12-27T07:59:16Z'
labels:
  - tier-b
  - lane-api
dependencies:
  - FS-108
  - FS-287
  - FS-280
ordinal: 288000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From FS-108's review (#40, round 1). A panic inside the run (a solver bug) ends `formsim run` with Rust's status 101 and its English panic message, after stdout has named the run folder. `main.rs`'s contract gives status 1 for "the run started and did not complete", and scripts test for it.

Proposal: `run` catches a panic of `prepared.run` (`std::panic::catch_unwind`), writes it to `log.txt` as an ERROR line and to stderr as a new CLI error entry (the cause, a bug in FormSim, and the fix, report it with the log file), and returns status 1. The results stay readable up to the last state written, as for a solver failure. It depends on FS-287, so that a failing log write cannot turn the panic's handling into an abort.

**Decided by the owner on 2026-12-26:** the proposal, with status 1. A separate status for an internal error was not chosen: it would change the CLI's exit-status contract, and status 1 ("the run started and did not complete") covers the case; the message says that it is a bug.

**How the tests make the panic** (the open point of 2026-12-26, settled here): no valid project makes the run panic, and a test-only hook in the CLI would be a hidden convention. So the tests call `catch_panic` with closures that panic, and `panic_lines`; `run`'s use of the two is a few lines, which the review reads.

The scaffold (#46, merged as 7eb4df8, shared with FS-287 and FS-280) holds the two functions with `todo!()` bodies, the entries `cli.run.panic` and `cli.run.panic.no_message`, and four ignored tests. FS-288 comes last of the three.

**Requirements:** R-UX-01 (cause and fix), R-UX-04 (strings in the table), R-API-02.

**Owned paths:** `crates/formsim-cli/src/run.rs` (`catch_panic`, `panic_lines`, `run`'s step 6 and its doc); `crates/formsim-cli/src/main.rs` (the module doc's status 1); `crates/formsim-cli/tests/dependencies.rs` (only `OPEN_SCAFFOLDS`); `CHANGELOG.md`. The two entries are done in the scaffold; change them only with the owner.

**Contracts:** the CLI's exit statuses keep their meaning: a panic inside the run is status 1, "the run started and did not complete". The new string-table entries are compatible (ADR-0011).

**Interface:** the scaffold:

```rust
// crates/formsim-api/src/strings/cli.rs, done:
RUN_PANIC = "cli.run.panic", "the run stopped at an internal error in FormSim: {message}",
    fix: "report it as a bug in FormSim, with the log file {file}; the results file is readable up to the last state written";
RUN_PANIC_NO_MESSAGE = "cli.run.panic.no_message", "a panic without a message";

// crates/formsim-cli/src/run.rs, todo!():
pub(crate) fn catch_panic<R>(f: impl FnOnce() -> R) -> Result<R, String>;
pub(crate) fn panic_lines(message: &str, log: &Path) -> Vec<String>;

// #[ignore = "FS-288"]; remove the attributes and change nothing else in them (run.rs):
// catch_panic_gives_the_value_when_nothing_panics, catch_panic_gives_the_message_of_a_panic,
// catch_panic_gives_a_text_for_a_panic_without_a_message,
// a_panic_gives_the_error_with_its_cause_fix_and_log_file
```

**The work, in order:**

1. `catch_panic` and `panic_lines`, as their doc comments say.
2. `run`'s step 6: `prepared.run(…)` inside `catch_panic`, inside `tracing::dispatcher::with_default` as now. On `Err(message)`: write `output::message(cli::RUN_PANIC, …)` (FS-280's) into `log.txt` as one ERROR event, with the dispatcher; print `panic_lines` of the message and the log file's path on stderr, also with `--quiet`; then FS-287's `print_log_warning`; and return status 1. Steps 7 and 8 do not run then: a panic leaves no `Run` to report.
3. The doc comments: `run`'s step 6 and its status list; `main.rs`'s status 1, which also covers a panic inside the run, an internal error that `cli.run.panic` reports. Rust's own panic message (the thread, the file and line, and the note on `RUST_BACKTRACE`) still comes first on stderr; say so where status 1 is described.
4. `CHANGELOG.md`, under "Unreleased", a heading "### Fixed": a panic inside the run ends `formsim run` with status 1 and an error with its cause and fix, on stderr and in `log.txt`, instead of status 101 (FS-288).
5. Remove "FS-288" from `OPEN_SCAFFOLDS` in `tests/dependencies.rs`, and every `scaffold for FS-288` attribute. The list is then empty; keep it and the check, which from then on allows no scaffold mark in the CLI's sources and tests.

**Pitfalls:**
- A panic on a thread of the run's pool reaches `catch_panic` too: rayon resumes it, with its payload, on the thread that called the pool.
- `catch_unwind` catches nothing if a profile sets `panic = "abort"`; the workspace's profiles keep the default, `unwind`, and the scaffold's `compile_error!` in `run.rs` stops a build without it. Keep both.
- The results file: the panic unwinds through the facade, whose results writer, dropped, writes the records it holds but no end record; the file then reads as not finished and is readable up to its last complete record (`docs/formats/results.md`). Nothing in the CLI needs to close it.
- During the unwind, the results writer logs a warning through `tracing`: it goes through FS-287's writer, which never panics. That is why this task comes after FS-287.
- The payload of `panic!("literal")` is a `&str`, and of a formatted `panic!` a `String`; any other payload gets `cli.run.panic.no_message`'s text.

**Out of scope:** Rust's own panic message on stderr, with the panic's file and line, which stays, and a panic hook (decided by the owner on 2026-12-27: `log.txt` gets FormSim's error with the panic's message only, and running the same project again reproduces the panic, since runs are bit-identical, ADR-0005); panics outside `prepared.run`; a separate exit status for internal errors (not chosen).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 catch_panic gives f's value, or the panic's message: a &str or String payload as it is, line breaks included, and cli.run.panic.no_message's text for any other payload (catch_panic_gives_the_value_when_nothing_panics, catch_panic_gives_the_message_of_a_panic, catch_panic_gives_a_text_for_a_panic_without_a_message)
- [ ] #2 panic_lines gives cli.run.panic's lines with the log file as the location, the message's line breaks escaped (a_panic_gives_the_error_with_its_cause_fix_and_log_file)
- [ ] #3 A panic inside prepared.run ends formsim run with status 1: the message as one ERROR line in log.txt, panic_lines on stderr also with --quiet, then print_log_warning; no test-only hook in the CLI
- [ ] #4 run's doc (step 6 and its statuses) and main.rs's doc of status 1 cover the panic and say that Rust's own panic message comes first on stderr; CHANGELOG.md has the description's line under Fixed; OPEN_SCAFFOLDS is empty, and its check stays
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
2026-12-26 · Opus 5.5 (orchestrator) · Decided by the owner in the decisions session: option (a), the proposal: catch the panic, an ERROR line in log.txt and a new CLI error entry on stderr with its cause and fix, exit status 1. How a test makes the panic is settled when the task is detailed.

2026-12-27 · Opus 5.5 (orchestrator) · Description, criteria and the scaffold's pull request, #46, shared with FS-287 and FS-280. The tests make the panic through catch_panic with closures that panic; run's wiring is read in review. Now also depends on FS-280, so that the three change run.rs one after the other.

2026-12-27 · Opus 5.5 (orchestrator) · Round 1 of #46 approved with Should fix points, applied before the merge: the scaffold check also reads tests/, takes all of a task number's digits, counts only marks that name a task, and forbids a bare #[ignore], so the steps no longer edit OPEN_SCAFFOLDS' doc comment; the writer's tests are stronger; FS-287 gains print_log_warning, called at all three exits (FS-287, FS-280, FS-288), and keeps log_internal_errors(true) in place of false, so that an event that cannot be formatted still leaves a line; a compile_error! stops a build with panic = "abort". The criteria say so.

2026-12-27 · Opus 5.5 (orchestrator) · The scaffold merged as 7eb4df8 (#46) after two review rounds. The owner decided on 2026-12-27 to keep Rust's own panic message on stderr, with its file and line, and no panic hook; Out of scope says so. The task becomes Ready when FS-287 and FS-280 are Done.
<!-- SECTION:NOTES:END -->
