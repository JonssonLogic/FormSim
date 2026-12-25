---
id: FS-108
title: 'CLI v0: formsim run, with progress output and a log'
status: Done
assignee:
  - '@implementer-c'
created_date: '2026-12-13T18:08:11Z'
updated_date: '2026-12-25T21:14:34Z'
labels:
  - tier-c
  - lane-api
milestone: m-1
dependencies:
  - FS-111
ordinal: 108000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The headless runner `formsim` in `formsim-cli`, on top of `formsim-api` and nothing else (R-API-01): `formsim run <project file>` validates the project, meshes it, runs the forming operation with progress on stderr, and writes the results and the log into a new run folder next to the project file; it prints diagnostics with their cause and fix and exits with a status that scripts can test (R-API-02). FS-110 runs the M1 dome demo with it. The scaffold (#38, merged as 50acf0f) holds the modules, the signatures, doc comments that settle every open point, the CLI section of the string table, the dependencies, and 45 tests, 41 of them ignored; the work is the function bodies.

**Requirements:** R-API-01 (the command line calls only the facade), R-API-02 (it runs JSON project files), R-UX-01 (every refusal gives the cause and the fix).

**Owned paths:** the function bodies of `crates/formsim-cli/src/` (`main.rs`, `args.rs`, `output.rs` and `run.rs`), and the body of `main`, which the comment in `main.rs` gives. The CLI section of `formsim-api`'s string table is complete in the scaffold, 17 entries; changing an entry's text is a contract change (ADR-0011), so ask before you change one. `crates/formsim-cli/tests/` may gain tests, but the scaffold's tests are only un-ignored, never changed. In FS-009's `tests/version.rs`, `long_flag_prints_version` and `short_flag_prints_version` stay unchanged; the scaffold replaces its four placeholder tests, `no_arguments_is_not_implemented`, `other_argument_is_not_implemented`, `version_flag_with_extra_arguments_is_not_implemented` and `non_unicode_argument_is_not_implemented`, which pin FS-009's "not implemented yet", with tests of this task's behaviour for the same inputs (AC #6). Shared files (implementer.md's hard rules): one CHANGELOG line. The scaffold added clap, tracing-subscriber and the dev-dependency toml, and cargo-deny accepts them; add no other dependency.

**Contracts:** none of its own; it uses `formsim-api` v0 (FS-111, ADR-0011) as published.

**Theory:** ARCHITECTURE.md: "Data flow" (the project folder and `runs/<timestamp>/`), "Threads and determinism" (`--threads` sets the size of the run's pool), "Error handling" (diagnostics; a non-zero exit status; `log.txt` in the run folder).

**Interface:** the merged scaffold. Its doc comments settle the arguments, the escaping, the numbers, the progress lines, the order of the diagnostics, the log and the exit statuses; follow them.

```rust
// main.rs
pub(crate) const SUCCESS: u8 = 0;
pub(crate) const RUN_FAILED: u8 = 1;
pub(crate) const NOT_STARTED: u8 = 2;
pub(crate) fn cli<I, T>(args: I, stdout: &mut (dyn Write + Send), stderr: &mut (dyn Write + Send)) -> u8
where I: IntoIterator<Item = T>, T: Into<OsString> + Clone;

// args.rs
pub(crate) enum Command { Run(RunArgs) }
pub(crate) struct RunArgs { pub(crate) project: PathBuf, pub(crate) threads: Option<NonZeroUsize>, pub(crate) quiet: bool }
pub(crate) fn command() -> clap::Command;
pub(crate) fn parse<I, T>(args: I) -> Result<Command, clap::Error>;

// output.rs: text and fix are implemented
pub(crate) fn text(entry: &'static Entry, args: &[Arg<'_>]) -> String;
pub(crate) fn fix(entry: &'static Entry, args: &[Arg<'_>]) -> String;
pub(crate) fn escape_controls(line: &str) -> String;
pub(crate) fn short(value: f64) -> String;
pub(crate) fn diagnostic_lines(diagnostic: &Diagnostic) -> Vec<String>;
pub(crate) fn error_lines(entry: &'static Entry, args: &[Arg<'_>], file: Option<&Path>) -> Vec<String>;
pub(crate) fn lines(severity: Severity, id: &str, message: &str, location: &Location) -> Vec<String>;
pub(crate) fn percent(time: f64, end_time: f64) -> u64;
pub(crate) fn progress_line(time: f64, end_time: f64) -> String;
pub(crate) struct ProgressLines { /* private */ }
impl ProgressLines { pub(crate) fn line(&mut self, time: f64, end_time: f64) -> Option<String>; }
pub(crate) fn completed_line(steps: u64, time: f64, states: u64, largest_balance_error: f64) -> String;
pub(crate) fn cancelled_line(steps: u64, time: f64, states: u64) -> String;

// run.rs
pub(crate) const LOG_FILE: &str = "log.txt";
pub(crate) fn run(args: &RunArgs, stdout: &mut (dyn Write + Send), stderr: &mut (dyn Write + Send)) -> u8;
pub(crate) fn create_log(folder: &Path) -> Result<File, Vec<String>>;
pub(crate) fn log_dispatch(file: File) -> tracing::Dispatch;
```

- `formsim run <PROJECT> [--threads N] [--quiet]`, parsed with clap's builder (ADR-0003). PROJECT is the project folder or the project file. `--threads` must be at least 1; without it the run uses as many threads as the machine runs at once. Neither option has a short form.
- Exit status 0 on success, 1 when the run fails, 2 for a refused project, a usage error, or a `log.txt` that cannot be created in the new run folder (`create_log`'s `cli.log.create`; the folder stays, empty).
- stdout names the run folder of every run that started, also one that fails, once `log.txt` is open and before the run starts, so that scripts can use it; besides it, stdout holds only clap's help and version. Progress, warnings, errors and the summary line go to stderr.
- `log.txt` in the run folder, written through `tracing-subscriber` (MIT; a dependency of this crate, named here as ARCHITECTURE.md's external-dependency rule requires), installed with `tracing::dispatcher::with_default` around `PreparedRun::run`, never as the global default.
- `formsim --version` keeps working (FS-009).
- The strings: every message the CLI prints comes from the CLI section of the facade's string table (R-UX-04), and so do the command's and options' descriptions in the help. Clap's own texts (the usage line, the help headings and its parse errors) stay clap's in M1: an exemption from R-UX-04 for this task.

**Pitfalls:**
- Every message the user sees comes from the facade's string table, not from string literals in the CLI (R-UX-04), apart from clap's own texts.
- Never configure rayon's global pool for a run: the facade runs it in its own pool of the requested size.
- An interrupted run (the process killed) leaves its results readable up to the last record (R-EXP-03); the CLI does nothing special for that.
- No test can catch two mistakes, the scaffold's mutation survivors, so the review reads them by eye: a `log.txt` that cannot be created gives status 2, not 1 (`run`'s step 3), and one `ProgressLines` serves the whole run, made before `prepared.run` and moved into the callback (step 6).

**Out of scope:** batches and benchmarks (later tasks), springback (M3), child-process runs from the app (FS-505), Ctrl-C handling.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 formsim run on the scaffold's small test project exits with status 0, creates runs/<timestamp>/forming.fsres and log.txt next to the project file, prints the run folder's path on stdout and nothing else there, and the results open with formsim-api's Results::open
- [x] #2 An invalid project exits with status 2, prints each diagnostic with its cause and fix on stderr, and creates no run folder
- [x] #3 A run that fails in the solver exits with status 1, prints the diagnostic on stderr and leaves the results file readable up to the failure
- [x] #4 The option --threads 3 runs the forming in a pool of 3 threads; --threads 0 and --threads x are usage errors with status 2
- [x] #5 Progress lines on stderr give the time and the percentage of the end time; --quiet prints only errors
- [x] #6 formsim --version and -V print the version: FS-009's long_flag_prints_version and short_flag_prints_version pass unchanged. FS-009's four placeholder tests give way to the scaffold's tests of their inputs: --help prints the help on stdout with status 0; no arguments, run without a project file, -v, run -V and a non-Unicode argument are usage errors with status 2 and nothing on stdout; --version extra, -V --version and --version followed by a non-Unicode argument print the version with status 0, because clap stops at the version flag
- [x] #7 formsim-cli depends on formsim-api and on no other formsim crate (a test reads its Cargo.toml); every message it prints, apart from clap's own texts, comes from the CLI section of the string table, and every ID in that section is used by formsim-cli (a test)
- [x] #8 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance tests pass, with the evidence in the pull request
- [x] #2 cargo xtask check is green
- [x] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [x] #4 Public items documented; the theory chapter updated if a formula changed
- [x] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [x] #6 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
- [x] #7 Student-facing errors are dialogs with cause and fix; UI strings are in the string table
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-23 · Opus 5.5 (orchestrator) · From FS-101 (#16): escape control characters in error text printed to the terminal (a project's field values and names come from the file).

2026-12-23 · Opus 5.5 (orchestrator) · From FS-102 (#18, merged as ad9c8d4; ADR-0010 accepted): process::exit or panic = "abort" loses up to 4 queued records: call finish(), or drop the writer, before exiting.

2026-12-25 · Opus 5.5 (orchestrator) · From FS-111 (#36, merged as 8505258; ADR-0011 accepted): (1) the CLI renders the entries of its own string-table section with Entry::render and Entry::render_fix and shows them with their id; Diagnostic's constructors stay inside formsim-api (ADR-0011, 'The clients' own messages'); the CLI's own tests record the IDs it uses and check that every entry of its section is used. (2) Run in two phases: Project::prepare_run makes the run folder, the CLI installs its log subscriber writing log.txt into it, then PreparedRun::run; the project's warnings come first in Run::diagnostics. (3) Log tests need a test binary of their own: while one tracing subscriber exists, tracing decides a call site's interest by the first thread that reaches it, so a parallel test without a subscriber hides the lines (formsim-api's tests/log.rs). (4) The progress callback must be Send; a panic in it goes on out of run, and the results file reads as a run that did not finish.

2026-12-25 · Opus 5.5 (orchestrator) · Scaffold in #38 (task/FS-108-scaffold): formsim-cli's modules args, output and run with todo!() bodies, the CLI section of the string table (17 entries), clap and tracing-subscriber, and 39 tests, 35 of them ignored. A reference implementation, never committed, passes all 39; 62 of 63 mutations fail a test, and the survivor (a project warning shown twice) needs a project warning, which v0's validate never gives. Round 1 of its review started. At Ready the description gets: the merged scaffold as the interface; stdout names the run folder of every run that started, also one that fails; exit status 2 also when log.txt cannot be created; shared files: the scaffold added clap, tracing-subscriber and the dev-dependency toml, so the implementer adds only a CHANGELOG line.

2026-12-25 · Opus 5.5 (orchestrator) · Scaffold merged as 50acf0f (#38), approved in round 2. Round 1 asked for tests of the folder line before the run, of the summary's figures against the facade's own run, and of create_log; all added, with 6 more tests (45, 41 ignored). The reference passes all 45; 77 of 80 mutations fail a test, and the 3 survivors are in the description's pitfalls and on FS-275. Follow-ups: FS-278 (Ctrl-C), FS-279 (the largest balance error in log.txt; contract), FS-280 (a failed write of the run folder's path; for the owner), and a test on FS-275.

2026-12-25 · Opus 5.5 (orchestrator) · Claimed. Branch: task/FS-108-cli-run. Agent: implementer-c.

2026-12-25 · Haiku 5.5 (implementer-c) · `formsim run` in `formsim-cli`: `args.rs` (clap builder grammar and parse), `output.rs` (escaping, the number format, the diagnostic, progress and summary lines), `run.rs` (the run in the facade's two phases, `create_log`, `log_dispatch`), `main.rs` (`cli` and `main`), CHANGELOG line · all 45 `formsim-cli` tests pass, none ignored; `cargo xtask check` as in Checks · follow-up work, for the orchestrator to file: FS-278 (Ctrl-C cancels a run; `Cancelled` is handled in `run.rs` but never asked for), FS-279 (the largest balance error in `log.txt`; a contract change), FS-280 (a failed write of the run folder's path on stdout; for the owner), and a test on FS-275 (the scaffold's surviving mutation: a project warning shown twice, which needs a project warning that `validate` never gives in v0) · open questions: none for the implementer; the mutation that a `log.txt` which cannot be created gives status 1 instead of 2 is covered only by reading, because no test can make the run folder's log creation fail after the folder is made · `cargo test -p formsim-cli`; `cargo run -p formsim-cli -- run <project folder>`
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged as 398c12c (#40). formsim run validates, meshes and runs a project with progress, diagnostics with cause and fix, a log and exit statuses 0, 1 and 2; approved in review round 2. Follow-ups: FS-287, FS-288.
<!-- SECTION:FINAL_SUMMARY:END -->
