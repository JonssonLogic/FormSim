---
id: FS-252
title: S-rail forming compared with the NUMISHEET'96 results
status: To Do
assignee: []
created_date: '2026-12-13T18:09:14Z'
updated_date: '2026-12-26T21:35:09Z'
labels:
  - tier-a
  - lane-validation
  - numerics
milestone: m-2
dependencies:
  - FS-251
  - FS-243
ordinal: 252000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
M2's validation: the NUMISHEET'96 S-rail formed in FormSim and compared with the published experiments and simulations (draw-in, thinning along sections), with the report in `docs/validation/`. Comparisons with other codes are not part of this task: they are FS-254's, a local task, and stay in the private folder. The NUMISHEET'96 proceedings are on the papers-needed list. An outline: the Preparation session details it before Ready.

**Requirements:** R-QA-01 (forming benchmarks), R-QA-03 (public validation uses published benchmarks only).

**Owned paths:** `docs/validation/` (the S-rail report; detailed before Ready).

**Contracts:** none.

**Theory:** the NUMISHEET'96 benchmark specification (`docs/research/papers-needed.md`).

**Interface:** none.

**Pitfalls:** no commercial code is named as a reference in the public report (CLAUDE.md).

**Out of scope:** the performance pass (FS-253).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The public report in docs/validation compares FormSim's S-rail with the published NUMISHEET'96 data, with the tolerances the Preparation session sets
- [ ] #2 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [ ] #5 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
**Sources for the S-rail (2026-12-15).** The owner could not get the NUMISHEET'96 proceedings. Schwarze, M., Vladimirov, I.N. & Reese, S. (2011), *Computer Methods in Applied Mechanics and Engineering* 200:454–476, doi:10.1016/j.cma.2010.07.020, §4.2, documents the benchmark:
- the plan geometry (Fig. 6), with a die cavity 50 mm wide and a punch 47.6 mm wide;
- the process: a punch stroke of 37 mm at 5 mm/s; for springback, key point A is held in three directions, C in uy and uz, and F in uz;
- two of the benchmark's three materials, both 0.92 mm thick, with Voce hardening and friction: Al 6111-T4 at a blank holder force of 10 kN, and a high-strength steel at 200 kN;
- the measured results, in figures only:
  - the punch force against the stroke (Figs. 10 and 11);
  - sections J–D and I–E after springback, from one experiment (Figs. 14 and 15);
  - the key points A to H after springback (Figs. 16 and 17).

**Not in any source found:**
- measured thickness or thinning;
- the third material, a mild steel;
- the punch and die radii and the die depth.

**For the lane's Preparation session:**
- Criterion #1 compares the punch force against the stroke and the key points, in place of the draw-in and thinning that the description names.
  - The key points show the flange's draw-in, but they were measured after springback, which arrives in M3 (FS-304, FS-305).
  - Either FS-252 compares their in-plane positions before springback and states the difference, or that comparison moves to M3.
- The tool cross-section comes from the IGES tool files that FS-251 brings in, checked against Fig. 6.
- The values are digitized from the figures, with their uncertainty, about 1–2 mm for the key points.
- The NUMISHEET'93 square cup (Schwarze §4.3) has fully specified tools and measured draw-in at strokes of 15 and 40 mm, and needs no springback. It is a candidate second forming benchmark for M2; the owner decides.
- The NUMISHEET'96 row of `docs/research/papers-needed.md` changes with the lane's preparation.

2026-12-26 · Opus 5.5 (orchestrator) · The owner requests NUMISHEET'96's benchmark B2 pages (the specification, the experimental results EB 2.01 to EB 2.07, the committee's summary) from the library (#44, `docs/research/papers-needed.md`). Found meanwhile, open: Rojek, Oñate & Postek (1998), J. Mater. Process. Technol. 80–81:620–627, doi:10.1016/S0924-0136(98)00169-1, §7.1: the S-rail in IF steel at 10 kN, E = 2.06e5 MPa, ν = 0.3, Hill (1979) R = 1.82, σ = 526.0 (0.0058 + ε̄p)^0.233 MPa, μ = 0.11, stroke 37 mm; no thickness. Likely the benchmark's third material; the specification confirms it. When this task is detailed, use the copies if they have arrived, otherwise the open sources.
<!-- SECTION:NOTES:END -->
