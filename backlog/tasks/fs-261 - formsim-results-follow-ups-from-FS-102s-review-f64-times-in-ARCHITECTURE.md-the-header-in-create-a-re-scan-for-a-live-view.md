---
id: FS-261
title: >-
  formsim-results follow-ups from FS-102's review: f64 times in ARCHITECTURE.md,
  the header in create(), a re-scan for a live view
status: To Do
assignee: []
created_date: '2026-12-23T07:11:49Z'
updated_date: '2026-12-24T22:11:07Z'
labels:
  - tier-b
  - lane-results
milestone: m-2
dependencies:
  - FS-102
ordinal: 261000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from the review of FS-102 (#18, four rounds; ADR-0010 accepted):

- ARCHITECTURE.md, "Precision and units" (about line 224: "stored results are f32, except .fsstate"), must say that times in states and histories are f64, as ADR-0010's point 3 decided.
- create() returns before the writer's thread writes the header, so a reader that maps the file at that moment gets Incomplete. Writing the header in create() would also return header errors from create(). It changes the writer tests whose sinks block or fail at byte 0.
- Results::from_file re-checks every record from offset 24. A live view of a running simulation would want a re-scan from the last good offset.

Possibly later, in a new format version: compressed records (for example LZ4, a new dependency for the owner to approve). Owned paths, criteria and tests come with the detailing.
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
2026-12-24 · Opus 5.5 (orchestrator) · From FS-263's review (#27): the doc comment of ResultsError (crates/formsim-results/src/error.rs, about lines 12 to 14) cites ARCHITECTURE.md's Error handling for the shared I/O errors, which that section does not say. Fix the citation or add the point to ARCHITECTURE.md.
<!-- SECTION:NOTES:END -->
