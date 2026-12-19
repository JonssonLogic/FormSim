---
id: FS-107
title: STL import, triangle mesh and bounding-volume hierarchy
status: Done
assignee:
  - '@implementer-b'
created_date: '2026-12-13T18:08:09Z'
updated_date: '2026-12-19T21:18:30Z'
labels:
  - tier-b
  - lane-geometry
milestone: m-1
dependencies:
  - FS-005
ordinal: 107000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Rigid tools as triangle meshes in `formsim-geom`: reading binary and ASCII STL files with the unit the user states, welding equal vertices, the face normals and the pseudo-normals of edges and vertices, the bounding-volume hierarchy, and the closest-point query that contact uses (`docs/theory/geometry.md`). FS-112's contact pass queries it for every blank node and tool in every time step, so the query is hot code. The scaffold (`FS-107: Scaffold`) holds the types, the signatures and the acceptance tests; the work is the function bodies and a benchmark.

**Requirements:** R-GEO-03 (STL import; the user states the unit), R-GEO-06 (STL tools get their vertex normals from the facets; the crease angle comes with FS-222).

**Owned paths:** `crates/formsim-geom/src/stl.rs`, `trimesh.rs`, `closest.rs` and `bvh.rs` (the function bodies, and private helpers in these files); `crates/formsim-geom/benches/` (new) with its `[[bench]]` entry in `crates/formsim-geom/Cargo.toml`; in `docs/theory/geometry.md`, the welding steps only (owner decision of 2026-12-19 on criterion #4). `crates/formsim-geom/tests/` may gain tests, but the scaffold's tests are only un-ignored, never changed. Shared files (implementer.md's hard rules): one CHANGELOG line; criterion's lines in Cargo.toml (a dev-dependency of formsim-geom, ADR-0003, and its `[workspace.dependencies]` entry if no merged task has added it yet) and Cargo.lock.

**Contracts:** none (`.fsgeo` comes with FS-221).

**Theory:** `docs/theory/geometry.md`, every section from "STL import" to "Pitfalls"; `docs/theory/explicit.md#contact-in-m1` for how contact uses the query (the radius, the open boundary, the knife-edge limit of FS-006's note 9).

**Interface:** the scaffold, merged before this task is Ready (names as merged):

```rust
// stl.rs
pub enum LengthUnit { Millimetre, Metre, Inch }
impl LengthUnit { pub fn to_mm(self) -> f64; }  // 1, 1000, 25.4
pub struct ImportReport {
    pub binary: bool,
    pub triangles_read: usize,
    pub degenerate_removed: usize,
    pub triangles: usize,
    pub vertices: usize,
    pub boundary_edges: usize,
    /// Facets whose stored normal points against the right-hand-rule normal.
    pub flipped_facet_normals: usize,
    /// Edges whose two face normals are more than 120° apart, where contact can miss a node.
    pub sharp_edges: usize,
}
pub struct StlImport { pub mesh: TriMesh, pub report: ImportReport }
/// No default unit: the caller states it (R-GEO-03).
pub fn read_stl(bytes: &[u8], unit: LengthUnit) -> Result<StlImport, GeomError>;

// trimesh.rs
formsim_core::define_id!(VertexId, "A vertex of a triangle mesh.");
formsim_core::define_id!(TriId, "A triangle of a triangle mesh.");
/// What welding did: the triangles read and the degenerate ones removed.
pub struct WeldReport { pub triangles_read: usize, pub degenerate_removed: usize }
pub struct TriMesh { /* vertices, triangles, normals, edges: private */ }
impl TriMesh {
    /// Welds the f32 corners as geometry.md#welding says, then scales by `scale` to mm.
    pub fn from_f32_corners(corners: &[[[f32; 3]; 3]], scale: f64) -> Result<(TriMesh, WeldReport), GeomError>;
    /// Checks the triangles (every vertex index in range, no zero area in f64), then the
    /// edges (manifold, consistently oriented), and computes the normals.
    pub fn new(vertices: Vec<Vec3>, triangles: Vec<[VertexId; 3]>) -> Result<TriMesh, GeomError>;
    pub fn vertices(&self) -> &[Vec3];
    pub fn triangles(&self) -> &[[VertexId; 3]];
    pub fn face_normal(&self, t: TriId) -> Vec3;
    /// The contact normal of a feature of triangle t (geometry.md#normals).
    pub fn feature_normal(&self, t: TriId, feature: Feature) -> Vec3;
    /// A boundary edge, or a vertex on one.
    pub fn on_boundary(&self, t: TriId, feature: Feature) -> bool;
    pub fn boundary_edges(&self) -> usize;
    /// L of geometry.md: the diagonal of the bounding box.
    pub fn bbox_diagonal(&self) -> f64;
    /// Every triangle reversed and every normal negated (the project's flip).
    pub fn flipped(&self) -> TriMesh;
}

// closest.rs
/// Edge k runs from corner k to corner (k + 1) mod 3; vertex k is corner k.
pub enum Feature { Face, Edge(u8), Vertex(u8) }
pub struct ClosestPoint { pub triangle: TriId, pub point: Vec3, pub distance_squared: f64, pub feature: Feature }
/// Ericson's region test (geometry.md#closest-point-on-a-triangle).
pub fn closest_on_triangle(x: Vec3, a: Vec3, b: Vec3, c: Vec3) -> (Vec3, f64, Feature);
/// Over all triangles, with geometry.md's candidate and tie rules; None without a candidate.
pub fn closest_brute_force(mesh: &TriMesh, x: Vec3, radius: f64) -> Option<ClosestPoint>;

// bvh.rs
pub struct Bvh { /* flat node array in depth-first order */ }
impl Bvh {
    pub fn build(mesh: &TriMesh) -> Bvh;
    /// The same result as closest_brute_force, bit for bit.
    pub fn closest(&self, mesh: &TriMesh, x: Vec3, radius: f64) -> Option<ClosestPoint>;
}

// error.rs
pub enum GeomError {
    Parse { line: usize, message: String },
    NotFinite { triangle: usize },
    IndexOutOfRange { triangle: usize },
    ZeroArea { triangle: usize },
    Empty,
    NonManifoldEdges { edges: Vec<(VertexId, VertexId)> },
    InconsistentEdges { edges: Vec<(VertexId, VertexId)> },
    /// Where the face normals cancel (owner decision, 2026-12-15).
    FoldedSurface { edges: Vec<(VertexId, VertexId)>, vertices: Vec<VertexId> },
}
```

**Benchmark:** `benches/closest.rs` with criterion: queries at radius t0 against a tessellated sphere of about 20 000 triangles; the pull request records the numbers as the baseline (FS-235).

**Pitfalls:** those of `docs/theory/geometry.md#pitfalls`, and:
- Parse ASCII numbers as f32 (`str::parse::<f32>` rounds correctly), so that ASCII and binary files weld the same way.
- Welding sorts with `f32::total_cmp` after −0.0 became +0.0; never a hash map, whose order is not fixed.
- The edge list comes from sorting the undirected edges; the same sort finds non-manifold and inconsistent edges.
- Box distances use squared distances throughout; compare squared distances with r², and r may be infinite.
- The query allocates nothing: an explicit stack of fixed size (the tree depth is at most about 2 log2 of the triangle count) instead of a `Vec` per call.

**Out of scope:** OBJ and `.fsgeo` (FS-221), Nagata patches and creases (FS-222), candidate lists and the tool-frame search with Newton projection (FS-223), automatic orientation toward the blank (R-GEO-08, FS-504).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Format by size (geometry.md#stl-import): a binary file whose header starts with "solid" reads as binary; ASCII files read as ASCII; a file whose size is not 84 + 50n is parsed as ASCII, and text that is not STL gives GeomError::Parse with its line number
- [x] #2 A cube of 12 triangles (36 corners), as binary and as ASCII: 8 vertices, 12 triangles, 0 boundary edges, the same mesh from both, vertex IDs in the order of first appearance (triangle order, then corner order), and vertex normals (±1, ±1, ±1)/√3 within 1e-15 relative
- [x] #3 Units: the same file read in mm, m and inch gives each coordinate as (x as f64)·1, ·1000 and ·25.4 of the f32 value, bit for bit; read_stl has no default unit (R-GEO-03)
- [x] #4 Welding: -0.0 and +0.0 weld into one vertex; corners that differ in the last bit of their f32 do not weld; triangles with two corners welded into one, or with zero area in f64 before the unit is applied, are removed and counted, and the remaining triangles keep their file order. The unit decides the outcome only for rare slivers that become degenerate after scaling: a sliver whose cross product becomes zero is removed and counted, and one whose vertex angles round to zero gives FoldedSurface (owner decision, 2026-12-19)
- [x] #5 Errors: a NaN or infinite coordinate gives NotFinite naming the triangle in file order; an edge of three triangles gives NonManifoldEdges and two triangles running along an edge in the same direction give InconsistentEdges, each listing the edge; a file with no triangles left gives Empty; TriMesh::new with a vertex index out of range gives IndexOutOfRange and with a zero-area triangle ZeroArea, each naming the triangle; after the edge checks, a surface that folds back on itself (geometry.md#normals: an interior edge with |n1 + n2| ≤ 2·10⁻⁶, a vertex with |Σ θi ni| ≤ 10⁻⁶ Σ θi), such as a double-sided triangle, a fold of 180° or the tip of a needle, gives FoldedSurface listing those edges and vertices (owner decision, 2026-12-15)
- [x] #6 Report: an open square of two triangles has 4 boundary edges; facets whose stored normal points against the right-hand-rule normal count as flipped; an edge whose face normals are more than 120° apart counts as sharp, and one at 119° does not
- [x] #7 Normals (geometry.md#normals): face normals by the right-hand rule; an interior edge gets the normalised sum of its two face normals and a boundary edge its face normal; at (0, 0, 0), where triangles to (2, 0, 0), (0, 1, 0) and (-1, -1, 1) meet with angles 90°, 125.26° and 125.26°, the vertex normal is the angle-weighted (0.300193840300891, 0.300193840300891, 0.9054100267231451) (computed by the orchestrator), within 1e-14 relative, not the area-weighted or unweighted mean
- [x] #8 closest_on_triangle gives the feature, the point and the squared distance of all 14 cases of geometry.md#reference-values (the symmetric and the scalene triangle) within 1e-14 relative, or 1e-15 absolute where the value is 0
- [x] #9 Bvh::closest equals closest_brute_force bit for bit (triangle, point, squared distance, feature) for 10 000 random points (SplitMix64 seed 1) around a tessellated sphere and a random open surface with radii 0.05 L, 0.5 L and infinite; a point at squared distance exactly 1 is found with radius 1 and not with radius 1 - 1e-12; a point above the shared edge of two triangles gets the lower triangle index
- [x] #10 Bvh::build follows geometry.md#bounding-volume-hierarchy: leaves of at most 4 triangles, boxes enlarged by η = 1e-9 L, the split along the longest axis of the centroid box (x before y before z on ties), triangles sorted by centroid and then index with ⌊n/2⌋ to the left; building twice gives identical node arrays
- [x] #11 feature_normal returns the face normal for Feature::Face and the pseudo-normal for edges and vertices; on_boundary is true for a boundary edge and for a vertex on one, and false for faces and interior features
- [x] #12 flipped() reverses every triangle and negates every face, edge and vertex normal; flipping twice gives back the original mesh
- [x] #13 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance tests pass, with the evidence in the pull request
- [x] #2 cargo xtask check is green
- [x] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [x] #4 Public items documented; the theory chapter updated if a formula changed
- [x] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [x] #6 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Scaffold merged as d8ec6d8 (#12), after three review rounds. It has 34 acceptance tests, and a test of the scale check that runs now. A reference implementation outside the repository passes them all, and 71 of 73 likely mistakes each fail at least one; the two survivors cannot change a result. Owner decisions of 2026-12-15: a surface that folds back on itself is rejected with GeomError::FoldedSurface (geometry.md, "Normals"); a vertex where two fans meet still passes in M1, and FS-222 detects it. For the implementation review: no test reaches step 4 of from_f32_corners, which removes a triangle that becomes zero only after scaling. No such triangle is known (none among three million random f32 triangles), so the reviewer reads that path.

2026-12-15 · Opus 5.5 (orchestrator) · Claimed. Branch: task/FS-107-stl-bvh. Agent: implementer-b.

2026-12-15 · Sonnet 5.5 · STL reader (binary and ASCII, `stl.rs`), welding, edge checks, normals, folds and flip (`trimesh.rs`), Ericson's region test and brute force (`closest.rs`), BVH build and allocation-free query (`bvh.rs`), criterion benchmark `benches/closest.rs` · all 34 un-ignored scaffold tests, the scale-check test and `tests/bvh_large.rs` pass; `cargo xtask check` green · baseline for FS-235: about 0.71 µs per query at radius t0 on a 19 800-triangle sphere, 10.6 ms to build · no follow-up tasks found; the reviewer should read step 4 of `from_f32_corners`, which no test reaches · none · `cargo test -p formsim-geom`, `cargo bench -p formsim-geom --bench closest`

2026-12-19 · Opus 5.5 (orchestrator) · Owner decision on criterion #4 (review round 1 of #14): accept and document. For rare f32 slivers that become degenerate only after scaling, the unit decides the outcome: a cross product that becomes zero removes the triangle (step 4, counted), and vertex angles that round to zero give FoldedSurface (found in the fix round: the metre sliver read in inches). No relative area tolerance. Criterion #4 is reworded; geometry.md's welding steps join the owned paths so that the fix round states the same. Also decided: read_stl's three grammar points from the verdict (a facet on the solid line is skipped silently; CR-only line ends fail with 'found the end of the file'; a UTF-16 ASCII file gets the binary hint) become a follow-up task, filed at the merge.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged as b50b6fe (#14), after two review rounds. STL import with a stated unit, exact welding, the edge and fold checks, angle-weighted normals, Ericson's closest point and an allocation-free BVH query in formsim-geom. Owner decision of 2026-12-19 on criterion #4: for rare slivers that become degenerate only after scaling, the unit decides the outcome. Follow-ups: FS-256 (read_stl grammar), FS-257 (robustness), and notes on FS-112, FS-221 and FS-235.
<!-- SECTION:FINAL_SUMMARY:END -->
