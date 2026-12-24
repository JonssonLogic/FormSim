"""FS-112 reference values (verifier): penalty contact of the blank nodes against rigid tools.

Task: FS-112, "Contact v0: penalty contact of the blank nodes against rigid tools". Computed
from the task and the theory chapters only; the implementation under crates/, the task's
branch and its pull request were not read.

Theory:
- docs/theory/explicit.md, "Contact in M1": for each node and tool, (1) the closest point of
  the node minus the tool's translation, within the radius t0, with the normal of its feature;
  (2) no contact on an open boundary; (3) a crossing where (x - p)·n < 0; (4) the gap
  g = (x - p)·n - t0/2; (5) the force -k g n for g < 0 with k = 0.1 m/Δt², Δt the step that
  follows, several tools added in tool order. Also "Why 0.1 m/Δt²", the initial penetration
  (an infinite radius; g < -0.01 t0 against a feature not on an open boundary) and
  determinism; "Reference values" (k and the force of a gap of -0.001 mm) and "Pitfalls".
- docs/theory/geometry.md, "Normals" (face normals, the edge pseudo-normal, the
  angle-weighted vertex pseudo-normal with θ = atan2(|e1 × e2|, e1·e2), the contact normal of
  a feature, open boundaries); "Bounding-volume hierarchy" (a triangle at squared distance
  <= r² is a candidate; the smallest squared distance wins, an exact tie goes to the lowest
  triangle index; brute force gives the same answer, so this script searches all triangles);
  "Closest point on a triangle" (the region test).
- ADR-0008: one-way penalty contact from the blank's nodes; in M1 flat triangles, t0/2, no
  damping and no friction.
- The task's pitfalls fix the f64 operations: k = 0.1 * mass / (dt_next * dt_next),
  g = d - t0/2, the force n * (-k * g), +0.0 where there is no force. The tool totals are
  formsim_core::par::ordered_sum_n over the nodes in node order, whose order FS-005's
  criterion 8 states: chunks of 1024 indices summed in order from +0.0, then the chunk sums
  in order from +0.0.

Papers:
- Ericson, C. (2005). Real-Time Collision Detection. Section 5.1.5: the closest point on a
  triangle, the region test that geometry.md prints.
- Bærentzen, J.A. & Aanæs, H. (2005). IEEE TVCG 11:243-253: with angle-weighted
  pseudo-normals, the sign of (x - p)·n tells the side at faces, edges and vertices.
- Thürmer, G. & Wüthrich, C.A. (1998). J. Graph. Tools 3(1):43-46: angle-weighted vertex
  normals, which do not depend on how the faces are split into triangles.
- Steele, G.L., Lea, D. & Flood, C.H. (2014). OOPSLA '14: SplitMix64, checked against the
  values of FS-005's criterion 13.

Units: mm, t, s, N (ADR-0005); k in N/mm, forces in N.

Every value is computed twice:
- "f64": a reference pass in IEEE binary64 (Python floats are binary64 with round to nearest),
  with the operations in the order the task's pitfalls give and a closest-point search over
  all triangles. This is what a Rust f64 implementation computes, up to the order of the
  additions in a dot product.
- "exact": a closed form for each configuration (the plane, the edge's bisector, the vertex's
  pseudo-normal) in 50-digit arithmetic (mpmath) or in rationals (fractions), from the
  decimal inputs.

Sections and the acceptance criteria they serve:
 1. AC #1: k in f64 and exactly; the force of a gap of -0.001 mm on a face at z = 0 and on
    geometry.md's scalene triangle; the tool's total.
 2. AC #2: no force at g > 0, at g = 0 and beyond the radius; why +0.0 must be written.
 3. AC #3: crossings, the lowest node and its first tool; the radius; d = 0.
 4. AC #4: the open boundary of a flat 2 x 2 grid against its interior edges and vertex.
 5. AC #5: the 90° edge's pseudo-normal and forces, against the face normals and |x - p|;
    the angle-weighted vertex pseudo-normal of a cube's corner.
 6. AC #6: a translated tool against translated nodes.
 7. AC #7: a node pinched between two parallel tools; the tool totals by the ordered sum.
 8. AC #8: the initial penetrations with an infinite radius.
 9. AC #9 needs no reference value (bit-identical results across thread counts); the ordered
    sum of 10 000 values against a plain sequential sum, and SplitMix64.
10. Checks of the theory chapter: the radius argument of step 1 (60° and 120°), the numbers
    of "Why 0.1 m/Δt²", and the task's note on how far the penalty gives way.

Run: python tools/refcalc/fs_112_penalty_contact.py
"""

import math
import struct
import sys
from fractions import Fraction

try:
    import mpmath as mp
except ImportError:
    sys.exit("fs_112_penalty_contact.py needs mpmath for its 50-digit checks: pip install mpmath")

mp.mp.dps = 50

CHECKED = []
FAILED = []


def check(ok, what):
    """Record a check; the script exits with status 1 at the end if one failed."""
    CHECKED.append(what)
    if not ok:
        FAILED.append(what)
        print(f"    CHECK FAILED: {what}")


def bits(x):
    """The binary64 bit pattern of x, as Rust's f64::to_bits gives it."""
    return f"0x{struct.unpack('<Q', struct.pack('<d', x))[0]:016X}"


def f16(x):
    return f"{float(x):.16g}"


def m20(x):
    return mp.nstr(mp.mpf(x), 20)


def vf(v):
    return "(" + ", ".join(f16(c) for c in v) + ")"


def vm(v):
    return "(" + ", ".join(m20(c) for c in v) + ")"


def frac_mp(fr):
    return mp.mpf(fr.numerator) / fr.denominator


# ---------------------------------------------------------------------------------------
# f64 vector arithmetic, left to right, as a Rust implementation writes it
# ---------------------------------------------------------------------------------------

ZERO = (0.0, 0.0, 0.0)


def add(a, b):
    return (a[0] + b[0], a[1] + b[1], a[2] + b[2])


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1], a[2] - b[2])


def scale(a, s):
    return (a[0] * s, a[1] * s, a[2] * s)


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def cross(a, b):
    return (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])


def norm(a):
    return math.sqrt(dot(a, a))


def unit(a):
    n = norm(a)
    return (a[0] / n, a[1] / n, a[2] / n)


def fvec(x):
    """Decimal strings to the nearest binary64 values, as a test writes its literals."""
    return tuple(float(c) for c in x)


def mvec(x):
    """Decimal strings (or ints, or floats taken exactly) to 50-digit values."""
    return [mp.mpf(c) for c in x]


def mdot(a, b):
    return sum(p * q for p, q in zip(a, b))


def msub(a, b):
    return [p - q for p, q in zip(a, b)]


# ---------------------------------------------------------------------------------------
# Geometry (geometry.md): the region test, normals, the open boundary, the search
# ---------------------------------------------------------------------------------------


def closest_on_triangle(x, a, b, c):
    """geometry.md, "Closest point on a triangle" (Ericson 2005, section 5.1.5), in f64.

    Returns the local feature, ("vertex", i), ("edge", (i, j)) or ("face", None), and p."""
    ab, ac, ap = sub(b, a), sub(c, a), sub(x, a)
    d1, d2 = dot(ab, ap), dot(ac, ap)
    if d1 <= 0 and d2 <= 0:
        return ("vertex", 0), a
    bp = sub(x, b)
    d3, d4 = dot(ab, bp), dot(ac, bp)
    if d3 >= 0 and d4 <= d3:
        return ("vertex", 1), b
    vc = d1 * d4 - d3 * d2
    if vc <= 0 and d1 >= 0 and d3 <= 0:
        return ("edge", (0, 1)), add(a, scale(ab, d1 / (d1 - d3)))
    cp = sub(x, c)
    d5, d6 = dot(ab, cp), dot(ac, cp)
    if d6 >= 0 and d5 <= d6:
        return ("vertex", 2), c
    vb = d5 * d2 - d1 * d6
    if vb <= 0 and d2 >= 0 and d6 <= 0:
        return ("edge", (0, 2)), add(a, scale(ac, d2 / (d2 - d6)))
    va = d3 * d6 - d5 * d4
    if va <= 0 and d4 - d3 >= 0 and d5 - d6 >= 0:
        return ("edge", (1, 2)), add(b, scale(sub(c, b), (d4 - d3) / ((d4 - d3) + (d5 - d6))))
    denom = va + vb + vc
    v, w = vb / denom, vc / denom
    return ("face", None), add(add(a, scale(ab, v)), scale(ac, w))


