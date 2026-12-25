---
id: FS-270
title: The solver refuses a run that does not fit in memory, instead of aborting
status: To Do
assignee: []
created_date: '2026-12-25T02:20:37Z'
updated_date: '2026-12-25T09:29:43Z'
labels:
  - tier-b
  - lane-explicit
milestone: m-2
dependencies:
  - FS-106
ordinal: 270000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
FS-106's solver allocates its per-node, per-element and per-point arrays infallibly: `Solver::new` builds about twenty node arrays (positions, velocities, accelerations, forces, the gathered element forces), FS-105's `ElementStates` holds every integration point, FS-112's `ContactForces` holds a force per node and tool, and every state handed to FS-102's writer is an owned copy. For a mesh beyond the machine's memory an allocation fails and Rust aborts the process with "memory allocation of N bytes failed": no cause, no fix (R-UX-01), and the app closes without a dialog. The owner decided on 2026-12-24 that such failures are reported with the cause and the fix, not prevented by a fixed limit or estimated in advance; FS-264 does it for the mesher, and this task does it for the solver's setup: the large arrays are reserved with `try_reserve_exact` before the first step, and `run` returns an error that names the arrays' size and says what to do (a coarser mesh, fewer integration points, or a machine with more memory).

**Requirements:** R-UX-01, R-EXP-03 (a failed run leaves a readable file: here nothing is written, since the failure comes before the MESH record).

**Owned paths:** to be set when the task is detailed: `crates/formsim-explicit/src/` (setup and solver), and fallible constructors in `formsim-element` (`ElementStates`) and `formsim-contact` (`ContactForces`) if their types allocate.

**Contracts:** none of the file formats; `ExplicitError` (or `SetupError`) gains a variant, which FS-111's exhaustive mapping and its string table then need (a compatible change of the string table, ADR-0011).

**Pitfalls:** the allocations inside the time loop (per-step scratch, the states' owned copies) must not be left infallible where they scale with the mesh; reserve once, before the first step, and reuse. A test cannot exhaust real memory: test the error path with a size whose byte count overflows or exceeds `isize::MAX`, as FS-264 does.

**Out of scope:** the mesher (FS-264); a memory estimate in the app before the run.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A setup whose node, element or integration-point arrays cannot be reserved makes run return an error before the first step and before anything is written, naming the bytes needed, with the cause and the fix
- [ ] #2 No allocation in the solver's setup or time loop that scales with the mesh is infallible: each is reserved once, before the first step
- [ ] #3 cargo xtask check passes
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
2026-12-25 · Opus 5.5 (orchestrator) · From FS-111's review (#36) and the owner's answer of 2026-12-25: the project schema has no upper bound on output_states, and a huge value runs out of memory in a run. No schema bound: under the owner's rule of 2026-12-24 this task's reservations cover the states and histories too (the writer's buffers and the output schedule), with the same error, cause and fix.

2026-12-25 · Opus 5.5 (orchestrator) · From FS-111 (#36, merged as 8505258; ADR-0011 accepted): the facade's prepare_run also collects the output times (34 GB for output_states = 4294967295, which formsim-model accepts), so this task's fallible reservations reach into crates/formsim-api/src/run.rs too, with a diagnostic from the string table.
<!-- SECTION:NOTES:END -->
