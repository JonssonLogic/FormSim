---
id: FS-260
title: 'Theory follow-ups from FS-101: the defaults in SPEC.md, and the ramp at tr = 0'
status: Done
assignee:
  - '@implementer-c'
created_date: '2026-12-23T06:57:17Z'
updated_date: '2026-12-24T22:12:27Z'
labels:
  - tier-c
  - lane-explicit
milestone: m-1
dependencies:
  - FS-101
ordinal: 260000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from the review of FS-101 (#16), now that ADR-0009 is accepted and SPEC.md holds the defaults. Documentation only; FS-106 implements the tr = 0 case (see its note). There is no scaffold: the changes are given below.

**Requirements:** none.

**Owned paths:** `docs/theory/explicit.md` and `docs/theory/shell.md`.

**Contracts:** none.

**Theory:** these two chapters, with SPEC.md's "Defaults" and ADR-0009.

**The changes:**

1. explicit.md, "The stroke with smooth ramps", the bullet on speeds: replace "their defaults go into SPEC.md with the project schema (FS-101)" with a pointer to SPEC.md's Defaults and the values: V = 2000 mm/s and tr = 1 ms.
2. shell.md, "Coefficients": replace "their defaults go into SPEC.md with the project schema (FS-101)" with a pointer to SPEC.md's Defaults and the value: 0.05 for each of rm, rb and rw. Add the range 0 < r ≤ 0.1, which ADR-0009 allows.
3. explicit.md, after "The pieces join exactly …", add the case tr = 0. ADR-0009 allows it: a ramp time of 0 means no ramp. The ramp formulas are 0/0 there. Their limit is:
   - s(t) = V t for 0 ≤ t ≤ T = S/V, and s(t) = S for t ≥ T;
   - the velocity jumps to V at t = 0 and to 0 at T.

   Say that this case is evaluated with its own formula, not with the ramp formulas and a small tr.

**Pitfalls:** take the values from SPEC.md and ADR-0009, not from this description, and check that they agree.

**Out of scope:** any other change to the chapters; the code (FS-106).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 explicit.md's stroke section points at SPEC.md's Defaults with V = 2000 mm/s and tr = 1 ms, and no longer says that the defaults go into SPEC.md
- [x] #2 shell.md's hourglass coefficients point at SPEC.md's Defaults with 0.05 for rm, rb and rw, within 0 < r ≤ 0.1 (ADR-0009), and no longer say that the defaults go into SPEC.md
- [x] #3 explicit.md states the case tr = 0: s(t) = V t for 0 ≤ t ≤ T = S/V, then S, with the velocity jumping to V at t = 0 and to 0 at T, evaluated with its own formula
- [x] #4 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance tests pass, with the evidence in the pull request
- [x] #2 cargo xtask check is green
- [x] #3 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-23 · Opus 5.5 (orchestrator) · Detailed with the changes to make. Ready without a scaffold: documentation only.

2026-12-24 · Opus 5.5 (orchestrator) · Claimed. Branch: task/FS-260-theory-defaults. Agent: implementer-c.

2026-12-24 · Haiku 5.5 · Changed the stroke section of docs/theory/explicit.md (defaults V = 2000 mm/s, tr = 1 ms, pointer to SPEC.md#defaults; new paragraph for tr = 0 with its own formula) and the hourglass coefficients in docs/theory/shell.md (0.05 each, range 0 < r ≤ 0.1, pointer to SPEC.md#defaults); no code changed · all four criteria met; `cargo xtask check -q` passes · follow-up: FS-106 implements the tr = 0 case (the task's note on FS-106); no new task suggested · none · `cargo xtask check -q`; `cargo xtask deny-scan --file target/FS-260-pr-body.md`
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged as d08a148 (#28). explicit.md and shell.md point at SPEC.md's Defaults, and explicit.md states the case tr = 0.
<!-- SECTION:FINAL_SUMMARY:END -->