class ToolMesh:
    """A tool's triangle mesh in its own frame, with geometry.md's normals and open boundary."""

    def __init__(self, name, verts, tris):
        self.name = name
        self.v = [tuple(float(c) for c in p) for p in verts]
        self.t = [tuple(t) for t in tris]
        # geometry.md, "Normals": nf = (v1 - v0) x (v2 - v0) / |(v1 - v0) x (v2 - v0)|
        self.nf = [unit(cross(sub(self.v[j], self.v[i]), sub(self.v[k], self.v[i]))) for i, j, k in self.t]
        self.edge_tris = {}
        directed = set()
        for ti, (i, j, k) in enumerate(self.t):
            for a, b in ((i, j), (j, k), (k, i)):
                self.edge_tris.setdefault((min(a, b), max(a, b)), []).append(ti)
                assert (a, b) not in directed, f"{name}: edge {a}-{b} runs the same way twice"
                directed.add((a, b))
        assert all(len(ts) <= 2 for ts in self.edge_tris.values()), f"{name}: a non-manifold edge"
        # geometry.md, "Welding" and "Normals": a boundary edge is used by one triangle; a vertex
        # on one is on the boundary too
        self.boundary_edges = {e for e, ts in self.edge_tris.items() if len(ts) == 1}
        self.boundary_verts = {i for e in self.boundary_edges for i in e}

    def edge_normal(self, e):
        ts = self.edge_tris[e]
        if len(ts) == 1:
            return self.nf[ts[0]]  # geometry.md, "Normals": the face normal on a boundary edge
        return unit(add(self.nf[ts[0]], self.nf[ts[1]]))  # the normalised sum of the two face normals

    def vertex_normal(self, vi, weighted=True):
        """geometry.md, "Normals": the sum of the face normals weighted by the angles at vi."""
        total = ZERO
        for ti, tri in enumerate(self.t):
            if vi in tri:
                pos = tri.index(vi)
                e1 = sub(self.v[tri[(pos + 1) % 3]], self.v[vi])
                e2 = sub(self.v[tri[(pos + 2) % 3]], self.v[vi])
                # geometry.md: θ = atan2(|e1 × e2|, e1 · e2), not acos (Thürmer & Wüthrich 1998)
                theta = math.atan2(norm(cross(e1, e2)), dot(e1, e2)) if weighted else 1.0
                total = add(total, scale(self.nf[ti], theta))
        return unit(total)

    def global_feature(self, ti, local):
        kind, ident = local
        tri = self.t[ti]
        if kind == "vertex":
            return ("vertex", tri[ident])
        if kind == "edge":
            a, b = tri[ident[0]], tri[ident[1]]
            return ("edge", (min(a, b), max(a, b)))
        return ("face", ti)

    def closest(self, q, radius):
        """geometry.md, "Bounding-volume hierarchy": a candidate at squared distance <= r²; the
        smallest squared distance wins, an exact tie goes to the lowest triangle index. The
        search over all triangles gives the hierarchy's answer bit for bit (geometry.md)."""
        r2 = radius * radius
        best = None
        for ti, (i, j, k) in enumerate(self.t):
            local, p = closest_on_triangle(q, self.v[i], self.v[j], self.v[k])
            dq = sub(q, p)
            d2 = dot(dq, dq)
            if d2 <= r2 and (best is None or d2 < best[3]):
                best = (ti, self.global_feature(ti, local), p, d2)
        return best

    def on_boundary(self, feature):
        kind, ident = feature
        if kind == "edge":
            return ident in self.boundary_edges
        if kind == "vertex":
            return ident in self.boundary_verts
        return False

    def normal(self, ti, feature):
        """geometry.md, "Normals": the contact normal is the normal of the feature p lies on."""
        kind, ident = feature
        if kind == "face":
            return self.nf[ti]
        if kind == "edge":
            return self.edge_normal(ident)
        return self.vertex_normal(ident)


def plate(half=5.0, z=0.0, up=True):
    """An open flat 2 x 2 grid of squares at height z: 9 vertices (index i + 3j at
    (-half + half i, -half + half j, z)), 8 triangles, normal +z (up) or -z. Its interior
    vertex is 4 at (0, 0, z); its interior edges are the four from vertex 4 along the axes and
    the four diagonals of the squares (0-4, 1-5, 3-7, 4-8)."""
    verts = [(-half + half * i, -half + half * j, z) for j in range(3) for i in range(3)]
    tris = []
    for j in range(2):
        for i in range(2):
            a, b, c, d = i + 3 * j, i + 1 + 3 * j, i + 1 + 3 * (j + 1), i + 3 * (j + 1)
            tris += [(a, b, c), (a, c, d)] if up else [(a, c, b), (a, d, c)]
    return ToolMesh(f"flat 2 x 2 grid at z = {z}, normal {'+z' if up else '-z'}", verts, tris)


def right_angle_edge():
    """An open surface with a convex 90° edge along y: the top face z = 0 for x in [-5, 0]
    (normal +z, triangles 0 and 1) and the side face x = 0 for z in [-5, 0] (normal +x,
    triangles 2 and 3). The edge 1-2 from (0, -5, 0) to (0, 5, 0) is shared by triangles 0 and
    3."""
    verts = [(-5, -5, 0), (0, -5, 0), (0, 5, 0), (-5, 5, 0), (0, -5, -5), (0, 5, -5)]
    tris = [(0, 1, 2), (0, 2, 3), (1, 4, 5), (1, 5, 2)]
    return ToolMesh("90° edge", verts, tris)


def cube(center=(0.0, 0.0, 0.0), half=1.0, flip_top=False):
    """A closed cube with outward normals, 12 triangles. flip_top splits the top face along the
    other diagonal, so that the corner (+1, +1, +1) has one triangle of the top face and two of
    each other face."""
    cx, cy, cz = center
    signs = [(-1, -1, -1), (1, -1, -1), (1, 1, -1), (-1, 1, -1), (-1, -1, 1), (1, -1, 1), (1, 1, 1), (-1, 1, 1)]
    verts = [(cx + sx * half, cy + sy * half, cz + sz * half) for sx, sy, sz in signs]
    top = [(4, 5, 7), (5, 6, 7)] if flip_top else [(4, 5, 6), (4, 6, 7)]
    tris = [(0, 3, 2), (0, 2, 1)] + top + [(0, 1, 5), (0, 5, 4), (3, 7, 6), (3, 6, 2), (0, 4, 7), (0, 7, 3),
                                           (1, 2, 6), (1, 6, 5)]
    mesh = ToolMesh(f"cube centred at {center}, half side {half}", verts, tris)
    assert not mesh.boundary_edges, "the cube must be closed"
    return mesh


# ---------------------------------------------------------------------------------------
# The contact pass (explicit.md, "Contact in M1") and the initial check, in f64
# ---------------------------------------------------------------------------------------


class Contact:
    """One node against one tool: explicit.md, "Contact in M1", steps 1 to 5."""

    def __init__(self, status, feature=None, p=None, n=None, d=None, g=None, k=None, force=ZERO):
        self.status, self.feature, self.p, self.n = status, feature, p, n
        self.d, self.g, self.k, self.force = d, g, k, force


