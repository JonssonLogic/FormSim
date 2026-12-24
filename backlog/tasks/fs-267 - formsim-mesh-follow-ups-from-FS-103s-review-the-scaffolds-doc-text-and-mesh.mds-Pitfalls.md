---
id: FS-267
title: >-
  formsim-mesh follow-ups from FS-103's review: the scaffold's doc text and
  mesh.md's Pitfalls
status: To Do
assignee: []
created_date: '2026-12-24T22:18:12Z'
labels:
  - tier-c
  - lane-geometry
dependencies: []
ordinal: 267000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from the review of FS-103 (#26, merged as ff56c6f). Documentation only; the code is right.

- quality()'s `# Panics` section does not list the `expect` on the element ID (crates/formsim-mesh/src/quality.rs), which panics for a hand-built QuadMesh with more than 2³² elements.
- The docs of the `Extremes` fields ("The smallest value", "The lowest-numbered element with the smallest value") leave out the rule that a NaN metric is the worst value and is never replaced.
- docs/theory/mesh.md, "Pitfalls", says that the tie cases catch `ceil`. That holds for N only; for M it is the case R 12, h 2.5, (N, M) = (6, 2), which the test `m_rounds_rather_than_takes_the_ceiling` pins.
- The outer-ring test in crates/formsim-mesh/tests/circle.rs moved its doc comment to a helper, and the comment does not name the accumulated-φ mistake it catches.

Owned paths, criteria and tests come with the detailing.
<!-- SECTION:DESCRIPTION:END -->
