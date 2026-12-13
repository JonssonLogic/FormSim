---
id: FS-004
title: Theory chapters for M1
status: Done
assignee:
  - '@orchestrator'
created_date: '2026-12-11T20:00:19Z'
updated_date: '2026-12-13T08:11:58Z'
labels:
  - tier-a
  - lane-process
milestone: m-0
dependencies:
  - FS-003
ordinal: 4000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
docs/theory/: the implementers' theory manual. Each chapter is completed just before its module starts; M0 completes the chapters M1 needs. Chapters cite the original literature.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The M1 chapters are complete
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-12 · Opus 5.5 (orchestrator) · Pull request #7: docs/theory/ (README, material, shell, explicit, geometry, mesh) and tools/refcalc/fs_004_theory_m1.py. Waits for the reviewer and for the owner's decision on BWC in FS-105 (recommended: without BWC in M1, added with FS-211 once Belytschko, Wong and Chiang 1992 is fetched). Merges after FS-003; then add the BLT 1984 and BWC 1992 rows to papers-needed.md on the branch.

2026-12-12 · Opus 5.5 (orchestrator) · Review round 1 on #7 stopped at the weekly usage limit before a verdict (head 7cc2f3e) · Still Review; no verdict posted · Next session: remove the reviewer worktree .claude/worktrees/agent-a22bf3bfea9a94b5a and its branch, then start a new reviewer for round 1; a fix round on the theory or the reference values runs at max · Open question: the BWC decision · gh pr view 7

2026-12-13 · Opus 5.5 (orchestrator) · Owner decisions: FS-105 builds plain BT in M1 and FS-211 adds BWC in M2 (shell.md, f652bfd); the chapters' open choices are accepted; the owner is fetching BLT 1984 and BWC 1992. The stopped round-1 reviewer's worktree is removed; a new reviewer runs round 1 on f652bfd.

2026-12-13 · Opus 5.5 (orchestrator) · Review round 1 on #7 (head f652bfd): changes requested, 6 Must fix. 1 O-grid rows rounded half-to-even (R50/h2: M=13, 2753 nodes, 2688 elements; R25/h5: M=3, 121, 108); 3 explicit.md's stability claim fails for one free element; 4 explicit.md lacks Reference values. Owner: 2 the w-mode hourglass constant (t vs t³; the dimension argument does not hold), 5 BT 1983 hourglass control vs ADR-0006's physical control (BL 1994), 6 BVH in M1 vs ADR-0008's brute force. Pushed 91ef6c8 (main merged, the BLT 1984 and BWC 1992 rows, both fetched). The fix round runs at max.

2026-12-13 · Opus 5.5 (orchestrator) · Owner decisions on round 1: A, BLT 1984 hourglass control in M1 (with its Appendix B correction), and Belytschko-Leviathan 1994 physical stabilization with BWC in M2 (FS-211), noted in ADR-0006; B, FS-106 searches through FS-107's BVH, with t0/2 and no damping or friction, noted in ADR-0008; C, the element frame as the material frame in M1 and FS-207 in M2, noted in ADR-0005. The w-mode constant follows BLT 1984 eq. 4.8 (t³, no A). Round 1 fixes pushed: b80208b (the decisions) and c595a64 (the fixes), CI green, with comments on #7. Decision 3's O-grid size range becomes 0.686h to 1.109h (#7's body updated). Next: reviewer round 2.

2026-12-13 · Opus 5.5 (orchestrator) · Review round 2 on #7 (c595a64): approve, with three Should fix points (the rounding guard in the script, a normwise tolerance in material.md, two wordings in explicit.md) and a note for the owner. Owner decision: elastic moduli in M1's hourglass control; ADR-0006 records it with the conjugate moments. Belytschko and Leviathan (1994) fetched. Fixes in d01871a; round 3: approve (d01871a), with one optional point filed in FS-006's notes. Merged as 06fa15a.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged as 06fa15a (#7). docs/theory/ with the M1 chapters (material, shell, explicit, geometry, mesh) and tools/refcalc/fs_004_theory_m1.py, which computes every reference value two ways and exits 1 on any disagreement. Owner decisions of 2026-12-13 in ADR-0005, ADR-0006 and ADR-0008. Three review rounds.
<!-- SECTION:FINAL_SUMMARY:END -->
