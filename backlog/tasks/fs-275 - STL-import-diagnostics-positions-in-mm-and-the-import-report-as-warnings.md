---
id: FS-275
title: 'STL import diagnostics: positions in mm, and the import report as warnings'
status: To Do
assignee: []
created_date: '2026-12-25T09:29:26Z'
updated_date: '2026-12-25T13:50:56Z'
labels:
  - tier-b
  - lane-geometry
milestone: m-2
dependencies:
  - FS-111
ordinal: 275000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The STL import's diagnostics, from FS-107's note and FS-111's review (#36):

1. **Positions in mm in `GeomError`.** formsim-geom names edges and vertices by their numbers after welding, which a user cannot find in the CAD model; formsim-api shows them with the words "counted from 0 after welding" (ADR-0011, accepted by the owner until this task). `GeomError` gains the positions in mm (ADR-0011's option 1: a change to FS-107's internal interface, not a contract change), and the facade's texts give them.
2. **The import report as warnings.** `Project::open` drops FS-107's import report (`crates/formsim-api/src/project.rs`): sharp edges where contact can miss a node, boundary edges, flipped facet normals and removed degenerate triangles. `validate()` should report them as warnings at the tool's field, so that the user sees them before a run (they then also reach the run's diagnostics, ADR-0011).

**Requirements:** R-UX-01, R-GEO-03 (STL import), R-GEO-08 (flipped normals shown for a check).

**Owned paths:** to be set when the task is detailed: `crates/formsim-geom/src/` (the error's fields), `crates/formsim-api/src/` (the mapping, the warnings) and new entries in its string table (a compatible change, ADR-0011).

**Contracts:** adding entries to the string table is compatible; changing an entry's placeholders (the vertex texts) is a contract change of ADR-0011, so the task gets the `contract` label if it rewrites them rather than adding new ones.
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
2026-12-25 · Opus 5.5 (orchestrator) · From FS-108's scaffold (#38, merged as 50acf0f): once validate() gives warnings, add a test to crates/formsim-cli/tests/ that formsim run shows a project warning once without --quiet and not at all with it. run's steps 5 and 7 show the project's warnings first and the run's diagnostics after them in run.diagnostics(), whose first entries are those warnings again; no test can check that while no project warning exists (the scaffold's mutation survivor).
<!-- SECTION:NOTES:END -->
