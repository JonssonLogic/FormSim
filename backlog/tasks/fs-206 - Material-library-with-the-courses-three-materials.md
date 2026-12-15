---
id: FS-206
title: Material library with the course's three materials
status: To Do
assignee: []
created_date: '2026-12-13T18:08:33Z'
updated_date: '2026-12-15T13:56:28Z'
labels:
  - tier-c
  - lane-material
milestone: m-2
dependencies:
  - FS-204
ordinal: 206000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A material library in `formsim-material`, stored as JSON (serde_json, which ADR-0003 allows for this crate), that starts with the course's three materials (BH250, a cold-rolled steel and an aircraft-grade aluminium) with their published values, and loads user materials. The values are published; the course's source files are not copied into the repository (the owner's decision). An outline: the lane's Preparation session details the format and writes the scaffold before Ready.

**Requirements:** R-MAT-05 (the library starts with the course's three materials).

**Owned paths:** `crates/formsim-material/` (a library module, its JSON data and tests; detailed before Ready).

**Contracts:** the library's file format is not in ARCHITECTURE.md's contract table; the Preparation session decides whether it needs an ADR.

**Theory:** `docs/theory/material.md` (the laws and criteria the entries use).

**Interface:** detailed before Ready.

**Pitfalls:**
- Values only: never copy the course's source files or their format into the repository.
- f64 values need serde_json's `float_roundtrip` (FS-101).

**Out of scope:** the editor (FS-502); fitting to test data (later).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The library loads the course's three materials with their published values (density, elastic constants, r-values, the hardening curve point by point), checked against the values the task lists
- [ ] #2 Writing and reading the library gives back every value bit for bit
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
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From FS-104's scaffold review (#11): Swift has no getters for K, ε0 and n. The library's JSON needs them, or serde on Swift; decide when FS-206 is detailed.
<!-- SECTION:NOTES:END -->
