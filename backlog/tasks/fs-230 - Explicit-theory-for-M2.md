---
id: FS-230
title: Explicit theory for M2
status: To Do
assignee: []
created_date: '2026-12-13T18:08:53Z'
updated_date: '2026-12-13T18:10:02Z'
labels:
  - tier-a
  - lane-explicit
milestone: m-2
dependencies:
  - FS-004
ordinal: 230000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The M2 sections of `docs/theory/explicit.md`, written before FS-224 and FS-231 start: contact with the current thickness, offsets, damping and Coulomb friction, the sliding energy, and contact against Nagata tools with candidate lists (ADR-0008; explicit.md's "Added in M2" list); tool kinematics with several punches in sequence or overlapping, and force-controlled blankholders; targeted mass scaling with SPEC.md's mass-scaling target and the added-mass report; symmetry planes; full energy accounting; and the adaptivity driver (with FS-240's mesh sections). The reference values come from a script that computes each in two ways. It is written in a Preparation session and reviewed through a pull request.

**Requirements:** R-PROC-01 to R-PROC-04, R-EXP-01, R-RES-05 to R-RES-07 (the theory behind them).

**Owned paths:** `docs/theory/explicit.md` (new sections); `tools/refcalc/fs_230_explicit_m2.py` (new); `docs/research/papers-needed.md`.

**Contracts:** none.

**Theory:** ADR-0007, ADR-0008; SPEC.md's Defaults (friction, damping, mass-scaling target); Belytschko et al. (2014).

**Interface:** none (a chapter and a script).

**Pitfalls:** the mass-scaling rule of SPEC.md acts on Δte before the time-step factor; the chapter keeps that order.

**Out of scope:** springback (M3).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 explicit.md has M2 sections on contact with thickness, offsets, damping and friction, the sliding energy, tool kinematics with sequences and force control, mass scaling, symmetry, energy accounting and the adaptivity driver, each citing the original literature
- [ ] #2 The reference values come from tools/refcalc/fs_230_explicit_m2.py, which computes each in two ways, including the added-mass example of SPEC.md and an analytical friction case
- [ ] #3 FS-224 and FS-231 to FS-235 link sections that exist
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->
