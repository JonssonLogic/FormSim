---
id: FS-004
title: Theory chapters for M1
status: Review
assignee:
  - '@orchestrator'
created_date: '2026-12-11T20:00:19Z'
updated_date: '2026-12-12T11:54:24Z'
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
<!-- SECTION:NOTES:END -->
