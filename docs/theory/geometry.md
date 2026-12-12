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
3. Number the welded vertices in order of first appearance in the file (triangle order, then
   corner order), so the numbering does not depend on the sort.
4. Remove degenerate triangles: two corners welded into one vertex, or zero area after
   conversion to f64. Triangles keep their file order, and are numbered after the removal.
5. Build the edge list by sorting the triangles' undirected edges, again with no hash order.

No welding within a tolerance is done in M1. The import report counts what welding leaves
behind:

- triangles, vertices, and removed degenerate triangles;
- boundary edges (used by one triangle);
- non-manifold edges (used by three or more);
- inconsistently oriented edges (two triangles that run along the edge in the same
  direction).

A file that needed tolerance welding shows up as many boundary edges.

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
  triangle's angle at that vertex.

**The contact normal** of a closest point p is the normal of the feature p lies on: the face
normal in a triangle's interior, otherwise the pseudo-normal of the edge or vertex. With these
normals, the sign of (x − p) · n tells the side of the surface correctly also at edges and
vertices (Bærentzen and Aanæs 2005).

**Orientation:** a tool's contact side is the side its normals point to. The project can flip
a tool; that is the user's explicit choice (CLAUDE.md, "No hidden conventions"). Automatic
orientation toward the blank comes later (R-GEO-08). The contact normal then points from the
tool toward the blank (ADR-0005).

## Bounding-volume hierarchy

A binary tree of axis-aligned boxes (AABBs) over the triangles, built once per tool. Tools
only translate, so the tree is built in the tool's own frame, and a query moves the point
instead of the tree ([explicit.md](explicit.md#contact-in-m1)).

**Build,** top down, deterministic:

- A node's box is the union of its triangles' boxes.
- Split a node along the longest axis of its triangles' centroid box: sort its triangles by
  the centroid coordinate on that axis, ties broken by triangle index, and give the first
  ⌊n/2⌋ to the left child and the rest to the right.
- A leaf holds at most 4 triangles.
- Store the nodes in a flat array in depth-first order, with child indices, not pointers.

**Closest-point query** for a point x within a radius r (r may be infinite):

- Start with the best squared distance d² = r².
- Visit nodes depth first, the nearer child first, by the squared distance from x to the
  child's box: Σ over the axes of max(lo − x, 0, x − hi)².
- Skip a box whose squared distance is greater than d². A box at exactly d² is still visited,
  so that the tie rule below sees every candidate.
- In a leaf, compute the closest point on each triangle (below). Keep the result with the
  smaller squared distance; on an exact tie, keep the lower triangle index.

**Brute force gives the same answer.** The same closest-point function over all triangles,
with the same tie rule, returns the same triangle, point and distance bit for bit; FS-107's
acceptance test checks that.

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
| (0.5, −1, 0.5) | edge ab | (0.5, 0, 0) | 1.25 |
| (1, 1, 0) | edge bc | (0.5, 0.5, 0) | 0.5 |
| (−0.5, 0.5, 0) | edge ac | (0, 0.5, 0) | 0.25 |

## Pitfalls

- **Binary STL files that start with `solid`:** decide by the file size.
- **−0.0 and +0.0** are different bit patterns; normalise before welding.
- **Weld on the f32 values,** before the unit conversion to f64.
- **Degenerate triangles** give NaN normals; remove them before computing normals.
- **The pruning test is "greater than", not "greater than or equal":** otherwise a tie can
  be missed and the BVH and brute force disagree.
- **A query near an edge** must use the edge's pseudo-normal, not the face normal of
  whichever triangle won.

## References

- Ericson, C. (2005). *Real-Time Collision Detection*. Morgan Kaufmann. Section 5.1.5,
  closest point on a triangle; chapter 6, bounding-volume hierarchies.
- Bærentzen, J.A. & Aanæs, H. (2005). Signed distance computation using the angle weighted
  pseudonormal. *IEEE Trans. Vis. Comput. Graph.* 11:243–253.
- Thürmer, G. & Wüthrich, C.A. (1998). Computing vertex normals from polygonal facets.
  *J. Graph. Tools* 3(1):43–46.