def contact(x, m, t0, dt, mesh, translation, radius):
    q = sub(x, translation)  # step 1: the node in the tool's own frame (task: never move the tree)
    hit = mesh.closest(q, radius)
    if hit is None:
        return Contact("beyond the radius")
    ti, feature, p, _ = hit
    if mesh.on_boundary(feature):  # step 2: a feature on the open boundary means no contact
        return Contact("open boundary", feature, p)
    n = mesh.normal(ti, feature)
    d = dot(sub(q, p), n)  # the task: d = (q - p)·n, not |q - p|
    if d < 0:  # step 3: the mid-surface has crossed the tool surface
        return Contact("crossing", feature, p, n, d)
    g = d - t0 / 2  # step 4, the task: g = d - t0/2
    if g < 0:  # step 5: f = -k g n with k = 0.1 m/Δt²
        k = 0.1 * m / (dt * dt)  # the task: 0.1 * mass / (dt_next * dt_next)
        return Contact("force", feature, p, n, d, g, k, scale(n, -k * g))  # the task: n * (-k * g)
    return Contact("no force", feature, p, n, d, g)


def ordered_sum(values):
    """formsim_core::par::ordered_sum, in the order of FS-005's criterion 8: chunks of 1024
    indices summed in order from +0.0, then the chunk sums in order from +0.0."""
    total = 0.0
    for start in range(0, len(values), 1024):
        chunk = 0.0
        for v in values[start:start + 1024]:
            chunk += v
        total += chunk
    return total


def ordered_sum_vec(vectors):
    return tuple(ordered_sum([v[c] for v in vectors]) for c in range(3))


class Pass:
    def __init__(self, rows, error=None, node_totals=None, tool_totals=None):
        self.rows, self.error, self.node_totals, self.tool_totals = rows, error, node_totals, tool_totals


def contact_pass(nodes, masses, t0, dt, tools):
    """explicit.md, "Contact in M1", every node against every tool (tools: (mesh, translation)).

    The error is the lowest crossing node and its first crossing tool in tool order (the
    task's interface). Otherwise each node's total adds its tools in tool order from +0.0, and
    each tool's total is the ordered sum over the nodes in node order (explicit.md,
    "Determinism"; the task's pitfalls)."""
    rows = [[contact(x, m, t0, dt, mesh, s, t0) for mesh, s in tools] for x, m in zip(nodes, masses)]
    for a, row in enumerate(rows):
        for t, c in enumerate(row):
            if c.status == "crossing":
                return Pass(rows, error=(a, t, c.d))
    node_totals = []
    for row in rows:
        total = ZERO
        for c in row:
            total = add(total, c.force)
        node_totals.append(total)
    tool_totals = [ordered_sum_vec([row[t].force for row in rows]) for t in range(len(tools))]
    return Pass(rows, node_totals=node_totals, tool_totals=tool_totals)


def initial_penetrations(nodes, t0, tools):
    """explicit.md, "Contact in M1", "Initial penetration": an infinite radius; a node with
    g < -0.01 t0 against a feature not on an open boundary is listed, in node order, then tool
    order. A node that is not finite is skipped (the task's pitfalls)."""
    out = []
    for a, x in enumerate(nodes):
        if not all(math.isfinite(c) for c in x):
            continue
        for t, (mesh, s) in enumerate(tools):
            q = sub(x, s)
            hit = mesh.closest(q, math.inf)
            if hit is None:
                continue
            ti, feature, p, _ = hit
            if mesh.on_boundary(feature):
                continue
            g = dot(sub(q, p), mesh.normal(ti, feature)) - t0 / 2
            if g < -0.01 * t0:
                out.append((a, t, g))
    return out


# ---------------------------------------------------------------------------------------
# The exact side: closed forms in 50 digits
# ---------------------------------------------------------------------------------------

M, DT, T0 = "1e-8", "3e-7", "1"  # t, s, mm: AC #1 and explicit.md, "Reference values"
SQ2 = mp.sqrt(2)
SQ3 = mp.sqrt(3)
N_EDGE = [1 / SQ2, mp.mpf(0), 1 / SQ2]  # the bisector of (0, 0, 1) and (1, 0, 0)
N_CORNER = [1 / SQ3, 1 / SQ3, 1 / SQ3]  # the cube corner's pseudo-normal


def m_force(d, n, m=M, dt=DT, t0=T0):
    """explicit.md, steps 4 and 5, in 50 digits: g = d - t0/2; f = -k g n for g < 0."""
    k = mp.mpf("0.1") * mp.mpf(m) / mp.mpf(dt) ** 2
    g = d - mp.mpf(t0) / 2
    f = [-k * g * c for c in n] if g < 0 else [mp.mpf(0)] * 3
    return g, k, f


def rel_vec(fv, ev):
    """The largest component deviation of an f64 vector from an exact one, over |exact|."""
    ne = mp.sqrt(mdot(ev, ev))
    if ne == 0:
        return mp.mpf(0) if all(c == 0 for c in fv) else mp.inf
    return max(abs(mp.mpf(a) - b) for a, b in zip(fv, ev)) / ne


def is_plus_zero(v):
    return all(bits(c) == bits(0.0) for c in v)


def error_str(error):
    if error is None:
        return "no error"
    return f"Crossing {{ node: {error[0]}, tool: {error[1]} }} with (x - p)·n = {f16(error[2])} mm"


def show(label, c):
    """Print one node-tool result of the f64 pass."""
    if c.status in ("beyond the radius",):
        print(f"    {label}: {c.status}: no candidate, force {vf(c.force)}")
    elif c.status == "open boundary":
        print(f"    {label}: closest feature {c.feature} on the open boundary: no contact, force {vf(c.force)}")
    elif c.status == "crossing":
        print(f"    {label}: {c.feature}, (x - p)·n = {f16(c.d)} mm < 0: Crossing")
    else:
        print(f"    {label}: {c.feature}, n = {vf(c.n)}, d = {f16(c.d)} mm, g = {f16(c.g)} mm, force {vf(c.force)} N")


# ---------------------------------------------------------------------------------------
# 1. AC #1
# ---------------------------------------------------------------------------------------


