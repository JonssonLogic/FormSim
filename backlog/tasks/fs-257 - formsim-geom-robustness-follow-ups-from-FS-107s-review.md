---
id: FS-257
title: formsim-geom robustness follow-ups from FS-107's review
status: To Do
assignee: []
created_date: '2026-12-19T21:18:17Z'
labels:
  - tier-b
  - lane-geometry
milestone: m-2
dependencies:
  - FS-107
ordinal: 257000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from the review of FS-107 (#14, rounds 1 and 2). None of these can be reached from read_stl's f32 input in the three units, but each needs a fix or a stated limit:

- TriMesh::new with extreme f64 coordinates (about 1e-150 or 1e160 mm) accepts triangles whose cross product is non-zero but whose normalised normal is NaN or infinite. NaN then passes the fold checks, because `norm <= EDGE_FOLD` is false for NaN. Fix before FS-221 (.fsgeo) calls TriMesh::new.
- Bvh::closest and closest_brute_force return None for a NaN radius or a NaN query point, and treat a negative radius as its absolute value. Add a debug_assert or a documented check; FS-112 checks that node positions are finite.
- More than 2^32 distinct corners (a file of about 72 GB) overflow the u32 `run` counter in from_f32_corners: reject such a file with an error.
- The comment at crates/formsim-geom/tests/review_round_1.rs:149-150 is unclear (round 2's optional Should fix).

The allocation-counting test for the query is a note on FS-235. Owned paths, criteria and tests come with the detailing.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Public items documented; the theory chapter updated if a formula changed
- [ ] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [ ] #6 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
- [ ] #7 Student-facing errors are dialogs with cause and fix; UI strings are in the string table
<!-- DOD:END -->
