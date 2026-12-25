---
id: FS-111
title: 'formsim-api facade v0: open and validate projects, mesh, run, open results'
status: Done
assignee:
  - '@implementer-a'
created_date: '2026-12-13T18:08:17Z'
updated_date: '2026-12-25T09:29:57Z'
labels:
  - tier-a
  - lane-api
  - contract
milestone: m-1
dependencies:
  - FS-101
  - FS-102
  - FS-103
  - FS-106
  - FS-107
  - FS-263
ordinal: 111000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The first version of `formsim-api`, the engine facade that the command line, the app and later the Python package call, and nothing else (R-API-01, ADR-0002): open a project folder and validate it, with diagnostics that give a message ID, the cause and the fix; mesh the blank with its quality report and time-step estimate; run the forming operation in its own thread pool with progress and cancel, writing `runs/<timestamp>/forming.fsres`; and open results with the derived thinning. It holds the string table, the one place for every user-facing string (R-UX-04). Its public API is a contract: the implementer designs it, writes ADR-0011 with "Needs owner: yes", and the merge waits for the owner's approval. The dependencies go beyond the plan's FS-101 and FS-102, because meshing and running need FS-103, FS-106 and FS-107.

**Requirements:** R-API-01 (everything through the facade), R-UX-01 (every refusal gives the cause and the fix), R-UX-04 (every UI string in one table), R-GEO-03 (the STL unit comes from the project), R-EXP-02 (the run is bit-identical for any thread count).