def section_1():
    print("\n== 1. AC #1: k = 0.1 m/Δt² and the force of a gap of -0.001 mm (explicit.md, step 5)")
    m, dt, t0 = float(M), float(DT), float(T0)
    print(f"  inputs: m = {M} t, Δt = {DT} s (the step that follows), t0 = {T0} mm")
    k = 0.1 * m / (dt * dt)  # explicit.md step 5, in the task's order of operations
    k_dec = Fraction("0.1") * Fraction(M) / Fraction(DT) ** 2  # the decimal inputs, exactly
    k_bin = Fraction(0.1) * Fraction(m) / (Fraction(dt) * Fraction(dt))  # the f64 inputs, exactly
    print(f"  k (f64) = {f16(k)} N/mm, bits {bits(k)}")
    print(f"  k exact from the decimal inputs = {k_dec} = {m20(frac_mp(k_dec))} N/mm")
    print(f"  k exact from the f64 inputs     = {m20(frac_mp(k_bin))} N/mm")
    check(k_dec == Fraction(100000, 9), "AC #1: k = 1e5/9 N/mm exactly from the decimal inputs")
    dev = abs(Fraction(k) - k_dec) / k_dec
    print(f"  k (f64) against 1e5/9: {float(dev):.2e} relative")
    check(dev < 3e-16, "AC #1: k (f64) within 3e-16 of 1e5/9")
    ratio = k * dt * dt / m  # explicit.md, "Why 0.1 m/Δt²": the spring adds kΔt²/m = 0.1 to ω²Δt²
    print(f"  k Δt²/m (f64) = {f16(ratio)} (explicit.md: 0.1)")
    check(abs(ratio - 0.1) <= 2e-17, "AC #1: k Δt²/m = 0.1 to rounding")

    print("  a) the face z = 0 of the flat 2 x 2 grid (normal +z); node (1, 2, 0.499), inside triangle 7")
    tool = plate()
    x = ("1", "2", "0.499")
    res = contact_pass([fvec(x)], [m], t0, dt, [(tool, ZERO)])
    c = res.rows[0][0]
    show("f64 pass", c)
    g_ex, _, f_ex = m_force(mvec(x)[2], [0, 0, 1])  # the plane: d = z
    print(f"    exact: g = {m20(g_ex)} mm, force (0, 0, {m20(f_ex[2])}) N = 100/9 N along n")
    print(f"    f64 g = {f16(c.g)} mm (bits {bits(c.g)}): 0.499 has no exact binary64 value")
    print(f"    f64 force z = {f16(c.force[2])} N, bits {bits(c.force[2])}")
    dev = rel_vec(c.force, f_ex)
    print(f"    f64 force against exact: {float(dev):.2e} relative (AC #1: within 1e-13)")
    check(c.feature == ("face", 7), "AC #1 a: the feature is the face of triangle 7")
    check(dev <= 1e-13, "AC #1 a: the force within 1e-13 relative of 100/9 N n")
    check(c.force[0] == 0.0 and c.force[1] == 0.0 and is_plus_zero(c.force[:2]), "AC #1 a: x and y are +0.0")
    tt = res.tool_totals[0]
    print(f"    the tool's total (ordered sum over the one node from +0.0) = {vf(tt)} N, the same bits")
    check([bits(a) for a in tt] == [bits(a) for a in c.force], "AC #1 a: the tool total equals the node force, bit for bit")
    check([bits(a) for a in res.node_totals[0]] == [bits(a) for a in c.force], "AC #1 a: the node total equals the force")

    print("  b) geometry.md's scalene triangle a = (0,0,1), b = (4,0,0), c = (1,3,2), n = (3,-5,12)/√178;")
    print("     node = centroid (5/3, 1, 1) + 0.499 n, rounded to binary64")
    tri = ToolMesh("scalene triangle", [(0, 0, 1), (4, 0, 0), (1, 3, 2)], [(0, 1, 2)])
    n_ex = [mp.mpf(3) / mp.sqrt(178), mp.mpf(-5) / mp.sqrt(178), mp.mpf(12) / mp.sqrt(178)]
    cen = [mp.mpf(5) / 3, mp.mpf(1), mp.mpf(1)]
    x_ex = [cc + mp.mpf("0.499") * nn for cc, nn in zip(cen, n_ex)]
    xb = tuple(float(v) for v in x_ex)
    res = contact_pass([xb], [m], t0, dt, [(tri, ZERO)])
    c = res.rows[0][0]
    show("f64 pass", c)
    _, _, f_nom = m_force(mp.mpf("0.499"), n_ex)
    d_rounded = mdot(msub([mp.mpf(v) for v in xb], [0, 0, 1]), n_ex)  # the plane through a, exactly
    _, _, f_rounded = m_force(d_rounded, n_ex)
    print(f"    exact, unrounded node: force {vm(f_nom)} N, |f| = 100/9 = {m20(mp.mpf(100) / 9)} N")
    print(f"    exact, the rounded node: d = {m20(d_rounded)} mm, force {vm(f_rounded)} N")
    dev_in = rel_vec(f_rounded, f_nom)
    dev_ar = rel_vec(c.force, f_rounded)
    dev_all = rel_vec(c.force, f_nom)
    print(f"    rounding the node moves the force by {float(dev_in):.2e} and the f64 arithmetic by {float(dev_ar):.2e};")
    print(f"    here the two happen to cancel, to {float(dev_all):.2e} relative. |g| = 0.001 t0 is about 1/500 of d,")
    print("    so the cancellation in d - t0/2 turns rounding errors of 1e-17 to 1e-16 mm into 1e-14 to 1e-13 in g")
    check(c.feature == ("face", 0), "AC #1 b: the feature is the face")
    check(dev_all <= 1e-12, "AC #1 b: the tilted face's force within 1e-12 relative")
    nrm = norm(c.n)
    check(abs(nrm - 1) <= 4.5e-16, "AC #1 b: n has unit length to rounding")


# ---------------------------------------------------------------------------------------
# 2. AC #2
# ---------------------------------------------------------------------------------------


def section_2():
    print("\n== 2. AC #2: no force at g > 0, at g = 0 and beyond the radius t0 (explicit.md, steps 1 and 5)")
    m, dt, t0 = float(M), float(DT), float(T0)
    tool = plate()
    cases = [
        ("g > 0: node (1, 2, 0.501)", ("1", "2", "0.501"), "no force", "0.001"),
        ("g = 0: node (1, 2, 0.5)", ("1", "2", "0.5"), "no force", "0"),
        ("distance t0 exactly: node (1, 2, 1); a candidate (|x - p|² = r²), g = t0/2", ("1", "2", "1"), "no force", "0.5"),
        ("farther than t0: node (1, 2, 1.5)", ("1", "2", "1.5"), "beyond the radius", None),
        ("farther than t0 by one ulp: node (1, 2, 1.0000000000000002)", ("1", "2", "1.0000000000000002"),
         "beyond the radius", None),
    ]
    nodes = [fvec(x) for _, x, _, _ in cases]
    res = contact_pass(nodes, [m] * len(nodes), t0, dt, [(tool, ZERO)])
    for (label, x, status, g_dec), row in zip(cases, res.rows):
        c = row[0]
        show(label, c)
        check(c.status == status, f"AC #2: {label}: {status}")
        check(is_plus_zero(c.force), f"AC #2: {label}: the force is +0.0 in every component")
        if g_dec is not None:
            check(abs(c.g - float(g_dec)) <= 1e-15, f"AC #2: {label}: g = {g_dec} mm to rounding")
    check(is_plus_zero(res.tool_totals[0]), "AC #2: the tool total is +0.0")
    check(all(is_plus_zero(v) for v in res.node_totals), "AC #2: every node total is +0.0")
    print(f"    the tool total: {vf(res.tool_totals[0])} N; every node total +0.0 (bits {bits(0.0)})")
    k = 0.1 * m / (dt * dt)
    wrong = scale((0.0, 0.0, 1.0), -k * 0.0)
    print(f"  why +0.0 is written: n * (-k * g) at g = +0.0 gives {vf(wrong)}, bits {bits(wrong[2])} (-0.0),")
    print("  which compares equal to +0.0 with == but not bit for bit")
    check(bits(wrong[2]) == "0x8000000000000000", "AC #2: the formula at g = 0 would give -0.0")


# ---------------------------------------------------------------------------------------
# 3. AC #3
# ---------------------------------------------------------------------------------------


