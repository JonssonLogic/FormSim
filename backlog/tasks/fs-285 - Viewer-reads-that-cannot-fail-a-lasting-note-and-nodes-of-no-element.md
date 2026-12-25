---
id: FS-285
title: 'Viewer: reads that cannot fail, a lasting note, and nodes of no element'
status: To Do
assignee: []
created_date: '2026-12-25T19:53:41Z'
labels:
  - tier-b
  - lane-results
milestone: m-4
dependencies:
  - FS-113
ordinal: 285000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From FS-113's scaffold review (#39, round 1), for the viewer:

- **The memory map:** the UI thread reads the memory-mapped results file whenever the current state changes (`Viewer::scene`). If the file goes away under it (a network drive that drops, a USB stick pulled out), the read faults and the process ends with no dialog. The viewer could keep the scenes that `scene::summarise` builds on the loader's thread anyway, at the cost of memory, or read on a worker thread and turn a failed read into a dialog.
- **A lasting note:** the note of a cut or damaged file (`Results::note`) shows once as a dialog and is gone when it is closed. A line in the controls, or a mark beside the file's name, would keep it in view while the file is open.
- **A node of no element:** `nodal_thinning_percent` gives NaN at a node that no element names, so such a state is "not finite" and not drawn, with a dialog that blames the run. The solver never writes such a mesh today; it matters once elements can be removed (trimming). Then the drawability check should skip nodes of no element, or the facade should give them no value.

**Requirements:** R-RES-01, R-UX-01, R-EXP-03.

**Owned paths:** to be set when the task is detailed: `crates/formsim-app/src/` (viewer, scene, app).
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
