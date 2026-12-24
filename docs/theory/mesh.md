# Blank mesh

Structured all-quad meshes of simple blanks, and the quality metrics that every blank mesh
reports.

| Sections | Complete for | Tasks |
|---|---|---|
| [Conventions](#conventions) to [Pitfalls](#pitfalls) | M1 | FS-103 |
| Outlines with holes (constrained Delaunay, pairing into quads), the adaptive quadtree with hanging nodes, state transfer | M2, written before FS-241 starts | FS-241 to FS-244 |

## Conventions

- The blank lies in a plane with a unit normal; in M1 the plane z = z0 with normal +Z.
- Element nodes are numbered counterclockwise about the normal (right-hand rule), so the shell
  frame's ê3 starts along it ([shell.md](shell.md#corotational-frame); ADR-0005).
- Node and element numbers follow the rules below exactly; tests rely on them, and
  determinism needs them.
- **Coordinates are computed from indices,** for example x0 + W·(i/nx), never by adding up
  increments. With i/nx computed first, i = nx gives the factor 1 exactly, so the last node
  is exactly x0 + W.
- **Rounding:** `round` is round-half-away-from-zero, as Rust's `f64::round`.

## Rectangle

Inputs: the corner (x0, y0), the sizes W, H > 0 and the target element size h > 0.

```text
nx = max(1, round(W/h)),    ny = max(1, round(H/h))
node (i, j):     i = 0..nx, j = 0..ny,   position (x0 + W·(i/nx), y0 + H·(j/ny)),   id = j (nx + 1) + i
element (i, j):  i = 0..nx−1, j = 0..ny−1,   id = j nx + i,
                 nodes [ (i, j), (i+1, j), (i+1, j+1), (i, j+1) ]
```

## Circle

An O-grid: a square in the middle and four blocks between the square and the circle.

Inputs: the centre c, the radius R and the target size h. Let s = R/2, the half-side of the
inner square, and

```text
N = max(2, round((2s + πR/2) / (2h)))     elements along each side of the square and each quarter arc
M = max(1, round((R − s) / h))           elements across each outer block
```

N makes the mean of the square's side and the quarter arc about N h, so the elements' size
varies between the square and the rim around h.

**Inner square:** (N + 1)² nodes at c + (−s + 2s·(i/N), −s + 2s·(j/N)), numbered and connected as
the rectangle with nx = ny = N.

**Rings.** The outer nodes lie on M rings, m = 1..M, of 4N nodes each. Ring position
p = 0..4N−1 runs counterclockwise from the ray through the square's corner at −45°. For
p = bN + k, with block b = 0 (east), 1 (north), 2 (west), 3 (south) and k = 0..N−1:

```text
square point Sp:   the k-th node along side b of the square, counterclockwise:
                   b = 0: (i, j) = (N, k)        b = 1: (i, j) = (N − k, N)
                   b = 2: (i, j) = (0, N − k)    b = 3: (i, j) = (k, 0)
circle point Cp:   c + R (cos φp, sin φp),    φp = −π/4 + p π/(2N)
ring node (m, p):  position (1 − m/M) Sp + (m/M) Cp,    id = (N + 1)² + (m − 1) 4N + p
```

Ring 0 is the square's boundary: node (0, p) is the square node Sp. The block boundaries are
the straight rays through the square's corners, and the outer ring lies on the circle to
round-off: for m = M the position is exactly Cp.

**Outer elements:** for m = 0..M−1 and p = 0..4N−1, the element with
id = N² + m 4N + p has the nodes [(m, p), (m + 1, p), (m + 1, p + 1), (m, p + 1)], with p + 1
taken modulo 4N. The order runs outward, then counterclockwise, so the element is
counterclockwise about +Z.

**Counts:** (N + 1)² + 4NM nodes and N² + 4NM elements. The mesh is a polygon inscribed in
the circle, so its area is exactly 2N R² sin(π/(2N)), slightly less than πR².

## Quality metrics

For an element with corners x1..x4 (cyclic), edges eI = xI+1 − xI, and the blank normal n:

- **Corner angle** θI: the angle between eI and −eI−1, in degrees.
- **Corner Jacobian** JI = (eI × (−eI−1)) · n. The element is **valid** when all four are
  positive. The **Jacobian ratio** is min JI / max |JI|; it is 1 for a valid
  parallelogram. For a valid element it equals min JI / max JI, and an invalid element gives
  0 or less, or NaN, so that it shows in the report: a clockwise element gives −1, where
  min JI / max JI would give 1.
- **Aspect ratio:** max |eI| / min |eI|.
- **Size:** the mean edge length, reported relative to the target h.
- **Warpage,** for curved meshes later: the larger of the angles between the normals of the
  triangle pairs (x1, x2, x3), (x1, x3, x4) and (x1, x2, x4), (x2, x3, x4). It is zero for a
  planar blank of valid elements. A planar element with a reflex corner gives 180°: one of
  its triangle pairs folds over.

The **quality report** (R-MESH-01) gives, for each metric, its minimum and maximum over the
mesh with the element where each occurs (the lowest id on ties), and the number of invalid
elements. A metric that is NaN, as the Jacobian ratio 0/0 of an element collapsed onto a
line is, counts as the worst value: both extremes then name the lowest element with a NaN.

## Reference values

Rectangle: every element has angles of 90°, Jacobian ratio 1 and aspect ratio
max(W/nx, H/ny) / min(W/nx, H/ny).

Circle, from `tools/refcalc/fs_004_theory_m1.py` (an independent implementation of the
construction above). It checks the counts against the distinct node positions and Euler's
formula, every corner Jacobian for a positive sign, and the area against the inscribed
polygon:

| R, h (mm) | N, M | Nodes | Elements | Area / (π R²) |
|---|---|---|---|---|
| 50, 2 | 32, 13 | 2753 | 2688 | 0.9995984531 |
| 100, 2 | 64, 25 | 10625 | 10496 | 0.9998996042 |
| 25, 5 | 6, 3 | 121 | 108 | 0.9886159295 |

| R, h (mm) | Min angle | Max angle | Max aspect ratio | Min Jacobian ratio | Size / h |
|---|---|---|---|---|---|
| 50, 2 | 49.71263779° | 135° | 2.178513877 | 0.7953529948 | 0.6855896235 to 1.085296192 |
| 100, 2 | 47.50007134° | 135° | 2.094882622 | 0.8836971205 | 0.6901993424 to 1.109006483 |
| 25, 5 | 61.38618832° | 135° | 2.673865774 | 0.4616710402 | 0.7326661697 to 1.019082674 |

R 50, h 2 and R 25, h 5 are deliberate ties: (R − s)/h is 12.5 and 2.5, which round half away
from zero to M = 13 and 3. Rounding half to even, as Python's `round` does, gives 12 and 2,
and different meshes.

The maximum angle, 135°, sits at the square's corners and is the same for every R and h. The
minimum angle falls slowly toward 45° as R/h grows.

## Pitfalls

- **Duplicated nodes** on the block boundaries: the ring numbering shares them; the counts
  above catch a mistake.
- **Orientation:** a clockwise block gives negative corner Jacobians; check the signs, not
  only the area.
- **N and M** use `round`, half away from zero: not `ceil`, and not rounding half to even.
  A different rule changes every count; the tie cases above catch it.
- **Coordinates from indices,** not accumulated, so the rim lies on the circle to round-off.

## References

No literature is needed for these constructions. Transfinite interpolation in general is
due to Gordon, W.J. & Hall, C.A. (1973). Construction of curvilinear co-ordinate systems
and applications to mesh generation. *Int. J. Numer. Methods Eng.* 7:461–477.
