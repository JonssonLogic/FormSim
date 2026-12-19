# Geometry

Tool and blank geometry as triangle meshes: STL import, welding, normals, the bounding-volume
hierarchy and the closest-point query that contact uses.

| Sections | Complete for | Tasks |
|---|---|---|
| [STL import](#stl-import) to [Reference values](#reference-values) | M1 | FS-107 |
| `.fsgeo` with exact CAD normals, Nagata patches with creases and their degenerate cases, the search in the tool frame with candidate lists and Newton projection | M2, written before FS-221 starts | FS-221 to FS-223 |

## STL import

- **Binary or ASCII.** A binary STL file has an 80-byte header, a little-endian u32 triangle
  count n, and 50 bytes per triangle: the facet normal and the three vertices as twelve f32,
  then a u16 attribute. The file is binary exactly when its size is 84 + 50n; otherwise it is
  parsed as ASCII (`solid … facet normal … outer loop … vertex … endloop … endfacet …
  endsolid`). Do not test for the word `solid`: many binary files start with it too.
- **Units.** STL has none. The user states the unit (R-GEO-03): mm, m or inch, converted to mm
  with the factor 1, 1000 or 25.4 after welding. There is no default unit.
- **Facet normals in the file** are not used. The geometry's normal comes from the vertex
  order by the right-hand rule. The import report counts the facets whose stored normal
  points the other way, as a hint that the file may be inconsistent.
- **Bad values:** a NaN or infinite coordinate is an error that names the triangle.

## Welding

STL repeats each vertex for every triangle that uses it. Welding merges equal vertices into
one, so that triangles share vertices and edges:

1. Normalise −0.0 to +0.0 in the f32 coordinates read from the file.
2. Sort the corners by their coordinates (`f32::total_cmp` on x, then y, then z), and merge
   runs of equal coordinates. Equality is exact: exporters write a shared vertex with the same
   bits each time.
3. Remove degenerate triangles: two corners welded into one vertex, or zero area after
   conversion to f64, before the unit is applied.
4. Apply the unit: each coordinate becomes `(x as f64) · factor`. A remaining triangle whose
   cross product is exactly zero after the scaling is removed too, and counted with the
   others, so that every triangle of the mesh has a normal. Such slivers exist: f32 corners
   whose cross product is not zero before the scaling and rounds to zero after it, in one
   unit and not in the others. For them the unit decides the outcome: the sliver is removed
   in one unit, and in another it stays, and then the angles at its vertices can round to
   zero, which makes the surface fold at that vertex ([Normals](#normals)) and stops the
   import. The remaining triangles keep their file order and are numbered in it.
5. Number the welded vertices in order of first appearance in the remaining triangles
   (triangle order, then corner order). The numbering does not depend on the sort, and every
   vertex belongs to a triangle, so none is left without a normal.
6. Build the edge list by sorting the triangles' undirected edges, again with no hash order.

No welding within a tolerance is done in M1.

- **Errors:** a non-manifold edge (used by three or more triangles), an inconsistently
  oriented edge (two triangles that run along it in the same direction) or a surface that
  folds back on itself stops the import with an error that lists the edges, and for a fold
  the vertices, because the contact normals are not defined there ([below](#normals)).
- **The import report** counts the triangles, the vertices, the removed degenerate triangles
  and the boundary edges (used by one triangle). A file that needed tolerance welding shows
  up as many boundary edges.

## Normals

For a triangle (v0, v1, v2):

```text
nf = (v1 − v0) × (v2 − v0) / |(v1 − v0) × (v2 − v0)|,    Af = |(v1 − v0) × (v2 − v0)| / 2
```

**Pseudo-normals** of edges and vertices (Thürmer and Wüthrich 1998; Bærentzen and Aanæs
2005):

- an edge: the normalised sum of the face normals of its two triangles, or the face normal on
  a boundary edge;
- a vertex: the normalised sum of the face normals of its triangles, each weighted by the
  triangle's angle at that vertex, θ = atan2(|e1 × e2|, e1 · e2) for the triangle's two
  edges e1 and e2 out of the vertex. Not acos(e1 · e2 / (|e1| |e2|)): near 0, where
  1 − cos θ ≈ θ²/2, it keeps only about half the digits of θ. At the tip of a thin
  triangle, the vertex normal and the fold rule below would then follow rounding noise.

**The contact normal** of a closest point p is the normal of the feature p lies on: the face
normal in a triangle's interior, otherwise the pseudo-normal of the edge or vertex. With these
normals, the sign of (x − p) · n tells the side of the surface correctly also at edges and
vertices (Bærentzen and Aanæs 2005), provided that the surface around the feature is a
consistently oriented manifold. Welding makes non-manifold and inconsistently oriented edges
errors. A surface can still fold back on itself and pass both checks: a double-sided sheet
(each triangle also present reversed) or a fold of 180°. There the face normals around an
edge or a vertex cancel, so their sum has no direction (0/0, or a random direction left by
rounding). The mesh is rejected where they cancel: at an interior edge with
|n1 + n2| ≤ 2·10⁻⁶, faces within 2·10⁻⁶ rad of opposite, and at a vertex with
|Σ θi ni| ≤ 10⁻⁶ Σ θi, with the angles θi computed as above. So every interior edge meets
that condition, and so does every interior vertex whose triangles form one fan. A vertex
where two fans meet, such as the common tip of two cones, still passes in M1, with a normal
that mixes the two; M2 detects it (FS-222). Tool surfaces are open, though: for a boundary
edge, or a vertex on one, the side of a point beside the surface is not defined, and contact
treats such a feature as no contact ([explicit.md](explicit.md#contact-in-m1)).

**Orientation:** a tool's contact side is the side its normals point to. The project can flip
a tool; that is the user's explicit choice (CLAUDE.md, "No hidden conventions"). Automatic
orientation toward the blank comes later (R-GEO-08). The contact normal then points from the
tool toward the blank (ADR-0005).

## Bounding-volume hierarchy

A binary tree of axis-aligned boxes (AABBs) over the triangles, built once per tool. Tools
only translate, so the tree is built in the tool's own frame, and a query moves the point
instead of the tree ([explicit.md](explicit.md#contact-in-m1)).

**Build,** top down, deterministic:

- A node's box is the union of its triangles' boxes, enlarged by η = 10⁻⁹ L on every side,
  where L is the diagonal of the tool's bounding box (the reason is below).
- Split a node along the longest axis of its triangles' centroid box, and when two axes are
  equally long, along the lower one (x before y before z). Sort its triangles by the centroid
  coordinate on that axis, ties broken by triangle index, and give the first ⌊n/2⌋ to the
  left child and the rest to the right.
- A leaf holds at most 4 triangles.
- Store the nodes in a flat array in depth-first order, with child indices, not pointers.

**Closest-point query** for a point x within a radius r (r may be infinite):

- A triangle is a candidate when its squared distance from x is at most r², so a triangle
  at exactly r is accepted. The result is the candidate with the smallest squared distance
  and, on an exact tie, the lowest triangle index; with no candidate, the query returns none.
- Visit nodes depth first, the nearer child first, by the squared distance from x to the
  child's box: Σ over the axes of max(lo − x, 0, x − hi)².
- Skip a box whose squared distance is greater than the best squared distance so far (r²
  before the first candidate). A box at exactly that distance is still visited, so that the
  tie rule sees every candidate.
- In a leaf, compute the closest point on each triangle ([below](#closest-point-on-a-triangle))
  and update the result by the rule above.

**Why the boxes are enlarged.** The computed closest point on a triangle can lie a rounding
error outside the triangle's box, so its computed distance can be smaller than the box's.
Without a margin, the hierarchy could then skip a triangle that a search over all triangles
picks. The rounding errors are about 10⁻¹⁶ times the coordinates, so η stays far above them
unless the tool lies more than a million times its own size from the origin, and far below
any length in the model. With it, a box's distance is a lower bound of the computed distance
of every triangle in the box.

**Brute force gives the same answer.** The same closest-point function over all triangles,
with the same candidate rule, returns the same triangle, point and distance bit for bit: the
hierarchy computes every triangle that could win or tie, and the result rule is a total
order. FS-107's acceptance test checks that.

## Closest point on a triangle

The region test of Ericson (2005, section 5.1.5). For the point x and the triangle (a, b, c):

```text
ab = b − a,  ac = c − a,  ap = x − a
d1 = ab·ap,  d2 = ac·ap
if d1 ≤ 0 and d2 ≤ 0:                              p = a                       (vertex a)
bp = x − b;  d3 = ab·bp,  d4 = ac·bp
if d3 ≥ 0 and d4 ≤ d3:                             p = b                       (vertex b)
vc = d1 d4 − d3 d2
if vc ≤ 0 and d1 ≥ 0 and d3 ≤ 0:                   p = a + (d1/(d1 − d3)) ab   (edge ab)
cp = x − c;  d5 = ab·cp,  d6 = ac·cp
if d6 ≥ 0 and d5 ≤ d6:                             p = c                       (vertex c)
vb = d5 d2 − d1 d6
if vb ≤ 0 and d2 ≥ 0 and d6 ≤ 0:                   p = a + (d2/(d2 − d6)) ac   (edge ac)
va = d3 d6 − d5 d4
if va ≤ 0 and d4 − d3 ≥ 0 and d5 − d6 ≥ 0:
    p = b + ((d4 − d3)/((d4 − d3) + (d5 − d6))) (c − b)                        (edge bc)
otherwise:  v = vb/(va + vb + vc),  w = vc/(va + vb + vc),  p = a + v ab + w ac   (face)
```

The query returns p, the squared distance |x − p|², and the feature (a vertex, an edge or
the face), which selects the contact normal.

## Reference values

The triangle a = (0, 0, 0), b = (1, 0, 0), c = (0, 1, 0), whose face normal is (0, 0, 1):

| x | Feature | p | Squared distance |
|---|---|---|---|
| (0.25, 0.25, 1) | face | (0.25, 0.25, 0) | 1 |
| (−1, −1, 0) | vertex a | (0, 0, 0) | 2 |
| (2, −0.5, 0) | vertex b | (1, 0, 0) | 1.25 |
| (−0.5, 2, 0) | vertex c | (0, 1, 0) | 1.25 |
| (0.5, −1, 0.5) | edge ab | (0.5, 0, 0) | 1.25 |
| (1, 1, 0) | edge bc | (0.5, 0.5, 0) | 0.5 |
| (−0.5, 0.5, 0) | edge ac | (0, 0.5, 0) | 0.25 |

This triangle is symmetric and its edge points are midpoints, so a swapped t ↔ 1 − t or
v ↔ w passes it. The scalene triangle a = (0, 0, 1), b = (4, 0, 0), c = (1, 3, 2), with the
face normal (3, −5, 12)/√178 and no edge points at midpoints, catches those:

| x | Feature | p | Squared distance |
|---|---|---|---|
| (2, 1, 1) | face | (1.98314606741573, 1.02808988764045, 0.932584269662921) | 0.00561797752808988 |
| (−1, 0, 1) | vertex a | (0, 0, 1) | 1 |
| (5, −1, 0) | vertex b | (4, 0, 0) | 2 |
| (1, 3, 3) | vertex c | (1, 3, 2) | 1 |
| (3, 0, 0) | edge ab | (3.05882352941176, 0, 0.235294117647059) | 0.0588235294117647 |
| (3, 1, 1) | edge bc | (2.90909090909091, 1.09090909090909, 0.727272727272727) | 0.0909090909090909 |
| (0, 1, 1) | edge ac | (0.272727272727273, 0.818181818181818, 1.27272727272727) | 0.181818181818182 |

Exactly: the face point is (353, 183, 166)/178 at the squared distance 1/178, and the edge
points are (52, 0, 4)/17 at 1/17, (32, 12, 8)/11 at 1/11 and (3, 9, 14)/11 at 2/11.

The values come from `tools/refcalc/fs_004_theory_m1.py`, which runs the region test above
against an enumeration of the face, the three edges and the three vertices, on these cases
and on 20 000 random triangles and points.

## Pitfalls

- **Binary STL files that start with `solid`:** decide by the file size.
- **−0.0 and +0.0** are different bit patterns; normalise before welding.
- **Weld on the f32 values,** before the unit conversion to f64.
- **Degenerate triangles** give NaN normals; remove them before computing normals.
- **The pruning test is "greater than", not "greater than or equal", and the boxes are
  enlarged by η:** otherwise a tie, or a triangle a rounding error outside its box, can be
  missed, and the BVH and brute force disagree.
- **Non-manifold and inconsistently oriented edges are errors,** not counts in the report.
- **Open boundaries:** a closest feature on the boundary of a tool surface means no contact.
- **A query near an edge** must use the edge's pseudo-normal, not the face normal of
  whichever triangle won.

## References

- Ericson, C. (2005). *Real-Time Collision Detection*. Morgan Kaufmann. Section 5.1.5,
  closest point on a triangle; chapter 6, bounding-volume hierarchies.
- Bærentzen, J.A. & Aanæs, H. (2005). Signed distance computation using the angle weighted
  pseudonormal. *IEEE Trans. Vis. Comput. Graph.* 11:243–253.
- Thürmer, G. & Wüthrich, C.A. (1998). Computing vertex normals from polygonal facets.
  *J. Graph. Tools* 3(1):43–46.
