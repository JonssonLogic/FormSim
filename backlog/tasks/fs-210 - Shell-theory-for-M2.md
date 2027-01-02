---
id: FS-210
title: Shell theory for M2
status: In Progress
assignee: []
created_date: '2026-12-13T18:08:37Z'
updated_date: '2027-01-02T12:44:26Z'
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
- [x] #1 shell.md has M2 sections on the BWC correction, the Belytschko–Leviathan stabilization, the 2×2 mode with assumed transverse shear, the Lobatto option, the C0 triangle, and mass and time step for every element type, each citing the original literature
- [x] #2 The reference values come from tools/refcalc/fs_210_shell_m2.py, which computes each in two ways, including the MacNeal–Harder patch values and the twisted-beam and element time-step values that FS-211 to FS-213 cite
- [x] #3 The section on Belytschko and Leviathan states that their §6.3.4 remark concerns their own stabilization and supports M1's elastic moduli only indirectly (FS-006, note 8)
- [x] #4 FS-211 to FS-213 link sections that exist
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2027-01-02 · Opus 5.5 (orchestrator) · The chapter merged as 24d04cf (#48) after two review rounds; round 2 approved head 3538d6d. Open points 1 to 9 were decided by the owner on 2026-12-27; 10 (tolerances and procedures of the patch tests and the twisted beam) and 11 (the triangle's validity rule) wait for the owner, and the chapter is written with the recommended options. Still to do in this task: criterion 4 (FS-211 to FS-213 link the anchors #m2-the-two-quadrilateral-modes, #the-c0-triangle, #mass-and-time-step-of-every-element-type, #tests-of-the-m2-elements and #m2-reference-values), and a small pull request after the owner's answers on 10 and 11 that also takes round 2's two Should fix points: (1) say why only the thin beam needs small drilling springs (the springs are scaled to the largest rotational diagonal, which transverse shear dominates: it falls about 139 times for quadrilaterals and 121 for triangles from t = 0.32 to 0.0032, against 10^6 for bending), and (2) open point 6: 'the open sources searched give no published form of its shear', without mentioning the reviewer. Follow-ups elsewhere: FS-296 (the M1 script's close()); the contract tasks of open point 7; FS-212's twisted beam with springs of 1e-14 or t = 0.32 only; a comparison of the drill treatment and the triangle's shear with BL94b, Belytschko, Stolarski and Carpenter (1984) and Kennedy, Belytschko and Lin (1986) once the owner fetches them (papers-needed.md). The sign of Ehg that FS-290's note asked for is in the Hourglass control section.

2027-01-02 · Opus 5.5 (orchestrator) · Criterion 4 met: FS-211 (now the fast mode), FS-297 (the accurate mode with Gauss–Lobatto points, split from FS-211), FS-212 and FS-213 link the chapter's sections; their 27 anchors were checked against the headings. Still to do before Done: the small follow-up pull request after the owner's answers on open points 10 and 11, with round 2's Should fix 1 and 2, and one more precision found while detailing FS-213: the saddle value 1.907328 in "The rule against the eigenvalues" holds at t/a = 0.001 in the fast mode (the script's section 8 gives 1.907341 at t/a = 0.1, and 1.907344 and 1.907357 in the accurate mode), so the sentence should name t/a and the mode.
<!-- SECTION:NOTES:END -->