def section_3():
    print("\n== 3. AC #3: Crossing where (x - p)·n < 0 within the radius (explicit.md, step 3)")
    m, dt, t0 = float(M), float(DT), float(T0)
    lower = plate()  # tool 0: normal +z at z = 0
    print("  a) one tool, the flat grid at z = 0 (normal +z); nodes in node order:")
    cases = [
        ("node 0 (1, 2, 0.499)", ("1", "2", "0.499"), "force", None),
        ("node 1 (2, 1, -0.1)", ("2", "1", "-0.1"), "crossing", "-0.1"),
        ("node 2 (-1, -2, -0.3)", ("-1", "-2", "-0.3"), "crossing", "-0.3"),
        ("node 3 (5.3, 2.5, -0.2), beside the boundary edge 5-8", ("5.3", "2.5", "-0.2"), "open boundary", None),
        ("node 4 (0.5, 0.25, -1.5), behind and farther than t0", ("0.5", "0.25", "-1.5"), "beyond the radius", None),
    ]
    nodes = [fvec(x) for _, x, _, _ in cases]
    res = contact_pass(nodes, [m] * len(nodes), t0, dt, [(lower, ZERO)])
    for (label, x, status, d_dec), node, row in zip(cases, nodes, res.rows):
        show(label, row[0])
        check(row[0].status == status, f"AC #3 a: {label}: {status}")
        if d_dec is not None:
            check(row[0].d == float(d_dec), f"AC #3 a: {label}: (x - p)·n = {d_dec}")
        if status == "open boundary":
            ti = lower.closest(node, t0)[0]
            d_would = dot(sub(node, row[0].p), lower.normal(ti, row[0].feature))
            print(f"      (x - p)·n = {f16(d_would)} mm < 0 there, but step 2 comes before step 3: no Crossing")
            check(d_would < 0, f"AC #3 a: {label}: behind the surface's plane, yet no crossing")
    print(f"    the pass returns {error_str(res.error)}")
    check(res.error == (1, 0, -0.1), "AC #3 a: the error names node 1 and tool 0")

    print("  b) the radius: a node exactly t0 behind the face is a candidate (geometry.md: |x - p|² <= r²)")
    for label, x, status in [("node (1, 2, -1)", ("1", "2", "-1"), "crossing"),
                             ("node (1, 2, -1.0000000000000002)", ("1", "2", "-1.0000000000000002"), "beyond the radius")]:
        c = contact(fvec(x), m, t0, dt, lower, ZERO, t0)
        show(label, c)
        check(c.status == status, f"AC #3 b: {label}: {status}")

    print("  c) d = 0, a node on the tool surface: not a crossing (step 3 is strict), g = -t0/2")
    c = contact(fvec(("1", "2", "0")), m, t0, dt, lower, ZERO, t0)
    show("node (1, 2, 0)", c)
    _, _, f_ex = m_force(mp.mpf(0), [0, 0, 1])
    print(f"    exact: force (0, 0, {m20(f_ex[2])}) N = k t0/2")
    check(c.status == "force" and rel_vec(c.force, f_ex) <= 1e-15, "AC #3 c: d = 0 gives the force k t0/2 along n")

    print("  d) the lowest node, then its first tool: tool 0 the grid at z = 0 (normal +z), tool 1 the grid")
    print("     with normal -z translated by (0, 0, -0.2), so that the tools overlap")
    upper = plate(up=False)
    tools = [(lower, ZERO), (upper, (0.0, 0.0, -0.2))]
    cases = [
        ("node 0 (1, 2, 1.5)", ("1", "2", "1.5"), ["beyond the radius", "beyond the radius"]),
        ("node 1 (2, 1, 0.3)", ("2", "1", "0.3"), ["force", "crossing"]),
        ("node 2 (-1, -2, -0.1)", ("-1", "-2", "-0.1"), ["crossing", "crossing"]),
    ]
    nodes = [fvec(x) for _, x, _ in cases]
    res = contact_pass(nodes, [m] * len(nodes), t0, dt, tools)
    for (label, x, statuses), row in zip(cases, res.rows):
        for t, c in enumerate(row):
            show(f"{label}, tool {t}", c)
            check(c.status == statuses[t], f"AC #3 d: {label}, tool {t}: {statuses[t]}")
    print(f"    the pass returns {error_str(res.error)}: node 1 is the lowest crossing node and tool 1 its")
    print("    first crossing tool, although node 2 crosses tool 0")
    check(res.error == (1, 1, -0.5), "AC #3 d: the error names node 1 and tool 1")
    res2 = contact_pass([nodes[2]], [m], t0, dt, tools)
    print(f"    node 2 alone: {error_str(res2.error)} (its first tool in tool order)")
    check(res2.error == (0, 0, -0.1), "AC #3 d: a node that crosses two tools names the first")

    print("  e) the task's note on the Crossing message: under a pressure p the penalty gives way by")
    print("     δ = p A/k with m = ρ t0 A and k = 0.1 m/Δt², so δ = 10 p Δt²/(ρ t0), whatever the speed")
    p, rho, area = mp.mpf(10), mp.mpf("7.85e-9"), mp.mpf(1)  # illustrative: 10 MPa, steel, 1 mm²
    dt_m = mp.mpf(DT)
    k_node = mp.mpf("0.1") * rho * mp.mpf(T0) * area / dt_m ** 2
    delta_1 = p * area / k_node
    delta_2 = 10 * p * dt_m ** 2 / (rho * mp.mpf(T0))
    print(f"     p = 10 MPa, ρ = 7.85e-9 t/mm³, Δt = {DT} s, t0 = 1 mm, A = 1 mm²: p A/k = {m20(delta_1)} mm,")
    print(f"     10 p Δt²/(ρ t0) = {m20(delta_2)} mm")
    check(abs(delta_1 - delta_2) <= mp.mpf("1e-45"), "AC #3 e: p A/k = 10 p Δt²/(ρ t0)")


# ---------------------------------------------------------------------------------------
# 4. AC #4
# ---------------------------------------------------------------------------------------


def section_4():
    print("\n== 4. AC #4: the open boundary (explicit.md, step 2; geometry.md, 'Normals')")
    m, dt, t0 = float(M), float(DT), float(T0)
    tool = plate()
    print(f"  the flat 2 x 2 grid at z = 0: boundary edges {sorted(tool.boundary_edges)},")
    print(f"  boundary vertices {sorted(tool.boundary_verts)}; all nodes at z = 0.499, where g would be -0.001 mm")
    cases = [
        ("beside the boundary edge 5-8: (5.3, 2.5, 0.499)", ("5.3", "2.5", "0.499"), ("edge", (5, 8)), "open boundary"),
        ("beside the boundary vertex 8: (5.2, 5.3, 0.499)", ("5.2", "5.3", "0.499"), ("vertex", 8), "open boundary"),
        ("over the interior diagonal 4-8: (2.5, 2.5, 0.499)", ("2.5", "2.5", "0.499"), ("edge", (4, 8)), "force"),
        ("over the interior edge 4-5: (2.5, 0, 0.499)", ("2.5", "0", "0.499"), ("edge", (4, 5)), "force"),
        ("over the interior vertex 4: (0, 0, 0.499)", ("0", "0", "0.499"), ("vertex", 4), "force"),
    ]
    nodes = [fvec(x) for _, x, _, _ in cases]
    res = contact_pass(nodes, [m] * len(nodes), t0, dt, [(tool, ZERO)])
    _, _, f_ex = m_force(mp.mpf("0.499"), [0, 0, 1])
    for (label, x, feature, status), node, row in zip(cases, nodes, res.rows):
        c = row[0]
        show(label, c)
        check(c.feature == feature, f"AC #4: {label}: the feature is {feature}")
        check(c.status == status, f"AC #4: {label}: {status}")
        if status == "open boundary":
            check(is_plus_zero(c.force), f"AC #4: {label}: +0.0")
            ti = tool.closest(node, t0)[0]
            n_would = tool.normal(ti, feature)
            d_would = dot(sub(node, c.p), n_would)
            print(f"      without step 2: n = {vf(n_would)}, d = {f16(d_would)}, g = {f16(d_would - t0 / 2)} mm < 0")
            check(d_would - t0 / 2 < 0, f"AC #4: {label}: its gap would be negative")
        else:
            dev = rel_vec(c.force, f_ex)
            check(dev <= 1e-13, f"AC #4: {label}: the force 100/9 N along +z within 1e-13 ({float(dev):.1e})")
    print(f"    exact for the interior features: force (0, 0, {m20(f_ex[2])}) N; the pseudo-normals of the")
    print("    flat grid's interior edges and vertex are (0, 0, 1) exactly")
    print(f"    the tool total: {vf(res.tool_totals[0])} N (three nodes in contact)")
    exact_total = 3 * f_ex[2]
    check(rel_vec(res.tool_totals[0], [0, 0, exact_total]) <= 1e-13, "AC #4: the tool total is three times 100/9 N")


# ---------------------------------------------------------------------------------------
# 5. AC #5
# ---------------------------------------------------------------------------------------


