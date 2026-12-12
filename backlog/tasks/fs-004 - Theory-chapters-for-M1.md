---
id: FS-004
title: Theory chapters for M1
status: Review
assignee:
  - '@orchestrator'
created_date: '2026-12-11T20:00:19Z'
updated_date: '2026-12-12T23:47:47Z'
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
- [ ] #1 The M1 chapters are complete
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-12 · Opus 5.5 (orchestrator) · Pull request #7: docs/theory/ (README, material, shell, explicit, geometry, mesh) and tools/refcalc/fs_004_theory_m1.py. Waits for the reviewer and for the owner's decision on BWC in FS-105 (recommended: without BWC in M1, added with FS-211 once Belytschko, Wong and Chiang 1992 is fetched). Merges after FS-003; then add the BLT 1984 and BWC 1992 rows to papers-needed.md on the branch.

2026-12-12 · Opus 5.5 (orchestrator) · Review round 1 on #7 stopped at the weekly usage limit before a verdict (head 7cc2f3e) · Still Review; no verdict posted · Next session: remove the reviewer worktree .claude/worktrees/agent-a22bf3bfea9a94b5a and its branch, then start a new reviewer for round 1; a fix round on the theory or the reference values runs at max · Open question: the BWC decision · gh pr view 7

2026-12-13 · Opus 5.5 (orchestrator) · Owner decisions: FS-105 builds plain BT in M1 and FS-211 adds BWC in M2 (shell.md, f652bfd); the chapters' open choices are accepted; the owner is fetching BLT 1984 and BWC 1992. The stopped round-1 reviewer's worktree is removed; a new reviewer runs round 1 on f652bfd.

2026-12-13 · Opus 5.5 (orchestrator) · Review round 1 on #7 (head f652bfd): changes requested, 6 Must fix. 1 O-grid rows rounded half-to-even (R50/h2: M=13, 2753 nodes, 2688 elements; R25/h5: M=3, 121, 108); 3 explicit.md's stability claim fails for one free element; 4 explicit.md lacks Reference values. Owner: 2 the w-mode hourglass constant (t vs t³; the dimension argument does not hold), 5 BT 1983 hourglass control vs ADR-0006's physical control (BL 1994), 6 BVH in M1 vs ADR-0008's brute force. Pushed 91ef6c8 (main merged, the BLT 1984 and BWC 1992 rows, both fetched). The fix round runs at max.
<!-- SECTION:NOTES:END -->
