---
id: FS-211
title: >-
  Accurate shell with assumed transverse shear, and the fast mode with BWC and
  physical stabilization
status: To Do
assignee: []
created_date: '2026-12-13T18:08:39Z'
updated_date: '2026-12-23T07:11:54Z'
labels:
  - tier-a
  - lane-element
  - numerics
milestone: m-2
dependencies:
  - FS-105
  - FS-203
  - FS-210
ordinal: 211000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ADR-0006's two element modes in `formsim-element`: the accurate mode with 2×2 in-plane integration and assumed transverse shear strains, NIP points through the thickness and the thickness update; and the fast mode upgraded from M1 with the BWC warping correction and Belytschko and Leviathan's physical stabilization, which replaces M1's hourglass control. On ARCHITECTURE.md's critical path (FS-106 → FS-211 → FS-224), a priority for picking work, not a chain of dependencies. It is larger than one task: the lane's Preparation session splits it (for example the fast-mode upgrades and the accurate mode) when it details it.

**Requirements:** R-MAT-01, R-QA-01 (the patch tests; the obstacle course follows in FS-303).

**Owned paths:** `crates/formsim-element/` (detailed before Ready).

**Contracts:** none.

**Theory:** `docs/theory/shell.md`, the M2 sections that FS-210 writes.

**Interface:** detailed before Ready.

**Pitfalls:**
- The physical stabilization uses the moduli that FS-210's section states; M1 used the elastic E and G (ADR-0006).
- The rigid-motion and hourglass-equilibrium tests of FS-105 must still pass for the fast mode.
- M1's tests pin M1's hourglass control: FS-105's criteria #1 (CM, CB and CW), #3, #5 and #11. Keep the BLT hourglass control as an explicit option, so that those tests pass unchanged against it, and give the new default its own tests; a test that cannot keep its behaviour retires only with an ADR that names it.

**Out of scope:** the C0 triangle (FS-212); mass and time step for every element type (FS-213); the tangent (FS-301).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 MacNeal and Harder's membrane and bending patch tests pass for both modes: σx = σy = 1333.33 and τ = 400; mx = my = 1.1111e-7 with surface stresses ±0.667 and ±0.200 (MacNeal and Harder 1985), within FS-210's tolerance
- [ ] #2 The accurate mode's stiffness has exactly the zero-energy modes that FS-210's section names (the six rigid-body modes, with the drilling treatment it states)
- [ ] #3 The fast mode with the BWC correction passes the twisted-beam test within FS-210's tolerance, and its physical stabilization keeps the rigid-motion tests of FS-105
- [ ] #4 cargo xtask check passes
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
2026-12-23 · Opus 5.5 (orchestrator) · From FS-102 (#18, merged as ad9c8d4; ADR-0010 accepted): the MESH record stores neither the integration rule nor the ζk. The Lobatto option needs them as an appended array (compatible, but a contract change: label contract).
<!-- SECTION:NOTES:END -->