**Owned paths:** `crates/formsim-api/` (all of it; FS-108 and FS-113 later own the CLI and app sections of the string table, which this task creates empty); `docs/decisions/0011-formsim-api-v0.md`. Shared files (implementer.md's hard rules): ADR-0011's row in `docs/decisions/README.md`; one CHANGELOG line; the Cargo.toml lines and Cargo.lock for rayon and tracing (ADR-0003).

**Contracts:** the public API of `formsim-api`, version 0, new, recorded in ADR-0011 (Needs owner: yes). The pull request carries the `contract` label. It reads `formsim-project.json` v0 (ADR-0009) and writes the results container v0 (ADR-0010) without changing them.

**Theory:** ARCHITECTURE.md: "Public APIs" (the sketch this task makes real), "Data flow" (the project folder), "Threads and determinism" (the run's own pool), "Error handling" (diagnostics; solver failures keep the states written); ADR-0002; SPEC.md's Defaults.

**Interface:** the implementer designs it, within ARCHITECTURE.md's sketch:

```rust
// Illustration; ADR-0011 fixes the real API.
let project = Project::open(path)?;          // formsim-project.json (FS-101), STL files (FS-107)
let report = project.validate();             // diagnostics: message ID, cause, fix, location
let preview = project.mesh()?;               // mesh (FS-103), quality report, Δt estimate, counts
let run = project.run(&options, |progress| Control::Continue)?;  // FS-106 into FS-102's writer
let results = Results::open(run.forming_results())?;             // memory-mapped (FS-102)
```

- **Diagnostics:** each has a message ID from the string table, the English cause and fix, and where it applies (a project field's JSON path, a file, a node or element, a step). FS-101's problem kinds, FS-107's import errors (GeomError), FS-103's mesh errors (MeshError, such as TooManyNodes for a tiny h that FS-101 accepts), FS-102's results errors (ResultsError) and FS-106's run failures all map to one; nothing reaches a user without a message ID.
- **The string table:** one table of every user-facing string of FormSim, each with its ID, in sections, one file each: the API section (this task's diagnostics and messages), the CLI section (FS-108) and the app section (FS-113); this task creates the CLI and app sections empty. ADR-0011 states that adding entries is a compatible change, while changing or removing an entry is a contract change, so FS-108 and FS-113 add theirs without the `contract` label. A translation can later replace the table (R-UX-04).
- **Files:** `Project::open` reads the STL files the project names, relative to the project folder, with their stated units, and reports a missing or unreadable file as a diagnostic.
- **Mesh preview:** the element and node counts, FS-103's quality report, and the time-step estimate: the project's time-step factor times the smallest Δte of FS-105's `time_steps` at the initial geometry.
- **Run:** creates `runs/<timestamp>/` next to the project file (never reusing an existing folder), maps the project to FS-106's setup with the clamp of the boundary nodes, runs in a rayon pool of `options.threads` threads (never the global pool), and writes `forming.fsres`. FS-106's loop borrows the writer; the facade finishes it whatever the outcome, so that the states written before a cancel or a failure stay readable. The caller can install a log subscriber for the run folder before the run starts (the CLI writes `log.txt`).
- **Results:** `Results::open` and the derived variables that need only the results (FS-102), re-exported, plus nodal thinning in % for the viewer.

**Pitfalls:**
- The facade owns no numerics: it maps and orchestrates. A formula here is a sign that something belongs in a lower crate.
- The run's thread pool is built per run with `ThreadPoolBuilder` and `install`; configuring the global pool breaks tests that run in parallel in one process.
- Timestamps in folder names only, never inside the results (FS-102: the same run gives the same bytes).
- Every public item is part of the contract: keep the surface small, and keep internal types (solver setups, writers) out of it.
- No string literal that a user can see outside the string table; a test enumerates the API section and checks that every ID in it is used in formsim-api and every diagnostic has one. FS-108 and FS-113 check their own sections.

**Out of scope:** running in a child process and the run manager (FS-505); project schema v1 and migrations (FS-501); springback (M3); the Python package (FS-410); derived variables that need other crates, such as forming limit zones (FS-405).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Project::open and validate() on FS-111's own fixture project (a project file and its STL files, which the tests write into a temporary folder) give no diagnostics; a missing STL file and an STL file that does not parse give one diagnostic each; projects holding as many FS-101 problems as can coexist (one value per field), together covering every FS-101 rule, give one diagnostic per problem, each with a message ID, a cause and a fix, in document order
- [x] #2 Every diagnostic that FS-101's problem kinds, FS-107's import errors, FS-103's MeshError, FS-102's ResultsError and FS-106's run failures can produce has a message ID in the API section of the string table, and every ID in that section is used; a test enumerates both
- [x] #3 mesh() on the fixture project gives the element and node counts, the quality report and the time-step estimate (the project's time-step factor times the smallest Δte) that FS-103's and FS-105's functions give when called directly, exactly
- [x] #4 run() on a small project runs to the end and writes runs/<timestamp>/forming.fsres, which Results::open reads with every state; runs in pools of 1 and 4 threads give byte-identical files
- [x] #5 Returning Cancel from the progress callback ends the run after the current step; the results written so far open with Results::open
- [x] #6 A solver failure (an inverted element in a test project) comes back as a diagnostic naming the element and the step, and the results written before it stay readable
- [x] #7 Two runs of the same project in the same second get two different run folders; no run overwrites another
- [x] #8 ADR-0011 (Needs owner: yes) records the API and the options weighed; every public item has a doc comment
- [x] #9 cargo xtask check passes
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
From FS-107's scaffold (#12): GeomError names edges and vertices by VertexId, numbered after welding, and a user cannot find such numbers in the CAD model. The diagnostics should give positions in mm. That needs either positions in GeomError (a change to FS-107's interface) or a second weld that maps the IDs back to positions. FS-111's design decides, and the owner approves it with the contract.

2026-12-23 · Opus 5.5 (orchestrator) · From FS-101 (#16, merged as bc4b0ed; ADR-0009 accepted): (1) validate before saving: to_json writes a non-finite number as null, which reading rejects. (2) Map formsim-model's LengthUnit to formsim-geom's. (3) A test that every valid project builds its hardening table. (4) A warning when the density looks like kg/m³ (ρ > 1e-6 t/mm³) needs a warning channel in the diagnostics. (5) Decide whether an absolute STL path or one with a backslash is an error. (6) Show the end of the last motion as the rule, with the time it gives now. (7) Map ProblemKind, ReadError, Expected and Choice to message IDs; none is #[non_exhaustive], so a new variant stops the match from compiling.

2026-12-23 · Opus 5.5 (orchestrator) · From FS-102 (#18, merged as ad9c8d4; ADR-0010 accepted): (1) Map every ResultsError variant to a message ID: Write and Map carry an optional path, Sync a path (the file was written to its END record but may not have reached the disk). (2) The content errors of Results::open(path) (NotFormSim, Incomplete, UnsupportedVersion, WrongContent) name no file: add the path to the message. (3) Call finish() at the end of a run; a dropped writer leaves a file that reads as Cut. (4) ResultsError and FileEnd are #[non_exhaustive], as CoreError, GeomError and MaterialError are, while formsim-model's ProblemKind, ReadError, Expected and Choice are not (ADR-0009). Decide the four error enums together before mapping them, for example with a code() per crate whose match is exhaustive; a public-API question for the owner.

2026-12-23 · Opus 5.5 (orchestrator) · From FS-105 (#20, merged as 6b70d15; reference values #19, 2b68d15): validate the density, t0 and Δt that reach the element (formsim-model's validate already checks ρ > 0 and t0 > 0), and report an element whose Δte at x0 is not finite and positive.

2026-12-23 · Opus 5.5 (orchestrator) · Owner decision: the error enums of the workspace's crates are not #[non_exhaustive]. FS-263 removes the attribute from CoreError, ElementError, GeomError, MaterialError and ResultsError; MeshError (FS-103), ContactError (FS-112) and RenderError (FS-109) are written without it. Map every variant with an exhaustive match and no wildcard arm, so that a new variant stops formsim-api from compiling until it has a message ID. New dependency: FS-263.

2026-12-24 · Opus 5.5 (orchestrator) · From FS-263 (#27, merged as be7aca5) and its review: the error enums of the internal crates are no longer #[non_exhaustive] (ARCHITECTURE.md, Error handling). Map each of them with a match that has no wildcard arm, including the CoreError, ElementError, MaterialError and ContactError that FS-106's run failures carry, so that criterion 2's test covers them too; enable clippy's wildcard_enum_match_arm and match_wildcard_for_single_variants in formsim-api to enforce it. ADR-0011 should also say whether formsim-api's own error types follow the rule, and how the facade matches formsim-results' FileEnd, which keeps #[non_exhaustive] and so needs a wildcard arm.

2026-12-25 · Opus 5.5 (orchestrator) · From FS-106 (#34, merged as cfb6baa; reference values #33, b02c417; ADR-0012): map a project to FormingSetup (mesh, t0, density, material, shell parameters, Clamps with Fixed::Translations or Fixed::All, Tools with name, TriMesh and Motion, end time, time-step factor, output times; initial_velocities None, which the project file does not expose) and call run(setup, &mut writer, progress), which borrows the writer: finish it whatever the outcome. Motion::prescribed normalises the axis; the setup rejects an axis that is not of unit length. Outcome::Completed does not certify the result: a diverging run can pass its end time (FS-271). On a failed run the beyond-table warning reaches only the log, not the error: decide whether the diagnostic carries it. The solver does not check the elements' orientation (FS-272); running FS-103's quality report before a run is the other way. Every ExplicitError, SetupError and the CoreError, ElementError, MaterialError and ContactError they carry need message IDs (criterion 2).

2026-12-25 · Opus 5.5 (orchestrator) · Claimed. Branch: task/FS-111-api-facade. Agent: implementer-a.

2026-12-25 · Opus 5.5 · formsim-api v0: `Project` (open, validate, end_time, mesh, prepare_run, run), `PreparedRun`, `Run`, `Results` with `note()` and `nodal_thinning_percent`, `Diagnostic`, `Severity` and `Location`, the string table (`strings::api` with 172 entries; `cli` and `app` empty), the mapping of every lower-crate error in `map/`, and ADR-0011 · all tests pass; `cargo xtask check` green; the merge waits for the owner's approval of ADR-0011 (contract), whose Decision ends with 7 points for the owner · follow-ups: (1) positions in mm in GeomError (FS-107's interface) in place of the welded vertex numbers, which a user cannot find in CAD; (2) formsim-explicit: carry the run's warnings in its error, so that a failed run's beyond-table warning reaches the run's diagnostics and not only the log; (3) formsim-explicit logs `Warning`'s English text itself (`tracing::warn!` in solver.rs), outside the string table, and the facade logs the warning's diagnostic again at the end of a completed run, so `log.txt` would have both: drop formsim-explicit's line together with (2); (4) one solver start per run: `prepare_run` checks the setup with `Solver::new`, and FS-106's `run` starts it again (the setup's checks, the masses, the tools' search structures and the first contact pass run twice); (5) the facade groups initial penetrations into "behind" (gap < −t0/2) and "near" as formsim-explicit's message does; a formsim-explicit function that gives the groups would keep that rule in one place; (6) FS-271: `Outcome::Completed` says it does not certify the result, and `Summary::largest_balance_error` is there for the CLI and the app to show; (7) FS-272: the facade refuses a mesh with invalid elements by FS-103's quality report before a run, so the solver's own orientation check is still open; (8) the test of the run's log has a test binary of its own (`tests/log.rs`): while only one log subscriber exists, tracing decides a log call's interest by the subscriber of the first thread that reaches it, so a parallel test without a subscriber hides the facade's lines; FS-108's log tests should do the same; (9) message IDs for the English values from elsewhere (serde_json's message, the STL parser's message, formsim-results' reasons, `CoreError`, the operating system's errors), when translations come; (10) the task was large, about 5 200 lines with tests (842 of them the samples of criterion 2, 578 the string table) · open questions: the 7 points at the end of ADR-0011's Decision · `cargo test -p formsim-api`; `cargo xtask check -q`

2026-12-25 · Opus 5.5 (orchestrator) · Owner decisions on ADR-0011's seven points (in the session; also a comment on #36): point 2, a density above 1e-6 t/mm³ is an error, not a warning; point 3, '..' in an STL path is refused, like absolute paths and backslashes; points 1, 4, 5, 6 and 7 accepted as written. The owner approved ADR-0011 with these answers: merge after an approving review, unless the review changes the API beyond them. Round 1 (head 47cf433): changes requested. Must fix: (1) the project's warnings never reach a run (prepare_run and run complete with empty diagnostics); (2) criterion 3's test cannot catch the largest Δte instead of the smallest, or the default factor instead of the project's (16 equal squares, factor 0.9); (3) criterion 4's test passes when a run ignores its own pool. Ten Should fix points. The implementer takes round 1's points and the owner's decisions in one fix round.

2026-12-25 · Opus 5.5 (orchestrator) · Round 2 (head 721b80e): approve, with three Should fix points in ADR-0011's text: the Approval section to record the owner's second answer, the sentence on a failed run's folder and file, and the STL path options to weigh the empty-path rule. Owner's second answer (in the session; also on #36): the round's API changes accepted (PreparedRun::warnings, the warnings first in Run::diagnostics, Entry #[non_exhaustive], an empty STL path an error, the string table's changes) and option 1 of the three new questions (clients' own messages, warnings in a run, a panic in the progress callback). The implementer fixes the three ADR points; a scoped round 3 checks them before the merge.

2026-12-25 · Opus 5.5 (orchestrator) · Round 3 (head 665faef, the ADR text only): approve. The owner's approval of ADR-0011 is in two answers (in the session, and as comments on #36): a density above 1e-6 t/mm³ and '..' in an STL path are errors, the other points as written; then round 1's API changes and option 1 of the three new questions. Merged as 8505258. Filed FS-274 (formsim-explicit: warnings in the error, one solver start, penetration groups), FS-275 (STL import diagnostics: positions in mm, the import report as warnings) and FS-276 (formsim-api: a non-UTF-8 file's position, material failures in the log); notes on FS-108, FS-113, FS-224 and FS-270. FS-108's and FS-113's scaffolds can now be written.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged as 8505258 (#36), with ADR-0011 accepted by the owner. formsim-api v0: projects, validation with message IDs, the mesh preview, runs in their own pool with progress and cancel, results with nodal thinning, and the string table.
<!-- SECTION:FINAL_SUMMARY:END -->