def section_5():
    print("\n== 5. AC #5: the edge's pseudo-normal (geometry.md, 'Normals'), and a vertex's")
    m, dt, t0 = float(M), float(DT), float(T0)
    tool = right_angle_edge()
    n_e = tool.edge_normal((1, 2))
    print(f"  the 90° edge 1-2: face normals {vf(tool.nf[0])} (triangle 0) and {vf(tool.nf[3])} (triangle 3)")
    print(f"  pseudo-normal (f64) = {vf(n_e)}; exact (1, 0, 1)/√2 = {vm(N_EDGE)}")
    check(rel_vec(n_e, N_EDGE) <= 1.2e-16, "AC #5: the edge pseudo-normal is (1, 0, 1)/√2 to rounding")
    print(f"  note: triangle 3's normal is (1, -0.0, 0): (-5)·0 - 0·0 = -0.0 in its cross product, bits"
          f" {bits(tool.nf[3][1])}")

    s_ex = mp.mpf("0.499") / SQ2
    cases = [
        ("on the bisector: (0.499/√2, 1, 0.499/√2)", [s_ex, mp.mpf(1), s_ex]),
        ("off the bisector: (0.3, 1, 0.4)", mvec(("0.3", "1", "0.4"))),
        ("steeper: (0.05, -2, 0.45)", mvec(("0.05", "-2", "0.45"))),
    ]
    nodes = [tuple(float(v) for v in x) for _, x in cases]
    res = contact_pass(nodes, [m] * len(nodes), t0, dt, [(tool, ZERO)])
    for (label, x_ex), row in zip(cases, res.rows):
        c = row[0]
        show(label, c)
        p_ex = [mp.mpf(0), x_ex[1], mp.mpf(0)]  # the projection on the edge's line
        d_ex = mdot(msub(x_ex, p_ex), N_EDGE)  # (x - p)·n with the bisector
        g_ex, _, f_ex = m_force(d_ex, N_EDGE)
        dist = mp.sqrt(mdot(msub(x_ex, p_ex), msub(x_ex, p_ex)))
        print(f"      exact: d = {m20(d_ex)} mm, g = {m20(g_ex)} mm, force {vm(f_ex)} N, |f| = {m20(-g_ex * 100000 / 9)} N")
        dev = rel_vec(c.force, f_ex)
        print(f"      f64 force against exact: {float(dev):.2e} relative")
        check(c.feature == ("edge", (1, 2)), f"AC #5: {label}: the feature is the edge 1-2")
        check(dev <= 1e-12, f"AC #5: {label}: the force along (1, 0, 1)/√2 within 1e-12 relative")
        g_dist = dist - mp.mpf(T0) / 2  # the gap from |x - p|, which the task's pitfalls exclude
        g_top = x_ex[2] - mp.mpf(T0) / 2  # with the top face's normal (0, 0, 1)
        g_side = x_ex[0] - mp.mpf(T0) / 2  # with the side face's normal (1, 0, 0)
        k_ex = mp.mpf(100000) / 9
        print(f"      for contrast, g from |x - p| = {m20(dist)} is {m20(g_dist)} mm, force {m20(max(-k_ex * g_dist, 0))} N;")
        print(f"      along (0, 0, 1): g = {m20(g_top)} mm, {m20(max(-k_ex * g_top, 0))} N;"
              f" along (1, 0, 0): g = {m20(g_side)} mm, {m20(max(-k_ex * g_side, 0))} N")
        check(c.n[1] == 0.0 and abs(c.n[0] - c.n[2]) == 0.0, f"AC #5: {label}: the force has equal x and z")
    print("  a node over triangle 3, whose normal is (1, -0.0, 0): (0.499, 2, -2.5)")
    c = contact(fvec(("0.499", "2", "-2.5")), m, t0, dt, tool, ZERO, t0)
    show("f64 pass", c)
    tot = add(ZERO, c.force)
    print(f"    force y bits {bits(c.force[1])} (-0.0); a node total summed from +0.0 has {bits(tot[1])} (+0.0):")
    print("    equal with ==, not bit for bit (the task fixes +0.0 only where there is no force)")
    check(c.feature == ("face", 3) and bits(c.force[1]) == "0x8000000000000000", "AC #5: n * (-k g) keeps -0.0")

    print("  the vertex (1, 1, 1) of a closed cube [-1, 1]³: two splits of the top face")
    for flip in (False, True):
        cb = cube(flip_top=flip)
        n_w = cb.vertex_normal(6)
        n_u = cb.vertex_normal(6, weighted=False)
        ntri = sum(1 for tri in cb.t if 6 in tri)
        print(f"    {'flipped' if flip else 'standard'} top ({ntri} triangles at the vertex): angle-weighted {vf(n_w)};"
              f" unweighted {vf(n_u)}")
        check(rel_vec(n_w, N_CORNER) <= 2.3e-16, f"AC #5: the cube corner's pseudo-normal is (1, 1, 1)/√3 (flip {flip})")
    check(rel_vec(n_u, N_CORNER) > 1e-3, "AC #5: an unweighted sum depends on the split")
    print(f"    exact (1, 1, 1)/√3 = {vm(N_CORNER)}; the angles make it independent of the split")
    cb = cube(flip_top=True)
    u_ex = mp.mpf("0.499") / SQ3
    cases = [
        ("on the diagonal: (1, 1, 1) + 0.499 (1, 1, 1)/√3", [1 + u_ex] * 3),
        ("off the diagonal: (1.2, 1.1, 1.3)", mvec(("1.2", "1.1", "1.3"))),
    ]
    nodes = [tuple(float(v) for v in x) for _, x in cases]
    res = contact_pass(nodes, [m] * len(nodes), t0, dt, [(cb, ZERO)])
    for (label, x_ex), row in zip(cases, res.rows):
        c = row[0]
        show(label, c)
        d_ex = mdot(msub(x_ex, [1, 1, 1]), N_CORNER)
        g_ex, _, f_ex = m_force(d_ex, N_CORNER)
        dev = rel_vec(c.force, f_ex)
        print(f"      exact: d = {m20(d_ex)} mm, g = {m20(g_ex)} mm, force {vm(f_ex)} N ({float(dev):.1e})")
        check(c.feature == ("vertex", 6), f"AC #5: {label}: the feature is the vertex")
        check(dev <= 1e-12, f"AC #5: {label}: the force along (1, 1, 1)/√3 within 1e-12 relative")


# ---------------------------------------------------------------------------------------
# 6. AC #6
# ---------------------------------------------------------------------------------------


def section_6():
    print("\n== 6. AC #6: the tool frame (explicit.md, step 1: query x - s; geometry.md: the tree never moves)")
    m, dt, t0 = float(M), float(DT), float(T0)
    tool = right_angle_edge()
    s_dec = ("0.1", "-0.2", "0.3")
    s = fvec(s_dec)
    rel = [("0.3", "1", "0.4"), ("-2", "1.5", "0.4985"), ("0.4", "-1", "-2.5")]
    names = ["edge 1-2", "top face, triangle 1", "side face, triangle 2"]
    world = [add(fvec(r), s) for r in rel]  # the nodes as a test would place them, in f64
    res_a = contact_pass(world, [m] * 3, t0, dt, [(tool, s)])  # the tool translated by s
    moved = [sub(x, s) for x in world]  # the nodes translated by -s, in f64
    res_b = contact_pass(moved, [m] * 3, t0, dt, [(tool, ZERO)])
    print(f"  the 90° edge tool translated by s = {s_dec}; nodes x = r + s for r in {rel}")
    exact_n = [N_EDGE, [0, 0, 1], [1, 0, 0]]
    exact_d = []
    for r, nm in zip(rel, exact_n):
        rx = mvec(r)
        if nm is N_EDGE:
            exact_d.append(mdot(msub(rx, [0, rx[1], 0]), N_EDGE))
        else:
            exact_d.append(mdot(rx, nm))
    same = True
    for i in range(3):
        fa, fb = res_a.rows[i][0].force, res_b.rows[i][0].force
        same &= [bits(c) for c in fa] == [bits(c) for c in fb]
        _, _, f_ex = m_force(exact_d[i], exact_n[i])
        dev = rel_vec(fa, f_ex)
        print(f"    {names[i]}: translated tool {vf(fa)} N; translated nodes {vf(fb)} N")
        print(f"      exact {vm(f_ex)} N; f64 against exact {float(dev):.1e}")
        check(dev <= 1e-12, f"AC #6: {names[i]}: within 1e-12 of the exact force")
    print(f"    the two computations agree bit for bit: {same} (both query x - s)")
    check(same, "AC #6: a translated tool and translated nodes give the same bits when the query is x - s")
    tt = [bits(c) for c in res_a.tool_totals[0]] == [bits(c) for c in res_b.tool_totals[0]]
    check(tt, "AC #6: the tool totals agree bit for bit")

    print("  why the query is x - s and not x - (p + s): the grid at z = 0.7 in its own frame, translated by")
    print("  (0, 0, 100.1); a node at z = 101.299, so that the exact gap is -0.001 mm")
    grid = plate(z=0.7)
    s_big = (0.0, 0.0, 100.1)
    x = fvec(("1", "2", "101.299"))
    c = contact(x, m, t0, dt, grid, s_big, t0)
    p_world = add(c.p, s_big)
    d_world = dot(sub(x, p_world), c.n)
    g_world = d_world - t0 / 2
    print(f"    (x - s - p)·n - t0/2 = {f16(c.g)} mm; (x - (p + s))·n - t0/2 = {f16(g_world)} mm")
    dev_frames = abs(c.g - g_world) / abs(c.g)
    dev_exact = abs(mp.mpf(c.g) + mp.mpf("0.001")) / mp.mpf("0.001")
    print(f"    they differ by {dev_frames:.1e} relative; the first differs from -0.001 by {float(dev_exact):.1e}:"
          " 100 mm from the origin a coordinate's rounding is 1e-14 mm")
    check(dev_frames > 0, "AC #6: the two frames round differently at 100 mm")


