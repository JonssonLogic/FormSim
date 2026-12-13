---
id: FS-006
title: Backlog.md tasks for M1 and M2
status: To Do
assignee: []
created_date: '2026-12-11T20:00:20Z'
updated_date: '2026-12-13T07:29:02Z'
labels:
  - tier-a
  - lane-process
milestone: m-0
dependencies:
  - FS-002
  - FS-003
  - FS-004
ordinal: 6000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Write the M1 and M2 tasks with full specifications: owned paths, contracts, theory links, interface signatures, pitfalls, acceptance criteria with reference values (source and tolerance), labels and dependencies.

Backlog.md gives a new task the highest existing ID + 1. To keep the plan's IDs (FS-101, FS-201, ...), write the first file of each ID group by hand and create the rest in order; Backlog.md reads hand-made files (checked in FS-007).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The board shows a ready queue
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-13 · Opus 5.5 (orchestrator) · From FS-004 (#7), for the M1 tasks: (1) FS-105 implements the BLT 1984 hourglass control with the (B.11) warping terms and the conjugate moments, without BWC (shell.md); its verifier computes strain rates, resultants, nodal forces and hourglass forces on a rotated element, with the internal-power identity as the second way. (2) FS-106: contact through FS-107's BVH, t0/2, no damping or friction, the crossing and open-boundary rules, and single-element tests at a time-step factor of at most 0.79 (explicit.md). (3) FS-104 and FS-105 use the element frame as the material frame; FS-207 brings ADR-0005's material frame. (4) FS-101 proposes SPEC.md defaults for the hourglass coefficients (0.05), the stroke (S, V, tr) and the run's end time, for the owner to approve. (5) FS-211 replaces the M1 hourglass control with Belytschko-Leviathan 1994, whose paper is needed.
<!-- SECTION:NOTES:END -->
