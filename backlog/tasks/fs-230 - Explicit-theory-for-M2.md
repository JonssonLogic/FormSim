---
id: FS-230
title: Explicit theory for M2
status: To Do
assignee: []
created_date: '2026-12-13T18:08:53Z'
updated_date: '2026-12-25T02:20:57Z'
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-24 · Opus 5.5 (orchestrator) · From FS-112's verifier (#31, merged as e0dc914) and its review, two wording points in explicit.md, "Contact in M1": (1) "Why 0.1 m/Δt²" says "1.90² + 0.1 = 3.69"; that squares the table's 1.895532 (1.895532² + 0.1 = 3.693), while 1.90² + 0.1 = 3.71. All stay below 4, and so does 1.895532² + 0.2 = 3.79 for a node between two tools. (2) Step 1 says that a node between t0 and 2t0 away can have g < 0 and go unseen; that holds for features whose face normals differ by up to 2 acos(1/4) = 151.04°. At a ridge with normals φ apart, a node can go unseen up to t0/(2 cos(φ/2)), 2.88 t0 at 160°. Neither changes an M1 value.

2026-12-25 · Opus 5.5 (orchestrator) · From FS-106 (#34, merged as cfb6baa; reference values #33, b02c417; ADR-0012), for explicit.md: (1) the balance error can reach about twice the relative energy deviation, because its denominator max(Ekin, Eint + Ehg) drops to about half the total energy while energy moves between kinetic and internal; (2) it peaks at the first contact, when every energy is small (the dome: 2.37 % in step 991, 0.55 % at most at the history rows); (3) 'grows by a factor of 1.46 per step' holds only in the linear phase: the free square's dilatation then settles into a period-2 cycle, and a deviatoric mode seeded by round-off grows about 1.83 per step (the verifier's finding 3); (4) a shell started with translations only excites its rotation-against-shear modes (ADR-0012).
<!-- SECTION:NOTES:END -->