# ---------------------------------------------------------------------------------------
# 7. AC #7
# ---------------------------------------------------------------------------------------


def section_7():
    print("\n== 7. AC #7: a node pinched between two parallel tools (explicit.md, step 5: tool order)")
    m, dt, t0 = float(M), float(DT), float(T0)
    lower = plate()
    upper = plate(up=False)
    h = "0.997"
    tools = [(lower, ZERO), (upper, (0.0, 0.0, float(h)))]
    print(f"  tool 0: the grid at z = 0, normal +z; tool 1: the grid with normal -z translated by (0, 0, {h})")
    cases = [
        ("node 0 (1, 2, 0.499)", ("1", "2", "0.499")),
        ("node 1 (2, 1, 0.4985)", ("2", "1", "0.4985")),
        ("node 2 (-1, 1, 0.45)", ("-1", "1", "0.45")),
    ]
    nodes = [fvec(x) for _, x in cases]
    res = contact_pass(nodes, [m] * 3, t0, dt, tools)
    exact_tool = [[mp.mpf(0)] * 3, [mp.mpf(0)] * 3]
    for (label, x), row, total in zip(cases, res.rows, res.node_totals):
        z = mp.mpf(x[2])
        f_ex = []
        for t, (d_ex, n_ex) in enumerate([(z, [0, 0, 1]), (mp.mpf(h) - z, [0, 0, -1])]):
            show(f"{label}, tool {t}", row[t])
            _, _, f = m_force(d_ex, n_ex)
            f_ex.append(f)
            exact_tool[t] = [a + b for a, b in zip(exact_tool[t], f)]
            if any(v != 0 for v in f):
                dev = rel_vec(row[t].force, f)
                print(f"      exact {vm(f)} N ({float(dev):.1e})")
                check(dev <= 1e-12, f"AC #7: {label}, tool {t}: within 1e-12 of the exact force")
            else:
                check(is_plus_zero(row[t].force), f"AC #7: {label}, tool {t}: +0.0")
        tot_ex = [a + b for a, b in zip(f_ex[0], f_ex[1])]
        expect = add(add(ZERO, row[0].force), row[1].force)
        print(f"    {label}: total (tool 0 + tool 1, from +0.0) = {vf(total)} N; exact {vm(tot_ex)} N")
        check([bits(a) for a in total] == [bits(a) for a in expect], f"AC #7: {label}: the total adds the tools in order")
    for t in range(2):
        seq = ZERO
        for row in res.rows:
            seq = add(seq, row[t].force)
        print(f"    tool {t} total (ordered sum over the nodes) = {vf(res.tool_totals[t])} N; exact {vm(exact_tool[t])} N")
        check([bits(a) for a in res.tool_totals[t]] == [bits(a) for a in seq],
              f"AC #7: tool {t}: the ordered sum is the sequential sum from +0.0 for fewer than 1025 nodes")
        check(rel_vec(res.tool_totals[t], exact_tool[t]) <= 1e-12, f"AC #7: tool {t}: the total within 1e-12 of exact")
    mid = res.node_totals[1]
    d_up = float("0.4985") - float(h)
    print(f"    node 1 sits midway: 0.4985 - 0.997 = {f16(d_up)} in binary64, the same magnitude as 0.4985, so its")
    print(f"    two forces cancel exactly and its total is {vf(mid)} N, bits {bits(mid[2])} (+0.0)")
    check(is_plus_zero(mid), "AC #7: node 1's total is +0.0")


# ---------------------------------------------------------------------------------------
# 8. AC #8
# ---------------------------------------------------------------------------------------


def section_8():
    print("\n== 8. AC #8: the initial penetrations (explicit.md, 'Initial penetration': r = ∞, g < -0.01 t0)")
    t0 = float(T0)
    grid = plate()
    box = cube(center=(0.0, 0.0, -3.0))
    tools = [(grid, ZERO), (box, ZERO)]
    print("  tool 0: the open grid at z = 0, normal +z; tool 1: the closed cube [-1, 1]² x [-4, -2], outward normals")
    cases = [
        ("node 0 (1, 2, 0.489)", ("1", "2", "0.489")),
        ("node 1 (1, 2, 0.491)", ("1", "2", "0.491")),
        ("node 2 (5.3, 2.5, -0.2), beside the grid's boundary edge 5-8", ("5.3", "2.5", "-0.2")),
        ("node 3 (0.25, 0.125, -3.375), inside the cube and below the grid", ("0.25", "0.125", "-3.375")),
        ("node 4 (-2, -3, -50), far below the grid", ("-2", "-3", "-50")),
        ("node 5 (1, 2, 0.49), at -0.01 t0 in decimal", ("1", "2", "0.49")),
        ("node 6 (NaN, 0, 0)", ("nan", "0", "0")),
    ]
    nodes = [fvec(x) for _, x in cases]
    out = initial_penetrations(nodes, t0, tools)
    expect_exact = {(0, 0): "-0.011", (3, 0): "-3.875", (3, 1): "-1.125", (4, 0): "-50.5", (5, 0): "-0.01"}
    for label, _ in cases:
        print(f"    {label}")
    print("  listed (node, tool, gap), in node order, then tool order:")
    for a, t, g in out:
        print(f"    ({a}, {t}, {f16(g)} mm), bits {bits(g)}; exact {expect_exact.get((a, t))} mm")
    check([(a, t) for a, t, _ in out] == list(expect_exact), "AC #8: the list is (0,0), (3,0), (3,1), (4,0), (5,0)")
    for a, t, g in out:
        if (a, t) in expect_exact:
            dev = abs(Fraction(g) - Fraction(expect_exact[(a, t)])) / abs(Fraction(expect_exact[(a, t)]))
            check(dev <= 1e-14, f"AC #8: node {a}, tool {t}: the gap within 1e-14 of {expect_exact[(a, t)]}")
    g1 = float("0.491") - 0.5
    print(f"  node 1: g = {f16(g1)} mm > -0.01 t0 = {f16(-0.01 * t0)}: not listed (AC #8's -0.009 t0)")
    print("  node 2: (x - p)·n = -0.2 against the boundary edge 5-8: not listed (open boundary)")
    print("  node 3: listed twice, tool 0 (face of triangle 6, d = -3.375) before tool 1 (cube's bottom, d = -0.625)")
    print("  node 4: listed for the grid only because the radius is infinite (its face is 50 mm away)")
    g5 = float("0.49") - 0.5
    print(f"  node 5: in f64, 0.49 - 0.5 = {f16(g5)} < -0.01 = {f16(-0.01)}: listed. A node at exactly -0.01 t0")
    print("  in decimal falls on either side in binary64, so the boundary case is not a test value")
    check(g5 < -0.01 * t0, "AC #8: 0.49 - 0.5 < -0.01 in binary64")
    print("  node 6: not finite, skipped (the task: test before the query)")


# ---------------------------------------------------------------------------------------
# 9. AC #9 and the ordered sum
# ---------------------------------------------------------------------------------------

MASK64 = (1 << 64) - 1


class SplitMix64:
    """SplitMix64 (Steele, Lea & Flood 2014), with the finaliser of splitmix64.c."""

    def __init__(self, seed):
        self.state = seed & MASK64

    def next_u64(self):
        self.state = (self.state + 0x9E3779B97F4A7C15) & MASK64
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & MASK64
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & MASK64
        return z ^ (z >> 31)

    def next_f64(self):
        return (self.next_u64() >> 11) * 2.0 ** -53  # [0, 1), FS-005's criterion 13


