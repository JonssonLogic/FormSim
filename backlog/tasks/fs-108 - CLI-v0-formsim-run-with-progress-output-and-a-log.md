---
id: FS-108
title: 'CLI v0: formsim run, with progress output and a log'
status: To Do
assignee: []
created_date: '2026-12-13T18:08:11Z'
updated_date: '2026-12-25T12:04:13Z'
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
The headless runner `formsim` in `formsim-cli`, on top of `formsim-api` and nothing else (R-API-01): `formsim run <project file>` validates the project, meshes it, runs the forming operation with progress on stderr, and writes the results and the log into a new run folder next to the project file; it prints diagnostics with their cause and fix and exits with a status that scripts can test (R-API-02). FS-110 runs the M1 dome demo with it. The scaffold (`FS-108: Scaffold`) is written once FS-111's API is merged; until then this task stays To Do.

**Requirements:** R-API-01 (the command line calls only the facade), R-API-02 (it runs JSON project files), R-UX-01 (every refusal gives the cause and the fix).

**Owned paths:** `crates/formsim-cli/src/main.rs` and the modules the scaffold creates under `crates/formsim-cli/src/` (the function bodies); the CLI section of `formsim-api`'s string table, the file FS-111 creates for it (ADR-0011 makes adding entries a compatible change). `crates/formsim-cli/tests/` may gain tests, but the scaffold's tests are only un-ignored, never changed. In FS-009's `tests/version.rs`, `long_flag_prints_version` and `short_flag_prints_version` stay unchanged; the scaffold replaces its four placeholder tests, `no_arguments_is_not_implemented`, `other_argument_is_not_implemented`, `version_flag_with_extra_arguments_is_not_implemented` and `non_unicode_argument_is_not_implemented`, which pin FS-009's "not implemented yet", with tests of this task's behaviour for the same inputs (AC #6). Shared files (implementer.md's hard rules): one CHANGELOG line; the Cargo.toml lines and Cargo.lock for clap and tracing-subscriber.

**Contracts:** none of its own; it uses `formsim-api` v0 (FS-111, ADR-0011) as published.

**Theory:** ARCHITECTURE.md: "Data flow" (the project folder and `runs/<timestamp>/`), "Threads and determinism" (`--threads` sets the size of the run's pool), "Error handling" (diagnostics; a non-zero exit status; `log.txt` in the run folder).

**Interface:** the scaffold, written after FS-111 merges. Planned:
- `formsim run <project file> [--threads N] [--quiet]`, parsed with clap (ADR-0003). `--threads` must be at least 1; without it the run uses one thread per core.
- Exit status 0 on success, 1 when the run fails, 2 for an invalid project or a usage error.
- On success, stdout holds the run folder's path and nothing else, so that scripts can use it; progress and diagnostics go to stderr.
- `log.txt` in the run folder, written through `tracing-subscriber` (MIT; a new dependency of this crate, named here as ARCHITECTURE.md's external-dependency rule requires).
- `formsim --version` keeps working (FS-009).
- The strings: every message the CLI prints comes from the CLI section of the facade's string table (R-UX-04), and so do the command's and options' descriptions in the help. Clap's own texts (the usage line, the help headings and its parse errors) stay clap's in M1: an exemption from R-UX-04 for this task.

**Pitfalls:**
- Every message the user sees comes from the facade's string table, not from string literals in the CLI (R-UX-04), apart from clap's own texts.
- Never configure rayon's global pool for a run: the facade runs it in its own pool of the requested size.
- An interrupted run (the process killed) leaves its results readable up to the last record (R-EXP-03); the CLI does nothing special for that.

**Out of scope:** batches and benchmarks (later tasks), springback (M3), child-process runs from the app (FS-505), Ctrl-C handling.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 formsim run on the scaffold's small test project exits with status 0, creates runs/<timestamp>/forming.fsres and log.txt next to the project file, prints the run folder's path on stdout and nothing else there, and the results open with formsim-api's Results::open
- [ ] #2 An invalid project exits with status 2, prints each diagnostic with its cause and fix on stderr, and creates no run folder
- [ ] #3 A run that fails in the solver exits with status 1, prints the diagnostic on stderr and leaves the results file readable up to the failure
- [ ] #4 The option --threads 3 runs the forming in a pool of 3 threads; --threads 0 and --threads x are usage errors with status 2
- [ ] #5 Progress lines on stderr give the time and the percentage of the end time; --quiet prints only errors
- [ ] #6 formsim --version and -V print the version: FS-009's long_flag_prints_version and short_flag_prints_version pass unchanged. FS-009's four placeholder tests give way to the scaffold's tests of their inputs: --help prints the help on stdout with status 0; no arguments, run without a project file, -v, run -V and a non-Unicode argument are usage errors with status 2 and nothing on stdout; --version extra, -V --version and --version followed by a non-Unicode argument print the version with status 0, because clap stops at the version flag
- [ ] #7 formsim-cli depends on formsim-api and on no other formsim crate (a test reads its Cargo.toml); every message it prints, apart from clap's own texts, comes from the CLI section of the string table, and every ID in that section is used by formsim-cli (a test)
- [ ] #8 cargo xtask check passes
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
2026-12-23 · Opus 5.5 (orchestrator) · From FS-101 (#16): escape control characters in error text printed to the terminal (a project's field values and names come from the file).

2026-12-23 · Opus 5.5 (orchestrator) · From FS-102 (#18, merged as ad9c8d4; ADR-0010 accepted): process::exit or panic = "abort" loses up to 4 queued records: call finish(), or drop the writer, before exiting.

2026-12-25 · Opus 5.5 (orchestrator) · From FS-111 (#36, merged as 8505258; ADR-0011 accepted): (1) the CLI renders the entries of its own string-table section with Entry::render and Entry::render_fix and shows them with their id; Diagnostic's constructors stay inside formsim-api (ADR-0011, 'The clients' own messages'); the CLI's own tests record the IDs it uses and check that every entry of its section is used. (2) Run in two phases: Project::prepare_run makes the run folder, the CLI installs its log subscriber writing log.txt into it, then PreparedRun::run; the project's warnings come first in Run::diagnostics. (3) Log tests need a test binary of their own: while one tracing subscriber exists, tracing decides a call site's interest by the first thread that reaches it, so a parallel test without a subscriber hides the lines (formsim-api's tests/log.rs). (4) The progress callback must be Send; a panic in it goes on out of run, and the results file reads as a run that did not finish.

2026-12-25 · Opus 5.5 (orchestrator) · Scaffold in #38 (task/FS-108-scaffold): formsim-cli's modules args, output and run with todo!() bodies, the CLI section of the string table (17 entries), clap and tracing-subscriber, and 39 tests, 35 of them ignored. A reference implementation, never committed, passes all 39; 62 of 63 mutations fail a test, and the survivor (a project warning shown twice) needs a project warning, which v0's validate never gives. Round 1 of its review started. At Ready the description gets: the merged scaffold as the interface; stdout names the run folder of every run that started, also one that fails; exit status 2 also when log.txt cannot be created; shared files: the scaffold added clap, tracing-subscriber and the dev-dependency toml, so the implementer adds only a CHANGELOG line.
<!-- SECTION:NOTES:END -->
