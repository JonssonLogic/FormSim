---
id: FS-108
title: 'CLI v0: formsim run, with progress output and a log'
status: To Do
assignee: []
created_date: '2026-12-13T18:08:11Z'
updated_date: '2026-12-13T18:09:33Z'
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

**Owned paths:** `crates/formsim-cli/src/main.rs` and the modules the scaffold creates under `crates/formsim-cli/src/` (the function bodies); `crates/formsim-cli/tests/` may gain tests, but the scaffold's tests and FS-009's `tests/version.rs` are only un-ignored or kept, never changed; `CHANGELOG.md`, one line.

**Contracts:** none of its own; it uses `formsim-api` v0 (FS-111, ADR-0011) as published.

**Theory:** ARCHITECTURE.md: "Data flow" (the project folder and `runs/<timestamp>/`), "Threads and determinism" (`--threads` sets the size of the run's pool), "Error handling" (diagnostics; a non-zero exit status; `log.txt` in the run folder).

**Interface:** the scaffold, written after FS-111 merges. Planned:
- `formsim run <project file> [--threads N] [--quiet]`, parsed with clap (ADR-0003). `--threads` must be at least 1; without it the run uses one thread per core.
- Exit status 0 on success, 1 when the run fails, 2 for an invalid project or a usage error.
- On success, stdout holds the run folder's path and nothing else, so that scripts can use it; progress and diagnostics go to stderr.
- `log.txt` in the run folder, written through `tracing-subscriber` (MIT; a new dependency of this crate, named here as ARCHITECTURE.md's external-dependency rule requires).
- `formsim --version` keeps working (FS-009).

**Pitfalls:**
- Every message the user sees comes from the facade's string table, not from string literals in the CLI (R-UX-04).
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
- [ ] #6 formsim --version prints the version, and FS-009's tests/version.rs passes unchanged
- [ ] #7 formsim-cli depends on formsim-api and on no other formsim crate (a test reads its Cargo.toml), and every message it prints comes from the facade's string table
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
