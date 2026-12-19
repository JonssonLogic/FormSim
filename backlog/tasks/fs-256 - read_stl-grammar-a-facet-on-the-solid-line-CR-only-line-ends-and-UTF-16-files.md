---
id: FS-256
title: >-
  read_stl grammar: a facet on the solid line, CR-only line ends and UTF-16
  files
status: To Do
assignee: []
created_date: '2026-12-19T21:18:15Z'
labels:
  - tier-b
  - lane-geometry
milestone: m-2
dependencies:
  - FS-107
ordinal: 256000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from the review of FS-107 (#14, round 1), filed by the owner's decision of 2026-12-19. read_stl's ASCII grammar (the scaffold's documented grammar, geometry.md#stl-import) handles three inputs badly:

- A facet written on the same line as `solid` or `endsolid` is skipped with the name, without an error: `solid a facet normal ...` on one line, followed by one facet on its own line, gives triangles_read = 1 for 2 facets.
- A file with CR-only line ends, or with everything on one line, fails with "found the end of the file".
- An ASCII file saved as UTF-16 gets the hint meant for binary files.

A stricter grammar or better messages both change the documented grammar, so the owner chooses between them when this task is detailed. Owned paths, criteria and tests come with the detailing.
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
