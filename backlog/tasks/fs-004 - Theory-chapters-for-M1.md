---
id: FS-004
title: Theory chapters for M1
status: Review
assignee:
  - '@orchestrator'
created_date: '2026-12-11T20:00:19Z'
updated_date: '2026-12-12T23:16:48Z'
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
<!-- SECTION:NOTES:END -->
