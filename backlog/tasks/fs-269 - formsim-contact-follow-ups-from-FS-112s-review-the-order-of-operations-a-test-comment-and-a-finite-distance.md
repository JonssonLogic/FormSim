---
id: FS-269
title: >-
  formsim-contact follow-ups from FS-112's review: the order of operations, a
  test comment, and a finite distance
status: To Do
assignee: []
created_date: '2026-12-24T22:58:29Z'
updated_date: '2026-12-25T10:11:00Z'
labels:
  - tier-c
  - lane-explicit
dependencies: []
ordinal: 269000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from the review of FS-112 (#25, merged as aa3a6f7; reference values #31, e0dc914).

- No test pins the order of operations of the stiffness k = 0.1 m/Δt² and the force bit for bit: computing 0.1 * m / (dt * dt) in another order passes every test. The verifier gives the bits: k = 11111.11111111111 (0x40C5B38E38E38E3A) and the face force 11.11111111111112 N (0x402638E38E38E395) for the node at z = 0.499.
- crates/formsim-contact/tests/vertex.rs: the comment on the diagonal node's 1e-12 tolerance says the rounding of the node to f64 moves the force by 1.9e-13; the reviewer measured 1.6e-13.
- The contact query has no debug_assert! that the distance d is finite. FS-222 rewrites the query on Nagata patches; add it there if that comes first.

Owned paths, criteria and tests come with the detailing.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-25 · Opus 5.5 (orchestrator) · From FS-273's review (#37): crates/formsim-contact/tests/limits.rs lines 51, 57 and 63 expect a panic message of only 'contact_pass:', which matches any of that function's three asserts; each test should expect the text of its own assert.
<!-- SECTION:NOTES:END -->
