---
id: FS-200
title: Material theory for M2
status: To Do
assignee: []
created_date: '2026-12-13T18:08:22Z'
updated_date: '2026-12-13T18:09:41Z'
labels:
  - tier-a
  - lane-material
milestone: m-2
dependencies:
  - FS-004
ordinal: 200000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The M2 sections of `docs/theory/material.md`, written before FS-201 starts: the yield-function interface (σ̄, its gradient and second derivative); Hill's 1948 criterion in plane stress, from r-values and from yield stresses; Barlat and Lian's (1989) Yld89 with p calibrated by bisection; the general plane-stress return mapping (closest point, CPPM) with a line search, its consistent tangent and substepping (Simo and Hughes 1998); the hardening laws Swift, Voce, Hockett–Sherby and Swift–Voce, and the rule for strains beyond a table, which replaces M1's linear continuation (default: the Swift fit through the curve's end points; linear continuation as an option; `docs/research/02-materials-and-fld.md`); the material axes, projected onto the blank at the start and then rotated with the in-plane polar rotation (ADR-0005); and the material-point driver that computes r-values. The chapter's reference values come from a script that computes each in two ways. It is written in a Preparation session and reviewed through a pull request, like FS-004.

**Requirements:** R-MAT-01 to R-MAT-05 (the theory behind them).

**Owned paths:** `docs/theory/material.md` (new sections, and the hardening section's extrapolation rule); `tools/refcalc/fs_200_material_m2.py` (new); `docs/research/papers-needed.md` (rows for papers that cannot be accessed).

**Contracts:** none.

**Theory:** the literature above; `docs/research/02-materials-and-fld.md`; ADR-0005 (the material frame).

**Interface:** none (a chapter and a script).

**Pitfalls:**
- Shear: the criteria are written with tensor σ12, their gradients conjugate to engineering shear strain rates; state which, in every formula.
- The planning's reference values were rounded to five or six digits: the script recomputes them to at least ten.

**Out of scope:** Yld2000-2d and kinematic hardening (phase 2); forming limit curves (FS-405's chapter).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 material.md has M2 sections on the yield-function interface, Hill48, Yld89, the CPPM with line search, consistent tangent and substepping, the hardening laws with the extrapolation rule, the material axes and the material-point driver, each citing the original literature
- [ ] #2 The chapter's reference values come from tools/refcalc/fs_200_material_m2.py, which computes each in two ways, and cover at least the values in the criteria of FS-201 to FS-205 (Hill48 and Yld89 for BH250 with r-values 1.12, 0.88 and 1.34; one CPPM step; the Swift fit through the BH250 curve), agreeing with them within their printed digits or explaining the difference
- [ ] #3 FS-201 to FS-207 link sections that exist, and their criteria cite the chapter's values
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->
