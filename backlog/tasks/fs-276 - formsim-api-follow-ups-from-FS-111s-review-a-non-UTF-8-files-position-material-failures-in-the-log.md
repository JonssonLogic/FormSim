---
id: FS-276
title: >-
  formsim-api follow-ups from FS-111's review: a non-UTF-8 file's position,
  material failures in the log
status: To Do
assignee: []
created_date: '2026-12-25T09:29:28Z'
labels:
  - tier-c
  - lane-api
milestone: m-2
dependencies:
  - FS-111
ordinal: 276000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Small follow-ups in formsim-api from FS-111's review (#36):

1. **A project file that is not UTF-8:** the diagnostic gives the line and column of the first bad byte (`Utf8Error::valid_up_to`), not only that the file is not UTF-8.
2. **Material failures in the log:** `MaterialError::NotFinite` and `NotConverged` keep their state and strain increment "for a bug report", but neither the diagnostic nor the log shows them. Log the lower crate's error at debug level when the facade maps it.
3. **English values from elsewhere** (for when translations come; no change now unless cheap): the JSON parser's message, the STL parser's message, formsim-results' reasons, `CoreError`'s message and the operating system's error texts reach the diagnostics in English (ADR-0011, "The string table").

**Requirements:** R-UX-01, R-UX-04.

**Owned paths:** `crates/formsim-api/src/` (the mapping of these errors) and its tests; new string-table entries if needed (a compatible change).

**Contracts:** none, if only entries are added (ADR-0011).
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