def section_9():
    print("\n== 9. AC #9: no reference value (bit-identical results in pools of 1 to 16 threads)")
    rng = SplitMix64(0)
    first = [rng.next_u64() for _ in range(3)]
    print(f"  SplitMix64 seed 0: {', '.join(f'0x{v:016X}' for v in first)} (FS-005's criterion 13)")
    check(first == [0xE220A8397B1DCDAF, 0x6E789E6AA1B965F4, 0x06C45D188009454F], "AC #9: SplitMix64 seed 0 stream")
    check(SplitMix64(0).next_f64() == 0.8833108082136426, "AC #9: SplitMix64 seed 0 next_f64")
    rng = SplitMix64(1)
    print(f"  SplitMix64 seed 1: {', '.join(f'0x{rng.next_u64():016X}' for _ in range(3))}")
    rng = SplitMix64(1)
    values = [(rng.next_f64() - 0.5) * 1000.0 for _ in range(10000)]  # force components, not the test's mapping
    chunked = ordered_sum(values)
    plain = 0.0
    for v in values:
        plain += v
    exact = math.fsum(values)
    print(f"  10 000 values in (-500, 500) N from seed 1 (not the test's mapping): ordered_sum = {f16(chunked)},")
    print(f"  a plain sequential sum = {f16(plain)}, the correctly rounded sum = {f16(exact)}")
    print(f"  bits {bits(chunked)}, {bits(plain)}, {bits(exact)}: above 1024 nodes the chunked order can")
    print("  differ from a sequential sum in the last bits, so a test of the tool totals must use the chunk rule")
    check(abs(chunked - exact) <= 1e-9 and abs(plain - exact) <= 1e-9, "AC #9: both sums agree with fsum to 1e-9")
    check(ordered_sum(values[:1024]) == sum_left(values[:1024]), "AC #9: up to 1024 values the two orders agree")
    check(bits(ordered_sum([])) == bits(0.0), "AC #9: the ordered sum of no values is +0.0")


def sum_left(values):
    total = 0.0
    for v in values:
        total += v
    return total


# ---------------------------------------------------------------------------------------
# 10. Checks of the theory chapter
# ---------------------------------------------------------------------------------------


def roof(phi):
    """Two faces meeting at a convex ridge along y, their normals phi apart."""
    h = phi / 2
    c_, s_ = math.cos(h), math.sin(h)
    verts = [(0.0, -5.0, 0.0), (0.0, 5.0, 0.0), (-5 * c_, -5.0, -5 * s_), (-5 * c_, 5.0, -5 * s_),
             (5 * c_, -5.0, -5 * s_), (5 * c_, 5.0, -5 * s_)]
    return ToolMesh(f"ridge, normals {math.degrees(phi):.0f}° apart", verts, [(0, 4, 5), (0, 5, 1), (0, 1, 3), (0, 3, 2)])


def section_10():
    print("\n== 10. Checks of the theory chapter (explicit.md, 'Contact in M1')")
    t0 = 1.0
    print("  a) step 1: beyond the radius t0, a node on the contact side has g > 0 if the angle between x - p")
    print("     and n is below 60°; at an edge, if the face normals differ by less than 120°. In the wedge of a")
    print("     ridge with normals φ apart, min g at distance D is D cos(φ/2) - t0/2, so g < 0 is possible")
    print("     beyond t0 up to D = t0/(2 cos(φ/2)). Checked with the f64 pass (r = ∞) at the wedge's edge,")
    print("     β = (1 - 1e-9) φ/2 from the bisector, just inside and outside that D, and on 4000 random points")
    print("     (D in [t0, 3 t0]):")
    rng = SplitMix64(112)

    def g_at(mesh, dist, beta, y=0.25):
        x = (dist * math.sin(beta), y, dist * math.cos(beta))
        ti, feature, p, _ = mesh.closest(x, math.inf)
        return feature, dot(sub(x, p), mesh.normal(ti, feature)) - t0 / 2

    for deg in (90, 119, 121, 140, 150, 160):
        phi = math.radians(deg)
        mesh = roof(phi)
        beta = (1 - 1e-9) * phi / 2
        d_max = t0 / (2 * math.cos(phi / 2))  # where D cos(φ/2) = t0/2
        if deg < 120:
            feature, g = g_at(mesh, t0 * (1 + 1e-9), beta)
            closed = t0 * (1 + 1e-9) * math.cos(beta) - t0 / 2
            print(f"     φ = {deg:3d}°: at D = t0, g = {g:.10f} t0 (closed form {closed:.10f}) > 0")
            check(feature == ("edge", (0, 1)) and g > 0 and abs(g - closed) <= 1e-12,
                  f"theory: at φ = {deg}° a node just beyond t0 has g > 0")
        else:
            f_in, g_in = g_at(mesh, d_max * (1 - 1e-6), beta)
            f_out, g_out = g_at(mesh, d_max * (1 + 1e-6), beta)
            print(f"     φ = {deg:3d}°: t0/(2 cos(φ/2)) = {d_max:.10f} t0; g = {g_in:.3e} just inside, {g_out:.3e} just"
                  " outside")
            check(f_in == f_out == ("edge", (0, 1)) and g_in < 0 < g_out,
                  f"theory: at φ = {deg}° g changes sign at t0/(2 cos(φ/2))")
        hidden = 0.0
        for _ in range(4000):
            b = (2 * rng.next_f64() - 1) * phi / 2
            dist = 1.0 + 2.0 * rng.next_f64()
            y = 2 * rng.next_f64() - 1
            feature, g = g_at(mesh, dist, b, y)
            if g < 0:
                hidden = max(hidden, dist)
        print(f"             farthest random node with g < 0: {hidden:.4f} t0")
        check(hidden <= max(d_max, t0) if deg > 120 else hidden == 0.0, f"theory: at φ = {deg}° the bound holds")
    phi2 = 2 * math.degrees(math.acos(0.25))
    print(f"     D reaches 2 t0 at φ = 2 acos(1/4) = {phi2:.4f}°; the chapter's 'between t0 and 2t0' holds up to")
    print("     there, and a sharper feature hides a node farther away (at 160°, 2.88 t0)")
    print("  b) 'Why 0.1 m/Δt²': ω²Δt² + 0.1 per touching tool, against the limit 4 (FS-004's table)")
    for label, w in [("1.80 (the text, a large mesh)", 1.80), ("1.801258 (16 x 16 squares)", 1.801258),
                     ("1.90 (the text, the 2 x 2 parallelograms)", 1.90), ("1.895532 (2 x 2 parallelograms)", 1.895532)]:
        print(f"     ωΔt = {label}: +0.1 gives {w * w + 0.1:.4f}, pinched (+0.2) {w * w + 0.2:.4f}")
        check(w * w + 0.2 < 4, f"theory: ωΔt = {w}: below 4 with two tools")
    print("     the text's '1.90² + 0.1 = 3.69' squares 1.8955, not 1.90 (1.90² + 0.1 = 3.71); both are below 4")


# ---------------------------------------------------------------------------------------


def main():
    # The output uses non-ASCII symbols (Δ, √, ∞, ², ·). On Windows, Python encodes a pipe or a
    # file in the locale's code page (cp1252), which lacks some of them and would stop the run with
    # a UnicodeEncodeError, so the output is UTF-8 whatever the locale.
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8")
    print("FS-112 reference values (verifier), from docs/theory/explicit.md#contact-in-m1 and geometry.md;")
    print("f64 = IEEE binary64 in the task's order of operations; exact = closed forms in 50 digits")
    section_1()
    section_2()
    section_3()
    section_4()
    section_5()
    section_6()
    section_7()
    section_8()
    section_9()
    section_10()
    if FAILED:
        print(f"\n{len(FAILED)} of {len(CHECKED)} checks failed:")
        for what in FAILED:
            print(f"  {what}")
        sys.exit(1)
    print(f"\nAll {len(CHECKED)} checks hold.")


if __name__ == "__main__":
    main()
