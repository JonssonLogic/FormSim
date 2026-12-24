---
id: FS-103
title: Structured quad mesher and the mesh quality report
status: Done
assignee:
  - '@implementer-c'
created_date: '2026-12-13T18:08:00Z'
updated_date: '2026-12-24T22:18:18Z'
labels:
  - tier-c
  - lane-geometry
milestone: m-1
dependencies:
  - FS-005
ordinal: 103000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
All-quad meshes of the M1 blanks, a rectangle and a circle (an O-grid), with the exact node and element numbering of `docs/theory/mesh.md`, and the quality report that every blank mesh gives (R-MESH-01). The explicit solver meshes the dome's circular blank with it (FS-106, FS-110), and FS-111 shows the report before a run. The scaffold (`FS-103: Scaffold`) holds the types, the signatures and the acceptance tests; the work is filling in the function bodies.

**Requirements:** R-MESH-01 (an all-quad mesh at a target size, with a quality report).

**Owned paths:** `crates/formsim-mesh/src/structured.rs` and `crates/formsim-mesh/src/quality.rs` (the function bodies, and private helpers in these files); `crates/formsim-mesh/tests/` may gain tests, but the scaffold's tests are only un-ignored, never changed.

**Contracts:** none.

**Theory:** `docs/theory/mesh.md`, all of it: Conventions, Rectangle, Circle, Quality metrics, Reference values and Pitfalls.

**Interface:** the scaffold, merged before this task is Ready (names as merged):

```rust
// structured.rs
/// An all-quad mesh. Elements list their nodes counterclockwise about the blank normal.
pub struct QuadMesh { pub nodes: Vec<Vec3>, pub elements: Vec<[NodeId; 4]> }
impl QuadMesh {
    /// Nodes on edges that belong to one element only, ascending.
    pub fn boundary_nodes(&self) -> Vec<NodeId>;
}
pub struct Rectangle { pub corner: Vec2, pub width: f64, pub height: f64 }
impl Rectangle {
    /// (nx, ny) = (max(1, round(W/h)), max(1, round(H/h))), round half away from zero.
    pub fn divisions(&self, h: f64) -> Result<(usize, usize), MeshError>;
    /// The mesh in the plane z = z0 (mesh.md#rectangle).
    pub fn mesh(&self, z0: f64, h: f64) -> Result<QuadMesh, MeshError>;
}
pub struct Circle { pub centre: Vec2, pub radius: f64 }
impl Circle {
    /// (N, M) of mesh.md#circle.
    pub fn divisions(&self, h: f64) -> Result<(usize, usize), MeshError>;
    pub fn mesh(&self, z0: f64, h: f64) -> Result<QuadMesh, MeshError>;
}
// error.rs (complete in the scaffold)
pub enum MeshError {
    /// A size that is zero, negative or not finite; `size` says which.
    InvalidSize { size: Size, value: f64 },
    /// More than 2³² nodes, the number of u32 IDs; checked before anything is allocated.
    TooManyNodes { nodes: u64 },
}
/// The size that InvalidSize names: an enum, so that FS-111 maps it to message IDs without
/// depending on spelling.
pub enum Size { Width, Height, Radius, ElementSize }

// quality.rs
/// The minimum and maximum of one metric, with the element where each occurs (the lowest
/// ID on ties).
pub struct Extremes { pub min: f64, pub min_element: ElemId, pub max: f64, pub max_element: ElemId }
pub struct QualityReport {
    pub corner_angle_deg: Extremes,
    pub jacobian_ratio: Extremes,
    pub aspect_ratio: Extremes,
    /// Mean edge length divided by the target size h.
    pub size_ratio: Extremes,
    pub warpage_deg: Extremes,
    /// Elements with a corner Jacobian that is not positive (<= 0, or NaN).
    pub invalid_elements: usize,
}
/// None for a mesh without elements. `normal` is the blank's unit normal.
pub fn quality(mesh: &QuadMesh, normal: Vec3, h: f64) -> Option<QualityReport>;
```

