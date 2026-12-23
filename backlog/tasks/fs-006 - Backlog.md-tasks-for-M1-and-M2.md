---
id: FS-006
title: Backlog.md tasks for M1 and M2
status: Done
assignee:
  - '@orchestrator'
created_date: '2026-12-11T20:00:20Z'
updated_date: '2026-12-23T00:25:28Z'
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
- [x] #1 The board shows a ready queue
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-13 · Opus 5.5 (orchestrator) · From FS-004 (#7), for the M1 tasks: (1) FS-105 implements the BLT 1984 hourglass control with the (B.11) warping terms and the conjugate moments, without BWC (shell.md); its verifier computes strain rates, resultants, nodal forces and hourglass forces on a rotated element, with the internal-power identity as the second way. (2) FS-106: contact through FS-107's BVH, t0/2, no damping or friction, the crossing and open-boundary rules, and single-element tests at a time-step factor of at most 0.79 (explicit.md). (3) FS-104 and FS-105 use the element frame as the material frame; FS-207 brings ADR-0005's material frame. (4) FS-101 proposes SPEC.md defaults for the hourglass coefficients (0.05), the stroke (S, V, tr) and the run's end time, for the owner to approve. (5) FS-211 replaces the M1 hourglass control with Belytschko-Leviathan 1994, whose paper is needed.

2026-12-13 · Opus 5.5 (orchestrator) · From FS-004's rounds 2 and 3 (#7, merged as 06fa15a): (6) Belytschko-Leviathan 1994 is now fetched (private folder); FS-211 writes shell.md's section on its physical stabilization before it starts. (7) FS-104's criteria use material.md's normwise tolerance (stress normwise to 1e-12, the scalars relative, case D's zeros exact), not per-component. (8) M1's hourglass control uses the elastic E and G (owner decision, ADR-0006). When FS-211 writes its section, it states that Belytschko and Leviathan's remark on the moduli (§6.3.4) concerns their own physical stabilization, so it supports the M1 choice only indirectly (round 3's optional point). (9) explicit.md: the contact search radius t0 can miss a node at a knife edge (adjacent face normals more than 120° apart); FS-106 or FS-107 may warn on such tool features.

2026-12-13 · Opus 5.5 (orchestrator) · From FS-005 (#9, merged as c9bb535), for the M1 and M2 tasks: (10) FS-104 needs conversions between Stress2/Strain2 and a Vec3 in Voigt order (11, 22, 12); its task says where they go (formsim-core, or FS-104's own crate) and names them. (11) serde 1 is declared in `[workspace.dependencies]` as `serde_renamed` (formsim-core renames it so that a `::serde::` path in `define_id!` fails to build). The first task whose crate uses serde directly adds a plain `serde = "1"` entry to its owned paths. (12) The tangent checks of FS-104, FS-105, FS-207 and FS-302 must not rely on `check_jacobian` alone while FS-017 is open: its single scale (the largest entry of the whole matrix) lets a wrong small entry pass. (13) FS-235's baseline covers `ordered_sum_n`, which allocates one Vec of len/1024 chunk sums per call.

2026-12-13 · Opus 5.5 (orchestrator) · Claimed. Branch: task/FS-006-m1-m2-tasks. Owner decisions in the Preparation session: M1's tasks in full; M2's outlined (scope, crate, dependencies, known reference values) with one theory task per lane, each lane detailed just before it starts; the contract tasks FS-101, FS-102 and FS-111 are designed by their implementers, who write the ADRs, and the owner approves at merge.

2026-12-13 · Opus 5.5 (orchestrator) · Pull request #10 (head 4efaa70): the M1 tasks in full (FS-101 to FS-113, with FS-112 and FS-113 split from the plan's FS-106 and FS-109), the M2 tasks as outlines (FS-201 to FS-255) with the theory tasks FS-200, FS-210, FS-220, FS-230 and FS-240, the labels lane-api and lane-validation, and SPEC.md's Tasks column. The reviewer checks it; FS-017 is detailed on main meanwhile.

2026-12-23 · Opus 5.5 (orchestrator) · Note 12 is settled by FS-017 (#17, merged as d95ecdb): tangent checks use FdOptions { scale: FdScale::Entry, atol, .. }; FS-105's pitfall now says so.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged as 5370c78 (#10). 46 task files: the 13 M1 tasks in full and 33 M2 tasks (28 outlines, 5 theory tasks); three review rounds.
<!-- SECTION:FINAL_SUMMARY:END -->
