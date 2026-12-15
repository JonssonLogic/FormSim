---
id: FS-210
title: Shell theory for M2
status: To Do
assignee: []
created_date: '2026-12-13T18:08:37Z'
updated_date: '2026-12-13T18:09:51Z'
labels:
  - tier-a
  - lane-element
milestone: m-2
dependencies:
  - FS-004
ordinal: 210000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The M2 sections of `docs/theory/shell.md`, written before FS-211 starts: the warping correction of Belytschko, Wong and Chiang (1992) and their improved transverse shear; the physical hourglass stabilization of Belytschko and Leviathan (1994), which replaces M1's hourglass control (ADR-0006; FS-006, notes 5 and 6); the accurate 2×2 mode with assumed transverse shear strains (Dvorkin and Bathe 1984); the Lobatto option through the thickness; the C0 triangle (Belytschko, Stolarski and Carpenter 1984); and the mass, rotary inertia and time step of every element type. Both 1992 and 1994 papers are in the private folder; papers that cannot be accessed go to `docs/research/papers-needed.md`. The reference values come from a script that computes each in two ways. It is written in a Preparation session and reviewed through a pull request.

**Requirements:** R-MAT-01 (the material in the corotational frame), R-QA-01 (the patch tests and the obstacle course).

**Owned paths:** `docs/theory/shell.md` (new sections); `tools/refcalc/fs_210_shell_m2.py` (new); `docs/research/papers-needed.md`.

**Contracts:** none.

**Theory:** the literature above; ADR-0006.

**Interface:** none (a chapter and a script).

**Pitfalls:**
- FS-006, note 8: the section on Belytschko and Leviathan states that their remark on the moduli (§6.3.4) concerns their own stabilization, so it supports M1's elastic moduli only indirectly.
- BLT print the sign of one warping term differently in their eqs. B.10 and B.11 (shell.md); check every printed equation against a derivation.

**Out of scope:** the element tangent (FS-301, M3); solid-shells (phase 2).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 shell.md has M2 sections on the BWC correction, the Belytschko–Leviathan stabilization, the 2×2 mode with assumed transverse shear, the Lobatto option, the C0 triangle, and mass and time step for every element type, each citing the original literature
- [ ] #2 The reference values come from tools/refcalc/fs_210_shell_m2.py, which computes each in two ways, including the MacNeal–Harder patch values and the twisted-beam and element time-step values that FS-211 to FS-213 cite
- [ ] #3 The section on Belytschko and Leviathan states that their §6.3.4 remark concerns their own stabilization and supports M1's elastic moduli only indirectly (FS-006, note 8)
- [ ] #4 FS-211 to FS-213 link sections that exist
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->