**Pitfalls:** those of `docs/theory/mesh.md#pitfalls`, and:
- `f64::round` rounds half away from zero, as mesh.md requires; `round_ties_even` and Python's `round` do not. The rounding ties in the tests catch the wrong one.
- Compute a coordinate as x0 + W·(i/nx) with i/nx first, exactly as written; a different order of the same operations gives different bits, and the tests compare bits.
- The outer ring of the circle shares its first and last block boundaries: p + 1 is taken modulo 4N.
- Corner angles in degrees, unsigned; the Jacobian ratio is min JI / max |JI| per element (mesh.md, changed by the scaffold's review), so that an inverted element gives 0 or less; warpage is the larger of the two triangle-pair angles.
- A metric that is NaN is the worst value in the extremes, as the doc comment of `quality` says. `f64::min` and `f64::max` skip a NaN, so they do not give that rule.
- No `HashMap` for the boundary edges: sort the edges, so that the result does not depend on hash order.

**Out of scope:** outlines with holes, the adaptive mesh and state transfer (FS-241 to FS-244); meshes in planes other than z = z0.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Rectangle divisions and numbering (mesh.md#rectangle): W 10, H 4, h 3 gives 3 × 1; W 5, H 5, h 2 gives 3 × 3 (a tie that rounding half to even makes 2 × 2); node (i, j) has ID j(nx + 1) + i and the position (x0 + W·(i/nx), y0 + H·(j/ny), z0) bit for bit; element (i, j) has ID j·nx + i and the nodes (i, j), (i+1, j), (i+1, j+1), (i, j+1)
- [x] #2 The last rectangle node lies exactly at x0 + W: W 0.3 with h 0.1 gives nx = 3 and x = 0.3 bit for bit, where adding 0.1 three times gives 0.30000000000000004 (mesh.md#conventions)
- [x] #3 Circle counts (mesh.md#reference-values): (R, h) = (50, 2), (100, 2) and (25, 5) give (N, M) = (32, 13), (64, 25) and (6, 3), 2753, 10625 and 121 nodes and 2688, 10496 and 108 elements, exactly; the first and the third are rounding ties
- [x] #4 Circle structure for the three cases: all node positions distinct; distinct edges = nodes + elements - 1 (Euler's formula for a disc); every corner Jacobian about +Z positive; outer-ring nodes at distance R from the centre within 1e-12 relative; ring node (m, p) has the ID and position of mesh.md#circle at p = 0, N, 2N, 3N and 4N - 1 for m = 1 and M
- [x] #5 The circle mesh's area equals 2N R² sin(π/(2N)) within 1e-12 relative, and area/(πR²) equals mesh.md's 0.9995984531, 0.9998996042 and 0.9886159295 within 1e-9 relative
- [x] #6 quality() of the three circles matches mesh.md's table (minimum angle, maximum angle 135°, maximum aspect ratio, minimum Jacobian ratio, size/h range) within 1e-9 relative, with warpage 0 within 1e-12 degrees and no invalid elements
- [x] #7 quality() of a rectangle gives angles of 90° and Jacobian ratio 1 within 1e-12, and aspect ratio max(W/nx, H/ny)/min(W/nx, H/ny) within 1e-12 relative; a 2 × 1 rectangle of unit squares reports element 0 for every minimum and maximum (ties go to the lowest ID)
- [x] #8 Hand-made meshes: a clockwise element and a non-convex element each count as invalid; the warped element (0, 0, 0), (1, 0, 0), (1, 1, 0.1), (0, 1, 0) has warpage 8.069301159393782° (computed by the orchestrator) within 1e-12 relative; a distorted element 1 among squares is reported as min_element 1 of the corner angle
- [x] #9 boundary_nodes() gives the 2(nx + ny) perimeter nodes of a rectangle and the 4N outer-ring nodes of a circle, in ascending order
- [x] #10 Invalid input returns MeshError: h, width, height or radius that is 0, negative, NaN or infinite gives InvalidSize naming it with its Size; R 1 with h 1e-6, whose node count exceeds 2^32 (the number of u32 IDs), gives TooManyNodes before any allocation, and so does h 1e-10, whose count exceeds u64::MAX (TooManyNodes with nodes = u64::MAX); an empty mesh gives quality() = None
- [x] #11 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance tests pass, with the evidence in the pull request
- [x] #2 cargo xtask check is green
- [x] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [x] #4 Public items documented; the theory chapter updated if a formula changed
- [x] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-24 · Opus 5.5 (orchestrator) · Scaffold merged as 95a720e (#21), approved in round 3. The interface above is the scaffold's: InvalidSize names its size with the Size enum, the Jacobian ratio is min JI / max |JI| (mesh.md changed with it), and a NaN metric is the worst value in the extremes. The owner decided on 2026-12-24 that a mesh that does not fit in memory is reported, not left to abort: FS-264 (M2) does it with try_reserve.

2026-12-24 · Opus 5.5 (orchestrator) · Claimed. Branch: task/FS-103-structured-mesher. Agent: implementer-c.

2026-12-24 · Haiku 5.5 (implementer-c) · `Rectangle::divisions/mesh`, `Circle::divisions/mesh` (structured.rs: grid helper, ring and outer-element construction), `QuadMesh::boundary_nodes` (sorted edges, once-owned edges), `quality()` with `element_metrics` and the NaN/tie fold (quality.rs); tests un-ignored, plus `outer_ring_is_exactly_on_the_circle_points` (circle.rs) and `boundary_ignores_unnamed_nodes` (rectangle.rs); one CHANGELOG line · all 25 scaffold acceptance tests pass, the 2 added pass; `cargo xtask check` green (5 steps) · follow-up: FS-264 (M2) still owes the allocation-failure path (`try_reserve`) for meshes under 2³² nodes, which this task does not cover; the element-ID conversion in quality.rs uses `expect` (unreachable for a mesh within u32 IDs) · open questions: none · `cargo test -p formsim-mesh`, `cargo xtask check -q`
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged as ff56c6f (#26). Rectangle and O-grid meshes with mesh.md's numbering, boundary_nodes and the quality report (R-MESH-01), after two review rounds.
<!-- SECTION:FINAL_SUMMARY:END -->
