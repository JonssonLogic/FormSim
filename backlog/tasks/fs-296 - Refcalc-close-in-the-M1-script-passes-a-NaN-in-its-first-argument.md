---
id: FS-296
title: 'Refcalc: close() in the M1 script passes a NaN in its first argument'
status: To Do
assignee: []
created_date: '2027-01-02T12:21:55Z'
labels:
  - tier-c
  - lane-validation
milestone: m-2
dependencies: []
ordinal: 296000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from the review of FS-210 (#48, round 1), found by its author in round 2.

`close(what, a, b)` in `tools/refcalc/fs_004_theory_m1.py` passes when `a` is NaN: `max(abs(a), abs(b), floor)` keeps a NaN that comes first, `scale > 0` is then false, and the deviation becomes 0. A NaN in `b` fails, as it should. #48's script fixed the same gap in its own `close()` and `close_all()`: a NaN in either position, a NaN entry, or lists of unequal lengths record a failure.

The work: the same fix in the M1 script's `close()` (and in any helper there that compares lists), then a run of the script, which must still print that every check agrees; if a reference value of M1 turns out to be NaN, the verifier recomputes it and the orchestrator is told before anything else changes.

Owned paths, criteria and tests come with the detailing.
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
