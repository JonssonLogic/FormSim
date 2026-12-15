---
id: FS-232
title: Targeted mass scaling, added-mass report and kinetic-energy monitor
status: To Do
assignee: []
created_date: '2026-12-13T18:08:56Z'
updated_date: '2026-12-13T18:10:05Z'
labels:
  - tier-b
  - lane-explicit
  - numerics
milestone: m-2
dependencies:
  - FS-106
  - FS-230
ordinal: 232000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Mass scaling by SPEC.md's rule in `formsim-explicit` and `formsim-element`: an element whose Δte is below the target Δtms gets the mass that brings it up to Δtms, with the added mass reported in grams and as a percentage of the blank's mass, and the ratio of kinetic to internal energy monitored. An outline: the lane's Preparation session details it and writes the scaffold before Ready.

**Requirements:** R-EXP-01 (added mass monitored), R-RES-06 (added mass in grams and %).

**Owned paths:** `crates/formsim-explicit/` and `crates/formsim-element/` (detailed before Ready).

**Contracts:** none.

**Theory:** SPEC.md, "Defaults" (the mass-scaling target); `docs/theory/explicit.md`, the mass-scaling section that FS-230 writes.

**Interface:** detailed before Ready.

**Pitfalls:** the target applies to Δte before the time-step factor (SPEC.md); refined elements get far more mass than unrefined ones.

**Out of scope:** selective mass scaling (phase 2).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Added mass matches a hand calculation by SPEC.md's rule ("Defaults": the mass becomes (Δtms/Δte)² times its own): with BH250's E 207 000 MPa, ν 0.28 and ρ 7.85e-9 t/mm³, a square 4 mm element has Δte = a/c = 7.47792e-7 s, so at the Lecture level (Δtms = 1e-6 s) the unrefined 4 mm mesh gets 78.8291 % of the blank's mass, and refined elements get 6.15316 times their own mass at 2 mm and 27.6127 times at 1 mm (computed by the orchestrator; SPEC.md's rounder figures are for E 210 000 MPa and ν 0.3), within 1e-10 relative of the closed form, which the test computes from E, ν, ρ, a and Δtms (the values above are rounded to six digits; only rounding separates the solver from the closed form)
- [ ] #2 The added mass is reported in grams and in % of the blank's mass, and the kinetic-to-internal energy ratio is in the histories
- [ ] #3 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Public items documented; the theory chapter updated if a formula changed
- [ ] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->
