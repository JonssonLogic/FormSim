"""Reference values for the M2 sections of docs/theory/shell.md (FS-210).

Computes the numbers that the M2 sections quote, for FS-211 (the fast mode with the BWC
correction and the physical stabilization, and the accurate 2x2 mode), FS-212 (the C0
triangle) and FS-213 (mass, rotary inertia and time step). Each value is computed a second,
independent way or checked against a property that fixes it. The script collects every
failed check and exits with status 1 at the end if there is one:

- BWC correction: the coupling vectors of Belytschko, Wong and Chiang (1992), eq. (30b),
  against Belytschko and Leviathan (1994a, here BL94), eq. (3.34), against shell.md's compact
  form, and against shell.md's derivation (fibres along the normals of the warped
  mid-surface) by numerical differentiation of the inverse bilinear map in 30-digit
  arithmetic;
- drill treatment of warped elements (shell.md's spin removal and fibre rotation): the fibre
  tilts against the corner normals by cross products; the BWC curvature of a spinning
  element against its closed form and against minus the curvature of the tilts at J0; zero
  rates for the six rigid modes in both modes; with random velocities and forces, the
  projection idempotent, T v and Tᵀ f against shell.md's formulas, the power kept, zero
  moment about ẑ and a nodal rotation about the corner normal invisible to the element;
- the accurate mode at a Gauss point: Dm and κ̇ from the exact bilinear derivatives (plus the
  warping terms and the centre's BWC term), γ̇ from the covariant strains at the tying points
  with the Jacobian at the point;
- assumed transverse shear: shell.md's edge form against the index form of BL94, eqs. (3.38)
  and (5.9); zero shear for Kirchhoff modes; γ̇ = (a, b) for the constant shear state
  w = a x̂ + b ŷ at the centre and the Gauss points of the warped element; the BT shear of M1
  for comparison;
- nodal forces: the rates and the nodal forces written out from shell.md's printed formulas
  (the BWC forces, the edge rule with its factors S, the stabilization forces, the fast and
  accurate modes' lists, the transpose of the drill treatment, the triangle): their power
  against the power of the resultants on the rates with random values, and the stiffness
  from FS-105's step (rates at the midpoint configuration, forces at x_n+1, central
  differences) against BᵀCB;
- physical stabilization: the integrals H in closed form against Gauss quadrature, and with
  the exact Jacobian by two quadratures; the stabilization stiffness from the generalized
  forces against quadrature of the nonconstant fields; the shear constants against BL94,
  eq. (B.11);
- element stiffness: the zero-energy modes of each element type, by the numerical rank and by
  the rigid-body and drilling vectors; the fast and accurate modes equal on parallelograms;
  the decomposition N_I,x = b_xI + h,x gamma_I against the exact bilinear derivatives;
- patch tests: MacNeal and Harder's (1985) membrane and bending patches against the exact
  plane-stress and Kirchhoff solutions, for both quadrilateral modes and for meshes of
  triangles, with a second bending field with linear terms: solved statically for the
  interior nodes, and by FS-105's procedure (the fields times 1e-6 on all nodes in one step
  from the unstressed state); the triangle's shear against its nodal form, against the same
  formula written out in a frame of its own, and by Kirchhoff modes, rigid modes and
  constant shear states;
- twisted beam: MacNeal and Harder's reference values (quoted from secondary sources) against
  pretwisted Euler-Bernoulli theory in closed form and by quadrature; the static tip
  displacements of the 12 x 2 mesh: the fast mode against the accurate mode, the
  quadrilaterals within 10 % of the reference values and of beam theory, and every element
  against the same mesh with its stiffness from FS-105's step by central differences; the
  quadrilaterals insensitive to the drilling springs and the triangles converged in them;
  for illustration, the spin removed only, no drill treatment, M1's BT element and option
  (d) of open point 1;
- time step: the highest frequency of single elements and free meshes by two eigenvalue
  routines, against Ls/c; the highest mode the membrane one, and every mesh stable at 0.9;
  a warped mesh with and without the drill treatment; the element time steps, masses and
  rotary inertia of the reference quadrilateral and triangle in f64 against 30-digit
  arithmetic (the triangle by Heron's formula and its altitude) and against the lumped
  values that the meshes use;
- Lobatto rules: Newton's method on P'_{n-1} in 30-digit arithmetic against the eigenvalues
  of the Jacobi matrix of P^(1,1)_{n-2} with the moment equations, and their exactness.

Papers (cited, not copied): Belytschko, Wong & Chiang (1992), CMAME 96:93-107; Belytschko &
Leviathan (1994a), CMAME 113:321-350; Belytschko, Lin & Tsay (1984), CMAME 42:225-251;
Dvorkin & Bathe (1984), Eng. Comput. 1:77-88; Belytschko, Stolarski & Carpenter (1984), IJNME
20:787-802 (not accessed); MacNeal & Harder (1985), Finite Elem. Anal. Des. 1:3-20 (not
accessed; the twisted beam's values as quoted by BL94, section 6.3.3, and by Štembera &
Füssl (2019), arXiv:1906.06136, Tables 17 to 20); Abramowitz & Stegun (1964), Table 25.6
(Lobatto).

Run: python tools/refcalc/fs_210_shell_m2.py (about 30 s)
"""

import math
import sys

import numpy as np

try:
    import mpmath as mp
except ImportError:
    sys.exit("fs_210_shell_m2.py needs mpmath for its 30-digit checks: pip install mpmath")

# Set once: mp.diff and mp.quad raise the precision internally.
mp.mp.dps = 30

FAILURES = []

# Tolerances, relative to the largest entry unless a floor is given. One ulp is 1.1e-16.
# - 1e-15: one quantity in f64 against the same in 30 digits, a few operations apart.
# - 1e-14: two closed forms of an O(1) quantity, some tens of operations apart.
# - 1e-13 (the default): element operators through 24 x 24 products, whose entries span the
#   t and t³ terms; the round-off of the largest entry then shows in the smallest.
# - 1e-12: quantities through a solve or an eigenvalue problem of an element matrix, and
#   identities over 200 random vectors, whose worst case grows with the sample.
# - 1e-9 and 1e-8: the patch tests, where t = 0.001 puts the bending terms 1e-6 below the
#   membrane terms, so the membrane round-off appears at 1e-10 in the bending results.
# - 1e-6 and above: mesh solutions of the twisted beam at t = 0.0032, whose stiffness has a
#   condition number of about 3e10; each such check states its own reason.


def check(what, ok):
    """Record a failed check; the script collects every failure and exits with status 1 at
    the end if there is one."""
    if not ok:
        FAILURES.append(what)


def close(what, a, b, rel=1e-13, floor=0.0):
    """Check |a - b| <= rel * max(|a|, |b|, floor), with both values finite; return the
    relative deviation (inf if a value is not finite)."""
    a, b = float(a), float(b)
    if not (math.isfinite(a) and math.isfinite(b)):
        check(f"{what}: {a!r} against {b!r} (not finite)", False)
        return math.inf
    scale = max(abs(a), abs(b), floor)
    dev = abs(a - b) / scale if scale > 0 else 0.0
    check(f"{what}: {a!r} against {b!r}", dev <= rel)
    return dev


def close_all(what, a, b, rel=1e-13, floor=None):
    """close() entry by entry, with the largest entry as the floor unless one is given; the
    two arrays must have the same shape and finite entries."""
    a = np.asarray(a, dtype=float)
    b = np.asarray(b, dtype=float)
    if a.shape != b.shape or a.size == 0:
        check(f"{what}: shapes {a.shape} and {b.shape}", False)
        return math.inf
    a, b = a.ravel(), b.ravel()
    if not (np.all(np.isfinite(a)) and np.all(np.isfinite(b))):
        check(f"{what}: entries not finite", False)
        return math.inf
    fl = max(np.max(np.abs(a)), np.max(np.abs(b))) if floor is None else floor
    return max(close(f"{what}[{k}]", x, y, rel, fl) for k, (x, y) in enumerate(zip(a, b)))


def fmt(values, digits=15):
    return "(" + ", ".join(f"{float(v):.{digits}g}" for v in np.ravel(values)) + ")"


# ---------------------------------------------------------------------------------------
# Inputs: shell.md#reference-values and material.md#reference-values
# ---------------------------------------------------------------------------------------

E, NU = 207000.0, 0.28
G = E / (2 * (1 + NU))
KAPPA = 5.0 / 6.0
RHO = 7.85e-9
STEEL = (E, NU)
REF_QUAD = np.array([[0.0, 0.0, 0.0], [2.0, 0.0, 0.1], [2.2, 1.5, 0.0], [-0.1, 1.2, 0.1]])
XI = np.array([-1.0, 1.0, 1.0, -1.0])
ETA = np.array([-1.0, -1.0, 1.0, 1.0])
HV = XI * ETA  # h = (1, -1, 1, -1)
G2 = 1.0 / math.sqrt(3.0)
GAUSS2 = ((-G2, -G2), (G2, -G2), (G2, G2), (-G2, G2))
# The edges of the assumed shear: name, from, to (0-based); 1→2 and 4→3 run along +ξ, 1→4
# and 2→3 along +η (shell.md's γ12, γ43, γ14 and γ23).
EDGES = (("12", 0, 1), ("43", 3, 2), ("14", 0, 3), ("23", 1, 2))
# A velocity of the reference element for the unit values: (v, theta) per node, element frame.
TEST_V = np.array([
    [0.3, -0.1, 0.2, 0.05, -0.02, 0.4],
    [-0.2, 0.4, -0.1, 0.03, 0.07, -0.3],
    [0.1, 0.2, 0.3, -0.06, 0.01, 0.2],
    [0.25, -0.3, -0.15, 0.02, -0.04, 0.1],
]).ravel()


def cmat(e, nu):
    """Plane-stress elasticity, Voigt (11, 22, 12) with engineering shear strain."""
    c1 = e / (1 - nu * nu)
    return np.array([[c1, nu * c1, 0.0], [nu * c1, c1, 0.0], [0.0, 0.0, e / (2 * (1 + nu))]])


# ---------------------------------------------------------------------------------------
# The quadrilateral (shell.md, "Corotational frame" to "Hourglass control", and M2)
# ---------------------------------------------------------------------------------------

def quad_frame(x):
    s3 = np.cross(x[2] - x[0], x[3] - x[1])
    e3 = s3 / np.linalg.norm(s3)
    r21 = x[1] - x[0]
    s1 = r21 - (r21 @ e3) * e3
    e1 = s1 / np.linalg.norm(s1)
    return np.column_stack([e1, np.cross(e3, e1), e3])


class Quad:
    """x̂, ŷ, zw, A, B, τ and γ = τ/4 in the corotational frame; the sums (ξ·x̂) = Σ ξI x̂I
    and so on (here ax, ay, bx, by, cx, cy for ξ, η and h); the BWC vectors of eq. (30b)."""

    def __init__(self, x):
        self.x = np.asarray(x, dtype=float)
        self.frame = quad_frame(self.x)
        loc = (self.x - self.x.mean(axis=0)) @ self.frame
        xh, yh = loc[:, 0], loc[:, 1]
        self.xh, self.yh, self.zh = xh, yh, loc[:, 2]
        self.zw = float(self.zh @ HV) / 4
        self.area = 0.5 * ((xh[2] - xh[0]) * (yh[3] - yh[1]) - (xh[3] - xh[1]) * (yh[2] - yh[0]))
        a2 = 2 * self.area
        self.b1 = np.array([yh[1] - yh[3], yh[2] - yh[0], yh[3] - yh[1], yh[0] - yh[2]]) / a2
        self.b2 = np.array([xh[3] - xh[1], xh[0] - xh[2], xh[1] - xh[3], xh[2] - xh[0]]) / a2
        self.tau = HV - (HV @ xh) * self.b1 - (HV @ yh) * self.b2
        self.gam = self.tau / 4
        self.ax, self.ay = XI @ xh, XI @ yh
        self.bx, self.by = ETA @ xh, ETA @ yh
        self.cx, self.cy = HV @ xh, HV @ yh
        k = 2 * self.zw / self.area**2
        self.bc1 = k * np.array([xh[0] - xh[2], xh[3] - xh[1], xh[2] - xh[0], xh[1] - xh[3]])
        self.bc2 = k * np.array([yh[0] - yh[2], yh[3] - yh[1], yh[2] - yh[0], yh[1] - yh[3]])
        self.edges3d = [float(np.linalg.norm(self.x[(i + 1) % 4] - self.x[i])) for i in range(4)]
        # The fibre tilts tI = zw ∇h at the corners, with det J there: the fibre of node I
        # runs along the corner normal (−txI, −tyI, 1) of the warped surface ẑ = zw ξη.
        self.jc = np.array([np.linalg.det(self.jac(xi, eta)) for xi, eta in zip(XI, ETA)])
        self.tx = self.zw * (self.by * ETA - self.ay * XI) / (4 * self.jc)
        self.ty = self.zw * (self.ax * XI - self.bx * ETA) / (4 * self.jc)

    def jac(self, xi, eta):
        """J = [[x̂,ξ, ŷ,ξ], [x̂,η, ŷ,η]] of the bilinear map of the projected element."""
        return 0.25 * np.array([[self.ax + eta * self.cx, self.ay + eta * self.cy],
                                [self.bx + xi * self.cx, self.by + xi * self.cy]])

    def hgrad(self, xi, eta, jdet=None):
        """(h,x̂, h,ŷ) of h = ξη (BL94, eq. 3.26), with det J at the point unless given."""
        j = np.linalg.det(self.jac(xi, eta)) if jdet is None else jdet
        return (self.by * eta - self.ay * xi) / (4 * j), (self.ax * xi - self.bx * eta) / (4 * j)


def edge_row(q, i, j):
    """The edge shear strain rate γIJ = (v̂zJ − v̂zI) + ½(θ̂yI + θ̂yJ)(x̂J − x̂I)
    − ½(θ̂xI + θ̂xJ)(ŷJ − ŷI), as a row on the 24 local velocities."""
    r = np.zeros(24)
    r[6 * j + 2] += 1.0
    r[6 * i + 2] -= 1.0
    dx, dy = q.xh[j] - q.xh[i], q.yh[j] - q.yh[i]
    for k in (i, j):
        r[6 * k + 4] += 0.5 * dx
        r[6 * k + 3] -= 0.5 * dy
    return r


def quad_rows(q, bwc=True):
    """The rate operators; each row acts on the 24 local nodal velocities, ordered
    (v̂x, v̂y, v̂z, θ̂x, θ̂y, θ̂z) per node."""
    dm, kap, bt = np.zeros((3, 24)), np.zeros((3, 24)), np.zeros((2, 24))
    qm, qb, qw = np.zeros((2, 24)), np.zeros((2, 24)), np.zeros(24)
    for i in range(4):
        vx, vy, vz, tx, ty = 6 * i, 6 * i + 1, 6 * i + 2, 6 * i + 3, 6 * i + 4
        dm[0, vx] = dm[2, vy] = q.b1[i]
        dm[1, vy] = dm[2, vx] = q.b2[i]
        kap[0, ty] = q.b1[i]
        kap[1, tx] = -q.b2[i]
        kap[2, ty] = q.b2[i]
        kap[2, tx] = -q.b1[i]
        if bwc:
            kap[0, vx] += q.bc1[i]
            kap[1, vy] += q.bc2[i]
            kap[2, vy] += q.bc1[i]
            kap[2, vx] += q.bc2[i]
        bt[0, vz], bt[0, ty] = q.b1[i], 0.25
        bt[1, vz], bt[1, tx] = q.b2[i], -0.25
        qm[0, vx], qm[0, ty] = q.gam[i], -0.25 * q.zw
        qm[1, vy], qm[1, tx] = q.gam[i], 0.25 * q.zw
        qb[0, tx] = qb[1, ty] = q.gam[i]
        qw[vz] = q.tau[i]
    edge = {name: edge_row(q, i, j) for name, i, j in EDGES}
    qs = np.vstack([4 * (edge["43"] - edge["12"]), 4 * (edge["23"] - edge["14"])])
    return {"dm": dm, "kap": kap, "bt": bt, "qm": qm, "qb": qb, "qs": qs, "qw": qw, "edge": edge}


def mitc_rows(r, xi, eta, jm):
    """Assumed shear (γ̇31, γ̇23) at (ξ, η): the covariant strains interpolated from the edge
    midpoints (Dvorkin and Bathe 1984), transformed with the Jacobian jm."""
    e = r["edge"]
    cov = np.vstack([0.25 * ((1 - eta) * e["12"] + (1 + eta) * e["43"]),
                     0.25 * ((1 - xi) * e["14"] + (1 + xi) * e["23"])])
    return np.linalg.solve(jm, cov)


def drill_projection(q):
    """P = I − s ωᵀ: removes the rigid spin Ω = ½(B1J v̂yJ − B2J v̂xJ) from the in-plane
    nodal velocities (s is the velocity of a unit spin, v̂x = −ŷ, v̂y = x̂)."""
    om, spin = np.zeros(24), np.zeros(24)
    om[1::6] = 0.5 * q.b1
    om[0::6] = -0.5 * q.b2
    spin[0::6] = -q.yh
    spin[1::6] = q.xh
    return np.eye(24) - np.outer(spin, om), om, spin


def fibre_map(q):
    """T = Dz Pf, shell.md's drill treatment of warped elements: Pf removes the rigid spin
    Ω from the in-plane velocities and from the drilling rates (θ̄z = θ̂z − Ω); Dz turns the
    remaining drilling rate into the rate of the tilted fibre, θ̄x = θ̂x + tx θ̄z and
    θ̄y = θ̂y + ty θ̄z."""
    _, om, spin = drill_projection(q)
    rz = spin.copy()
    rz[5::6] = 1.0
    dz = np.eye(24)
    for i in range(4):
        dz[6 * i + 3, 6 * i + 5] = q.tx[i]
        dz[6 * i + 4, 6 * i + 5] = q.ty[i]
    return dz @ (np.eye(24) - np.outer(rz, om))


def orthogonal_projection(q, normals=True):
    """Open point 1, option (d): P = I − R (RᵀR)⁻¹ Rᵀ, where the columns of R are the three
    rigid rotations about the centroid (v̂I = ω × x̂I, θ̂I = ω) and the four nodal drilling
    rotations, about the corner normals (−txI, −tyI, 1) or with normals=False about ê3."""
    xyz = np.column_stack([q.xh, q.yh, q.zh])
    cols = []
    for k in range(3):
        w = np.eye(3)[k]
        v = np.zeros(24)
        for a in range(4):
            v[6 * a:6 * a + 3] = np.cross(w, xyz[a])
            v[6 * a + 3:6 * a + 6] = w
        cols.append(v)
    for a in range(4):
        v = np.zeros(24)
        v[6 * a + 3:6 * a + 6] = [-q.tx[a], -q.ty[a], 1.0] if normals else [0.0, 0.0, 1.0]
        cols.append(v)
    rm = np.column_stack(cols)
    return np.eye(24) - rm @ np.linalg.solve(rm.T @ rm, rm.T)


def drill_map(q, drill):
    """The velocity map in front of the element: "fibre" (shell.md, M2), "spin" (the rigid
    spin removed from the in-plane velocities only), "orth" and "orth-e3" (open point 1,
    option (d), with the drilling axes along the corner normals or along ê3) or "none"."""
    if drill == "fibre":
        return fibre_map(q)
    if drill == "spin":
        return drill_projection(q)[0]
    if drill == "orth":
        return orthogonal_projection(q)
    if drill == "orth-e3":
        return orthogonal_projection(q, normals=False)
    return np.eye(24)


def h_closed(q):
    """Hxx, Hyy, Hxy = ∫ h,x̂², h,ŷ², h,x̂ h,ŷ dA with J ≈ J0 (closed form)."""
    a3 = 3 * q.area
    return ((q.ay**2 + q.by**2) / a3, (q.ax**2 + q.bx**2) / a3,
            -(q.ax * q.ay + q.bx * q.by) / a3)


def h_gauss(q, n, exact_j):
    pts, wts = np.polynomial.legendre.leggauss(n)
    out = np.zeros(3)
    for xi, wi in zip(pts, wts):
        for eta, wj in zip(pts, wts):
            jd = np.linalg.det(q.jac(xi, eta)) if exact_j else q.area / 4
            hx, hy = q.hgrad(xi, eta, jd)
            out += wi * wj * jd * np.array([hx * hx, hy * hy, hx * hy])
    return out


def stab_matrices(q, t, mat):
    """The stabilization stiffness of the generalized strains (BL94, eqs. 5.20 to 5.22 and
    B.11): 2 x 2 membrane and bending matrices and the two shear constants."""
    c = cmat(*mat)
    c1, c2, c3 = c[0, 0], c[0, 1], c[2, 2]
    hxx, hyy, hxy = h_closed(q)
    km = t * np.array([[c1 * hxx + c3 * hyy, (c2 + c3) * hxy],
                       [(c2 + c3) * hxy, c1 * hyy + c3 * hxx]])
    kb = t**3 / 12 * np.array([[c1 * hyy + c3 * hxx, -(c2 + c3) * hxy],
                               [-(c2 + c3) * hxy, c1 * hxx + c3 * hyy]])
    ks = t * KAPPA * c3 / (768 * q.area) * np.array([q.bx**2 + q.by**2, q.ax**2 + q.ay**2])
    return km, kb, ks


def k_fast(q, t, mat, bwc=True, drill="fibre"):
    """Fast mode: one point, BWC, the constant assumed shear and BL94's stabilization."""
    c = cmat(*mat)
    r = quad_rows(q, bwc)
    a = q.area
    g0 = mitc_rows(r, 0.0, 0.0, q.jac(0.0, 0.0))
    km, kb, ks = stab_matrices(q, t, mat)
    k = (a * t * r["dm"].T @ c @ r["dm"] + a * t**3 / 12 * r["kap"].T @ c @ r["kap"]
         + a * t * KAPPA * c[2, 2] * g0.T @ g0
         + r["qm"].T @ km @ r["qm"] + r["qb"].T @ kb @ r["qb"]
         + ks[0] * np.outer(r["qs"][0], r["qs"][0]) + ks[1] * np.outer(r["qs"][1], r["qs"][1]))
    tm = drill_map(q, drill)
    return tm.T @ k @ tm


def acc_point(q, r, xi, eta):
    """The accurate mode's operators at one Gauss point: det J, Dm, κ̇ and the shear."""
    jm = q.jac(xi, eta)
    jd = np.linalg.det(jm)
    hx, hy = q.hgrad(xi, eta, jd)
    qm, qb = r["qm"], r["qb"]
    dm = r["dm"] + np.vstack([hx * qm[0], hy * qm[1], hy * qm[0] + hx * qm[1]])
    kap = r["kap"] + np.vstack([hx * qb[1], -hy * qb[0], hy * qb[1] - hx * qb[0]])
    return jd, dm, kap, mitc_rows(r, xi, eta, jm)


def k_acc(q, t, mat, bwc=True, drill="fibre"):
    """Accurate mode: 2 x 2 Gauss points, MITC4 shear with the Jacobian at each point."""
    c = cmat(*mat)
    r = quad_rows(q, bwc)
    k = np.zeros((24, 24))
    for xi, eta in GAUSS2:
        jd, dm, kap, gs = acc_point(q, r, xi, eta)
        k += jd * (t * dm.T @ c @ dm + t**3 / 12 * kap.T @ c @ kap + t * KAPPA * c[2, 2] * gs.T @ gs)
    tm = drill_map(q, drill)
    return tm.T @ k @ tm


def k_bt(q, t, mat, rm=0.05, rb=0.05, rw=0.05):
    """M1's BT element: BT shear, no BWC, BLT's hourglass control with eq. (B.11)."""
    e, nu = mat
    c = cmat(*mat)
    r = quad_rows(q, bwc=False)
    a = q.area
    bb = float(q.b1 @ q.b1 + q.b2 @ q.b2)
    cm = rm * e * t * a * bb / 8
    cb = rb * e * t**3 * a * bb / 192
    cw = rw * KAPPA * c[2, 2] * t**3 * bb / 12
    qM, qB = 4 * r["qm"], 4 * r["qb"]
    return (a * t * r["dm"].T @ c @ r["dm"] + a * t**3 / 12 * r["kap"].T @ c @ r["kap"]
            + a * t * KAPPA * c[2, 2] * r["bt"].T @ r["bt"]
            + cm * qM.T @ qM + cb * qB.T @ qB + cw * np.outer(r["qw"], r["qw"]))


# ---------------------------------------------------------------------------------------
# The C0 triangle (Belytschko, Stolarski and Carpenter 1984)
# ---------------------------------------------------------------------------------------

class Tri:
    """Frame: ê1 along 1→2, ê3 = x21 × x31 / |..|; local coordinates from the centroid."""

    def __init__(self, x):
        self.x = np.asarray(x, dtype=float)
        x21, x31 = self.x[1] - self.x[0], self.x[2] - self.x[0]
        s3 = np.cross(x21, x31)
        e1 = x21 / np.linalg.norm(x21)
        e3 = s3 / np.linalg.norm(s3)
        self.frame = np.column_stack([e1, np.cross(e3, e1), e3])
        loc = (self.x - self.x.mean(axis=0)) @ self.frame
        xh, yh = loc[:, 0], loc[:, 1]
        self.xh, self.yh = xh, yh
        self.area = 0.5 * float(np.linalg.norm(s3))
        a2 = 2 * self.area
        self.b1 = np.array([yh[1] - yh[2], yh[2] - yh[0], yh[0] - yh[1]]) / a2
        self.b2 = np.array([xh[2] - xh[1], xh[0] - xh[2], xh[1] - xh[0]]) / a2
        self.d = [(xh[(i + 1) % 3] - xh[i], yh[(i + 1) % 3] - yh[i]) for i in range(3)]
        self.edges3d = [float(np.linalg.norm(self.x[(i + 1) % 3] - self.x[i])) for i in range(3)]


def tri_rows(tr):
    """CST membrane, constant curvature, and the shear with the Kirchhoff correction
    (1/12A) Σe (deᵀ K̇ de)(de,y, −de,x) of shell.md."""
    dm, kap, gs = np.zeros((3, 18)), np.zeros((3, 18)), np.zeros((2, 18))
    for i in range(3):
        vx, vy, vz, tx, ty = 6 * i, 6 * i + 1, 6 * i + 2, 6 * i + 3, 6 * i + 4
        dm[0, vx] = dm[2, vy] = tr.b1[i]
        dm[1, vy] = dm[2, vx] = tr.b2[i]
        kap[0, ty] = tr.b1[i]
        kap[1, tx] = -tr.b2[i]
        kap[2, ty] = tr.b2[i]
        kap[2, tx] = -tr.b1[i]
        gs[0, vz], gs[0, ty] = tr.b1[i], 1.0 / 3.0
        gs[1, vz], gs[1, tx] = tr.b2[i], -1.0 / 3.0
    for dx, dy in tr.d:
        quad = dx * dx * kap[0] + dy * dy * kap[1] + dx * dy * kap[2]
        gs[0] += dy * quad / (12 * tr.area)
        gs[1] -= dx * quad / (12 * tr.area)
    return {"dm": dm, "kap": kap, "gs": gs}


def k_tri(tr, t, mat):
    c = cmat(*mat)
    r = tri_rows(tr)
    a = tr.area
    return (a * t * r["dm"].T @ c @ r["dm"] + a * t**3 / 12 * r["kap"].T @ c @ r["kap"]
            + a * t * KAPPA * c[2, 2] * r["gs"].T @ r["gs"])


def tri_shear_nodal_form(tr, v):
    """shell.md's triangle shear by its nodal form: the linear part plus (B1·q, B2·q) with
    qI = ½ x̂Iᵀ K̇ x̂I (x̂I from the centroid), minus the interpolation error that a quadratic
    w with its Kirchhoff rotations puts into B·w. The compact form's edge sum equals it for
    any constant K̇ (divergence theorem, Simpson's rule on each edge)."""
    r = tri_rows(tr)
    kx, ky, kxy = r["kap"] @ v
    q = 0.5 * (kx * tr.xh**2 + kxy * tr.xh * tr.yh + ky * tr.yh**2)
    vz, tx, ty = v[2::6], v[3::6], v[4::6]
    return np.array([tr.b1 @ vz + ty.sum() / 3 + tr.b1 @ q, tr.b2 @ vz - tx.sum() / 3 + tr.b2 @ q])


def tri_shear_matrix_form(tr, v):
    """The compact form written out by hand in the frame with node 1 at the origin and x̂
    along 1→2: nodes (0, 0), (x2, 0), (x3, y3), 2A = x2 y3. It acts on the deformational
    rotations θdef = θ − θrig, where θrig = (w,ŷ, −w,x̂) is the rotation of the plane through
    the three deflections, so that B1·w = −θy_rig and B2·w = θx_rig turn the linear part into
    (⅓ Σ θdef_y, −⅓ Σ θdef_x); κ̇ does not see θrig (Σ B = 0). With B1 = (−y3, y3, 0)/(x2 y3)
    and B2 = (x3 − x2, −x3, x2)/(x2 y3), and the edges (x2, 0), (x3 − x2, y3), (−x3, −y3),
    the edge sum gives
        γx = ⅓ Σ θdef_y + (κx (x2 − 2 x3) − κxy y3) / 6
        γy = −⅓ Σ θdef_x − (3 κx x3 (x2 − x3) / y3 − κy y3 + κxy (x2 − 2 x3)) / 6,
    with κx = (θy2 − θy1)/x2, κy = −((x3 − x2) θx1 − x3 θx2 + x2 θx3)/(x2 y3) and
    κxy = ((x3 − x2) θy1 − x3 θy2 + x2 θy3 + y3 (θx1 − θx2))/(x2 y3) of θdef. The rows below
    collect the coefficients of (θx1, θy1, θx2, θy2, θx3, θy3) over 6 x2 y3. This checks the
    frame, B and the algebra of the compact form, not the form itself: the nodal form and the
    Kirchhoff and constant-shear checks do that."""
    x2, x3 = tr.xh[1] - tr.xh[0], tr.xh[2] - tr.xh[0]
    y3 = tr.yh[2] - tr.yh[0]
    vz, tx, ty = v[2::6], v[3::6], v[4::6]
    ty_r = (vz[0] - vz[1]) / x2
    tx_r = ((vz[2] - vz[0]) * x2 - (vz[1] - vz[0]) * x3) / (x2 * y3)
    th = np.empty(6)
    th[0::2], th[1::2] = tx - tx_r, ty - ty_r
    m = np.array([[-y3**2, y3 * (2 * x2 + x3), y3**2, y3 * (3 * x2 - x3), 0.0, x2 * y3],
                  [y3 * (x3 - 2 * x2), x2**2 - x3**2, -y3 * (x2 + x3), x3 * (x3 - 2 * x2),
                   -3 * x2 * y3, x2 * (2 * x3 - x2)]])
    return m @ th / (6 * x2 * y3)


# ---------------------------------------------------------------------------------------
# Rates and nodal forces written out from shell.md's formulas (not from the rate rows), and
# the step of FS-105's procedure from the unstressed state
# ---------------------------------------------------------------------------------------

def treated(q, v):
    """shell.md's drill treatment by its formulas: (v̄x, v̄y, v̂z, θ̄x, θ̄y, θ̄z) per node."""
    vx, vy, vz, thx, thy, thz = (v[k::6] for k in range(6))
    om = 0.5 * (q.b1 @ vy - q.b2 @ vx)
    tz = thz - om
    return vx + om * q.yh, vy - om * q.xh, vz, thx + q.tx * tz, thy + q.ty * tz, tz


def gauss_geometry(q):
    """(ξg, ηg, J, det J, h,x̂, h,ŷ) at the 2 x 2 Gauss points of the configuration of q."""
    out = []
    for xi, eta in GAUSS2:
        jm = q.jac(xi, eta)
        jd = np.linalg.det(jm)
        out.append((xi, eta, jm, jd, *q.hgrad(xi, eta, jd)))
    return out


def rates_by_formulas(q, v):
    """The fast mode's centre and generalized rates and the accurate mode's rates at the
    Gauss points, from the local velocities v, by the formulas of shell.md's M2 sections."""
    vx, vy, vz, thx, thy, _ = treated(q, v)
    dm0 = np.array([q.b1 @ vx, q.b2 @ vy, q.b2 @ vx + q.b1 @ vy])
    k0 = np.array([q.b1 @ thy + q.bc1 @ vx, -q.b2 @ thx + q.bc2 @ vy,
                   q.b2 @ thy - q.b1 @ thx + q.bc1 @ vy + q.bc2 @ vx])
    g = {}
    for name, i, j in EDGES:
        dx, dy = q.xh[j] - q.xh[i], q.yh[j] - q.yh[i]
        g[name] = vz[j] - vz[i] + 0.5 * (thy[i] + thy[j]) * dx - 0.5 * (thx[i] + thx[j]) * dy
    g0 = np.linalg.solve(q.jac(0.0, 0.0), [0.25 * (g["12"] + g["43"]), 0.25 * (g["14"] + g["23"])])
    qm = np.array([q.gam @ vx - 0.25 * q.zw * thy.sum(), q.gam @ vy + 0.25 * q.zw * thx.sum()])
    qb = np.array([q.gam @ thx, q.gam @ thy])
    qs = np.array([4 * (g["43"] - g["12"]), 4 * (g["23"] - g["14"])])
    pts = []
    for xi, eta, jm, jd, hx, hy in gauss_geometry(q):
        dm = dm0 + np.array([hx * qm[0], hy * qm[1], hy * qm[0] + hx * qm[1]])
        kap = k0 + np.array([hx * qb[1], -hy * qb[0], hy * qb[1] - hx * qb[0]])
        gs = np.linalg.solve(jm, [0.25 * ((1 - eta) * g["12"] + (1 + eta) * g["43"]),
                                  0.25 * ((1 - xi) * g["14"] + (1 + xi) * g["23"])])
        pts.append((dm, kap, gs))
    return {"dm": dm0, "kap": k0, "g0": g0, "qm": qm, "qb": qb, "qs": qs, "pts": pts}


def forces_by_formulas(q, kind, res):
    """Local nodal forces (24) at the configuration of q by shell.md's printed lists: "The
    fast mode" or "The accurate mode", with the forces of "Physical stabilization" and the
    edge rule of "Assumed transverse shear", then the transpose of the drill treatment.
    res: fast mode f, m, fs (= t σ31, t σ23), Qm, Qb, Qs; accurate mode f, m, fs per point."""
    s = dict.fromkeys(("12", "43", "14", "23"), 0.0)
    if kind == "fast":
        ff, mm, qm, qb = q.area * res["f"], q.area * res["m"], res["Qm"], res["Qb"]
        g1, g2 = q.area * KAPPA * np.linalg.solve(q.jac(0.0, 0.0).T, res["fs"])
        s["12"] += g1 / 4 - 4 * res["Qs"][0]
        s["43"] += g1 / 4 + 4 * res["Qs"][0]
        s["14"] += g2 / 4 - 4 * res["Qs"][1]
        s["23"] += g2 / 4 + 4 * res["Qs"][1]
    else:
        ff, mm, qm, qb = np.zeros(3), np.zeros(3), np.zeros(2), np.zeros(2)
        for (xi, eta, jm, jd, hx, hy), f, m, fs in zip(gauss_geometry(q), res["f"], res["m"], res["fs"]):
            ff += jd * f
            mm += jd * m
            qm += jd * np.array([f[0] * hx + f[2] * hy, f[1] * hy + f[2] * hx])
            qb += jd * np.array([m[1] * hy + m[2] * hx, -(m[0] * hx + m[2] * hy)])
            g1, g2 = jd * KAPPA * np.linalg.solve(jm.T, fs)
            s["12"] += 0.25 * (1 - eta) * g1
            s["43"] += 0.25 * (1 + eta) * g1
            s["14"] += 0.25 * (1 - xi) * g2
            s["23"] += 0.25 * (1 + xi) * g2
    fx = q.b1 * ff[0] + q.b2 * ff[2] - (q.bc1 * mm[0] + q.bc2 * mm[2]) + q.gam * qm[0]
    fy = q.b2 * ff[1] + q.b1 * ff[2] - (q.bc2 * mm[1] + q.bc1 * mm[2]) + q.gam * qm[1]
    mx = q.b2 * mm[1] + q.b1 * mm[2] + q.gam * qb[0] + 0.25 * q.zw * qm[1]
    my = -(q.b1 * mm[0] + q.b2 * mm[2]) + q.gam * qb[1] - 0.25 * q.zw * qm[0]
    fz = np.zeros(4)
    for name, i, j in EDGES:
        dx, dy = q.xh[j] - q.xh[i], q.yh[j] - q.yh[i]
        fz[j] += s[name]
        fz[i] -= s[name]
        my[[i, j]] += 0.5 * s[name] * dx
        mx[[i, j]] -= 0.5 * s[name] * dy
    mz = q.tx * mx + q.ty * my
    mtot = np.sum(q.xh * fy - q.yh * fx) + np.sum(mz)
    out = np.zeros(24)
    out[0::6], out[1::6] = fx + 0.5 * q.b2 * mtot, fy - 0.5 * q.b1 * mtot
    out[2::6], out[3::6], out[4::6], out[5::6] = fz, mx, my, mz
    return out


def tri_forces(tr, res):
    """The triangle's local nodal forces (18): the constant part's membrane and bending forces
    with the triangle's B, and the shear forces A κ Sᵀ (f̂31, f̂23)."""
    ff, mm = tr.area * res["f"], tr.area * res["m"]
    out = np.zeros(18)
    out[0::6], out[1::6] = tr.b1 * ff[0] + tr.b2 * ff[2], tr.b2 * ff[1] + tr.b1 * ff[2]
    out[3::6], out[4::6] = tr.b2 * mm[1] + tr.b1 * mm[2], -(tr.b1 * mm[0] + tr.b2 * mm[2])
    return out + tr.area * KAPPA * tri_rows(tr)["gs"].T @ res["fs"]


def step_forces(kind, x0, u, t, mat):
    """One step of FS-105's procedure from the unstressed state, as shell.md prescribes it:
    the global nodal increment u (per node a translation and a rotation) over Δt = 1, the rates
    at the midpoint configuration, elastic resultants from zero, the forces at x_{n+1} by the
    printed formulas, then global. t stays constant: its change would enter the forces at
    second order in u. Returns the global nodal forces, the rates (Dm, κ̇, γ̇) at the sampling
    points and the midpoint element."""
    n = len(x0)
    du = np.asarray(u, float).reshape(n, 6)
    x_mid, x_end = x0 + 0.5 * du[:, :3], x0 + du[:, :3]
    c = cmat(*mat)
    cls = Tri if n == 3 else Quad
    e_mid, e_end = cls(x_mid), cls(x_end)
    v = np.concatenate([np.concatenate([e_mid.frame.T @ du[a, :3], e_mid.frame.T @ du[a, 3:]])
                        for a in range(n)])
    if n == 3:
        r = tri_rows(e_mid)
        pts = [(r["dm"] @ v, r["kap"] @ v, r["gs"] @ v)]
    else:
        rt = rates_by_formulas(e_mid, v)
        pts = [(rt["dm"], rt["kap"], rt["g0"])] if kind == "fast" else rt["pts"]
    res = [{"f": t * c @ dm, "m": -(t**3 / 12) * c @ kap, "fs": t * c[2, 2] * gs} for dm, kap, gs in pts]
    if n == 3:
        fl = tri_forces(e_end, res[0])
    elif kind == "fast":
        km, kb, ks = stab_matrices(e_mid, t, mat)
        fl = forces_by_formulas(e_end, "fast", {**res[0], "Qm": km @ rt["qm"], "Qb": kb @ rt["qb"],
                                                "Qs": ks * rt["qs"]})
    else:
        fl = forces_by_formulas(e_end, "acc", {k: [p[k] for p in res] for k in ("f", "m", "fs")})
    f = np.zeros(6 * n)
    for a in range(n):
        f[6 * a:6 * a + 3] = e_end.frame @ fl[6 * a:6 * a + 3]
        f[6 * a + 3:6 * a + 6] = e_end.frame @ fl[6 * a + 3:6 * a + 6]
    return f, pts, e_mid


def fd_stiffness(coords, elems, kind, t, mat, eps):
    """The linear stiffness of a mesh column by column, by central differences of step_forces
    for the increments ±eps on one nodal component, element by element."""
    n = len(coords)
    k = np.zeros((6 * n, 6 * n))
    for e in elems:
        xe = coords[e]
        dofs = [6 * a + d for a in e for d in range(6)]
        for j in range(len(dofs)):
            u = np.zeros(len(dofs))
            u[j] = eps
            fp = step_forces(kind, xe, u, t, mat)[0]
            fm = step_forces(kind, xe, -u, t, mat)[0]
            k[dofs, dofs[j]] += (fp - fm) / (2 * eps)
    return k


# ---------------------------------------------------------------------------------------
# Meshes
# ---------------------------------------------------------------------------------------

def element(kind, xe, t, mat, **kw):
    """The element's global stiffness, its geometry object and its lumped nodal mass and
    rotary inertia."""
    if len(xe) == 3:
        el = Tri(xe)
        kl = k_tri(el, t, mat)
        alpha = max(t * t / 12, ALPHA_TRI * el.area)
    else:
        el = Quad(xe)
        kl = {"fast": k_fast, "acc": k_acc, "bt": k_bt}[kind](el, t, mat, **kw)
        alpha = max(t * t / 12, el.area / 8)
    n = len(xe)
    tm = np.zeros((6 * n, 6 * n))
    for i in range(n):
        tm[6 * i:6 * i + 3, 6 * i:6 * i + 3] = el.frame.T
        tm[6 * i + 3:6 * i + 6, 6 * i + 3:6 * i + 6] = el.frame.T
    m = RHO * t * el.area / n
    return tm.T @ kl @ tm, el, m, alpha * m, tm


def assemble(coords, elems, kind, t, mat, **kw):
    n = len(coords)
    k = np.zeros((6 * n, 6 * n))
    mass = np.zeros(6 * n)
    els = []
    for e in elems:
        ke, el, m, inertia, tm = element(kind, coords[e], t, mat, **kw)
        dofs = [6 * a + d for a in e for d in range(6)]
        k[np.ix_(dofs, dofs)] += ke
        for a in e:
            mass[6 * a:6 * a + 3] += m
            mass[6 * a + 3:6 * a + 6] += inertia
        els.append((el, tm, dofs))
    return k, mass, els


def rigid_and_drill(el, x, fibre=False):
    """The six rigid-body vectors and the nodal drilling vectors, global: rotations about ê3,
    or with fibre=True about the quadrilateral's corner normals (−txI, −tyI, 1)."""
    n = len(x)
    xc = x.mean(axis=0)
    vecs = []
    for k in range(3):
        v = np.zeros(6 * n)
        v[k::6] = 1.0
        vecs.append(v)
    for k in range(3):
        w = np.eye(3)[k]
        v = np.zeros(6 * n)
        for a in range(n):
            v[6 * a:6 * a + 3] = np.cross(w, x[a] - xc)
            v[6 * a + 3:6 * a + 6] = w
        vecs.append(v)
    drills = []
    for a in range(n):
        v = np.zeros(6 * n)
        axis = np.array([-el.tx[a], -el.ty[a], 1.0]) if fibre else np.array([0.0, 0.0, 1.0])
        v[6 * a + 3:6 * a + 6] = el.frame @ axis
        drills.append(v)
    return vecs, drills


# ---------------------------------------------------------------------------------------
# 1. Reference element: geometry, BWC vectors, H integrals, stabilization constants
# ---------------------------------------------------------------------------------------

def bwc_by_derivation(q):
    """Bc from shell.md's derivation in 30 digits: fibres along the first-order normals of the
    warped mid-surface ẑ = zw ξη; the Jacobian at height ẑ is J0 + ẑ J′ with the matrix
    J′ = −zw ∂(∇h)/∂(ξ, η); keep adj(J′)/det J0 (BWC neglect the ẑ-dependence of det J). ∇h
    comes from the inverse of the bilinear map, not from BL94's eq. (3.26)."""
    xh = [mp.mpf(float(v)) for v in q.xh]
    yh = [mp.mpf(float(v)) for v in q.yh]
    xi_n, eta_n = [-1, 1, 1, -1], [-1, -1, 1, 1]
    zw = mp.mpf(q.zw)

    def jmat(xi, eta):
        x_xi = sum(xi_n[i] * (1 + eta_n[i] * eta) * xh[i] for i in range(4)) / 4
        x_eta = sum(eta_n[i] * (1 + xi_n[i] * xi) * xh[i] for i in range(4)) / 4
        y_xi = sum(xi_n[i] * (1 + eta_n[i] * eta) * yh[i] for i in range(4)) / 4
        y_eta = sum(eta_n[i] * (1 + xi_n[i] * xi) * yh[i] for i in range(4)) / 4
        return x_xi, y_xi, x_eta, y_eta

    def grad_h(xi, eta):
        x_xi, y_xi, x_eta, y_eta = jmat(xi, eta)
        det = x_xi * y_eta - x_eta * y_xi
        xi_x, xi_y = y_eta / det, -x_eta / det
        eta_x, eta_y = -y_xi / det, x_xi / det
        return xi_x * eta + xi * eta_x, xi_y * eta + xi * eta_y

    jp = [[-zw * mp.diff(lambda s: grad_h(s, 0)[0], 0), -zw * mp.diff(lambda s: grad_h(s, 0)[1], 0)],
          [-zw * mp.diff(lambda s: grad_h(0, s)[0], 0), -zw * mp.diff(lambda s: grad_h(0, s)[1], 0)]]
    x_xi, y_xi, x_eta, y_eta = jmat(0, 0)
    det0 = x_xi * y_eta - x_eta * y_xi
    adj = [[jp[1][1], -jp[0][1]], [-jp[1][0], jp[0][0]]]
    bc1 = [(adj[0][0] * xi_n[i] / 4 + adj[0][1] * eta_n[i] / 4) / det0 for i in range(4)]
    bc2 = [(adj[1][0] * xi_n[i] / 4 + adj[1][1] * eta_n[i] / 4) / det0 for i in range(4)]
    return bc1, bc2


def section_reference():
    print("== 1. Reference element (shell.md#reference-values): M2 geometry, BWC, H, stabilization")
    q = Quad(REF_QUAD)
    close_all("frame is the identity", q.frame, np.eye(3), rel=1e-15, floor=1.0)
    print(f"  zw = {q.zw:.15g}, A = {q.area:.15g}, A/4 = {q.area / 4:.15g}")
    print(f"  (ξ·x̂), (ξ·ŷ) = {q.ax:.15g}, {q.ay:.15g};  (η·x̂), (η·ŷ) = {q.bx:.15g}, {q.by:.15g};"
          f"  (h·x̂), (h·ŷ) = {q.cx:.15g}, {q.cy:.15g}")
    close("4 A = (ξ·x̂)(η·ŷ) − (ξ·ŷ)(η·x̂)", q.ax * q.by - q.ay * q.bx, 4 * q.area)
    j1, j2 = (q.ax * q.cy - q.ay * q.cx) / 16, (q.cx * q.by - q.cy * q.bx) / 16
    print(f"  det J = A/4 + j1 ξ + j2 η with the scalars j1 = {j1:.15g}, j2 = {j2:.15g}")
    for xi, eta in ((0.3, -0.7), (-0.9, 0.4)):
        close(f"det J({xi}, {eta}) linear", np.linalg.det(q.jac(xi, eta)),
              q.area / 4 + j1 * xi + j2 * eta)
    print(f"  γ = τ/4 = {fmt(q.gam)};  Σ γI hI = {q.gam @ HV:.15g}")
    close("γ·h = 1", q.gam @ HV, 1.0)
    close("zγ = γI ẑI equals zw (BL94 eq. 3.30)", q.gam @ q.zh, q.zw)
    # BWC vectors, four ways
    a2 = q.area**2
    bc1_compact = q.zw / a2 * (q.ax * ETA + q.bx * XI)
    bc2_compact = q.zw / a2 * (q.ay * ETA + q.by * XI)
    perm1, perm2 = [1, 0, 3, 2], [3, 2, 1, 0]
    bc1_bl94 = 4 * q.zw / q.area * q.b2[perm1]
    bc2_bl94 = 4 * q.zw / q.area * q.b1[perm2]
    d1, d2 = bwc_by_derivation(q)
    for name, a, b in (("Bc1 (30b) vs compact", q.bc1, bc1_compact),
                       ("Bc2 (30b) vs compact", q.bc2, bc2_compact),
                       ("Bc1 (30b) vs BL94 (3.34)", q.bc1, bc1_bl94),
                       ("Bc2 (30b) vs BL94 (3.34)", q.bc2, bc2_bl94),
                       ("Bc1 (30b) vs derivation", q.bc1, [float(v) for v in d1]),
                       ("Bc2 (30b) vs derivation", q.bc2, [float(v) for v in d2])):
        close_all(name, a, b, rel=1e-14)
    print(f"  Bc1 = {fmt(q.bc1)}")
    print(f"  Bc2 = {fmt(q.bc2)}")
    print("    (eq. 30b of BWC = BL94 eq. 3.34 = shell.md's compact form = the derivation in 30 digits)")
    check("Bc · h = 0 and Σ Bc = 0", max(abs(q.bc1 @ HV), abs(q.bc2 @ HV), abs(q.bc1.sum()),
                                           abs(q.bc2.sum())) < 1e-15)
    # The decomposition N_I,x = b_xI + h,x γI against the exact bilinear derivatives
    worst = 0.0
    for xi, eta in GAUSS2 + ((0.37, -0.81),):
        jm = q.jac(xi, eta)
        dn = np.linalg.solve(jm, np.vstack([0.25 * XI * (1 + ETA * eta), 0.25 * ETA * (1 + XI * xi)]))
        hx, hy = q.hgrad(xi, eta)
        worst = max(worst, np.max(np.abs(dn[0] - (q.b1 + hx * q.gam))),
                    np.max(np.abs(dn[1] - (q.b2 + hy * q.gam))))
    check(f"N_I,x = b_xI + h,x γI exactly ({worst:.1e})", worst < 1e-14)
    print(f"  NI,x̂ = B1I + h,x̂ γI and NI,ŷ = B2I + h,ŷ γI hold to {worst:.0e} (BL94 eqs. 3.25, 3.26)")
    # H integrals
    hc = np.array(h_closed(q))
    close_all("H closed form vs 2x2 Gauss with J0", hc, h_gauss(q, 2, False), rel=1e-14)
    hx40 = h_gauss(q, 40, True)

    def hexact(k):
        def f(xi, eta):
            xi, eta = mp.mpf(xi), mp.mpf(eta)
            jd = (mp.mpf(q.area) / 4 + mp.mpf(j1) * xi + mp.mpf(j2) * eta)
            hx = (mp.mpf(q.by) * eta - mp.mpf(q.ay) * xi) / (4 * jd)
            hy = (mp.mpf(q.ax) * xi - mp.mpf(q.bx) * eta) / (4 * jd)
            return [hx * hx, hy * hy, hx * hy][k] * jd
        return mp.quad(f, [-1, 1], [-1, 1])

    hmp = [hexact(k) for k in range(3)]
    close_all("H exact J: 40x40 Gauss vs mpmath", hx40, [float(v) for v in hmp], rel=1e-12)
    h2 = h_gauss(q, 2, True)
    print(f"  Hxx, Hyy, Hxy (J0, closed form) = {fmt(hc)}")
    print(f"  with the exact Jacobian           = {fmt(hx40, 12)}  (2x2 Gauss: {fmt(h2, 12)})")
    print(f"  relative differences exact/J0 − 1 = {fmt(hx40 / hc - 1, 3)}")
    # Stabilization constants at t = 1 mm
    km, kb, ks = stab_matrices(q, 1.0, STEEL)
    print("  stabilization at t = 1 mm (E = 207000, ν = 0.28, κ = 5/6):")
    print(f"    membrane Km = t[[C1Hxx + C3Hyy, (C2 + C3)Hxy], [., C1Hyy + C3Hxx]] = {fmt(km)} N/mm")
    print(f"    bending  Kb = (t³/12)[[C1Hyy + C3Hxx, −(C2 + C3)Hxy], [., C1Hxx + C3Hyy]] = {fmt(kb)} N mm")
    print(f"    shear    ksx, ksy = t κG ((η·x̂)² + (η·ŷ)², (ξ·x̂)² + (ξ·ŷ)²)/(768 A) = {fmt(ks)} N/mm")
    c5 = 1.0 / (256 * q.area) * KAPPA * G * (q.by**2 + q.bx**2)
    c6 = 1.0 / (256 * q.area) * KAPPA * G * (q.ay**2 + q.ax**2)
    close("ksx = C5/3 (BL94 eq. B.11b)", ks[0], c5 / 3)
    close("ksy = C6/3 (BL94 eq. B.11c)", ks[1], c6 / 3)
    km8, kb8, ks8 = stab_matrices(q, 0.8, STEEL)
    print(f"  at t = 0.8 mm: Km = {fmt(km8)}, Kb = {fmt(kb8)}, ksx, ksy = {fmt(ks8)}")
    # Quadrature of the nonconstant fields (second way for the stabilization stiffness)
    r = quad_rows(q)
    c = cmat(*STEEL)
    kq = np.zeros((24, 24))
    j0 = q.area / 4
    pts, wts = np.polynomial.legendre.leggauss(2)
    for xi, wi in zip(pts, wts):
        for eta, wj in zip(pts, wts):
            hx, hy = q.hgrad(xi, eta, j0)
            qm, qb, qs = r["qm"], r["qb"], r["qs"]
            dmh = np.vstack([hx * qm[0], hy * qm[1], hy * qm[0] + hx * qm[1]])
            kh = np.vstack([hx * qb[1], -hy * qb[0], hy * qb[1] - hx * qb[0]])
            gh = (eta / (16 * q.area) * np.outer([q.by, -q.bx], qs[0])
                  + xi / (16 * q.area) * np.outer([-q.ay, q.ax], qs[1]))
            kq += wi * wj * j0 * (dmh.T @ c @ dmh + kh.T @ c @ kh / 12 + KAPPA * G * gh.T @ gh)
    kgen = (r["qm"].T @ km @ r["qm"] + r["qb"].T @ kb @ r["qb"]
            + ks[0] * np.outer(r["qs"][0], r["qs"][0]) + ks[1] * np.outer(r["qs"][1], r["qs"][1]))
    close_all("stabilization stiffness: generalized forces vs quadrature", kgen, kq, rel=1e-13)
    print("  the stabilization stiffness from the generalized forces equals quadrature of the")
    print("  nonconstant fields (2x2 Gauss, J0) to 1e-13")
    return q


# ---------------------------------------------------------------------------------------
# 2. Drill projection and the unit values of the rates
# ---------------------------------------------------------------------------------------

def section_projection(q):
    print("\n== 2. BWC curvature, rigid motion and the drill treatment")
    r = quad_rows(q)
    _, om, spin = drill_projection(q)
    tmap = fibre_map(q)
    # rigid modes in the element frame
    xyz = np.column_stack([q.xh, q.yh, q.zh])
    # The fibre tilts against the corner normals (x_I+1 − x_I) × (x_I−1 − x_I)
    worst = 0.0
    for i in range(4):
        n = np.cross(xyz[(i + 1) % 4] - xyz[i], xyz[(i + 3) % 4] - xyz[i])
        worst = max(worst, abs(q.tx[i] + n[0] / n[2]), abs(q.ty[i] + n[1] / n[2]))
    check(f"fibre tilts = corner normals ({worst:.1e})", worst < 1e-14)
    print(f"  fibre tilts tI = zw ∇h(ξI, ηI), with det J at the corner = {fmt(q.jc)}:")
    print(f"    tx = {fmt(q.tx)}")
    print(f"    ty = {fmt(q.ty)}")
    print(f"    equal to −(nx, ny)/nz of the corner normals (x_I+1 − x_I) × (x_I−1 − x_I) to {worst:.0e}")

    def rigid(w, v0):
        v = np.zeros(24)
        for a in range(4):
            v[6 * a:6 * a + 3] = v0 + np.cross(w, xyz[a])
            v[6 * a + 3:6 * a + 6] = w
        return v

    spin_v = rigid(np.array([0.0, 0.0, 1.0]), np.zeros(3))
    k_spin = r["kap"] @ spin_v
    a2 = q.area**2
    s1 = q.ax * q.by + q.ay * q.bx
    closed = q.zw / a2 * np.array([-s1, s1, 2 * (q.ax * q.bx - q.ay * q.by)])
    close_all("BWC curvature of a unit spin vs closed form", k_spin, closed, rel=1e-14)
    print(f"  unit spin ω̂z = 1 without the drill treatment: κ̇ = {fmt(k_spin)} 1/(mm s)")
    print("    = (zw/A²)(−s, s, 2((ξ·x̂)(η·x̂) − (ξ·ŷ)(η·ŷ))), s = (ξ·x̂)(η·ŷ) + (ξ·ŷ)(η·x̂)")
    # The same curvature is minus that of the fibres' drilling rates with the tilts at J0:
    # the BWC term and the fibre term are the two first-order halves of one correction.
    t0x = q.zw * (q.by * ETA - q.ay * XI) / q.area
    t0y = q.zw * (q.ax * XI - q.bx * ETA) / q.area
    k_tilt = np.array([q.b1 @ t0y, -q.b2 @ t0x, q.b2 @ t0y - q.b1 @ t0x])
    close_all("BWC curvature of a spin = −curvature of the J0 fibre tilts", k_spin, -k_tilt, rel=1e-13)
    print("    = −(B1·t0y, −B2·t0x, B2·t0y − B1·t0x) with the tilts t0 at J0 (checked)")
    gauss_ops = [acc_point(q, r, xi, eta) for xi, eta in GAUSS2]
    g0 = mitc_rows(r, 0.0, 0.0, q.jac(0.0, 0.0))
    for name, w, v0 in (("spin", [0, 0, 1.0], [0, 0, 0]), ("rotation about x̂", [1.0, 0, 0], [0, 0, 0]),
                        ("rotation about ŷ", [0, 1.0, 0], [0, 0, 0]),
                        ("translation", [0, 0, 0], [0.3, -0.2, 0.5]),
                        ("general", [0.003, 0.01, 0.02], [0.5, -0.2, 0.1])):
        v = tmap @ rigid(np.array(w, float), np.array(v0, float))
        rates = np.concatenate([r["dm"] @ v, r["kap"] @ v, g0 @ v, r["qm"] @ v, r["qb"] @ v,
                                r["qs"] @ v] + [m @ v for _, dmg, kg, gg in gauss_ops
                                                for m in (dmg, kg, gg)])
        check(f"rigid {name}: all rates zero after the drill treatment ({np.max(np.abs(rates)):.1e})",
              np.max(np.abs(rates)) < 1e-14)
        if name != "spin":
            raw = rigid(np.array(w, float), np.array(v0, float))
            rates_raw = np.concatenate([r["kap"] @ raw, r["qm"] @ raw])
            if name != "general":
                check(f"rigid {name}: BWC and warping terms zero without projection",
                      np.max(np.abs(rates_raw)) < 1e-14)
    print("  after the drill treatment, every rate (Dm, κ̇, γ̇, q̇m, q̇b, q̇s, and the accurate mode's")
    print("  rates at the four Gauss points) of the six rigid modes is zero to 1e-14; without it only")
    print("  the spin gives a nonzero rate (the curvature above)")
    rng = np.random.default_rng(210)
    rz = spin.copy()
    rz[5::6] = 1.0
    pf = np.eye(24) - np.outer(rz, om)
    worst = 0.0
    for _ in range(200):
        v = rng.normal(size=24)
        fb = rng.normal(size=24)
        fb[5::6] = 0.0  # the element itself has no drilling moment
        tv = tmap @ v
        # θ̄ by shell.md's formulas
        omega = 0.5 * (q.b1 @ v[1::6] - q.b2 @ v[0::6])
        thz = v[5::6] - omega
        worst = max(worst, np.max(np.abs(pf @ pf - pf)), abs(om @ (pf @ v)),
                    np.max(np.abs(tv[0::6] - (v[0::6] + omega * q.yh))),
                    np.max(np.abs(tv[1::6] - (v[1::6] - omega * q.xh))),
                    np.max(np.abs(tv[3::6] - (v[3::6] + q.tx * thz))),
                    np.max(np.abs(tv[4::6] - (v[4::6] + q.ty * thz))),
                    np.max(np.abs(tv[5::6] - thz)), np.max(np.abs(r["dm"] @ tv - r["dm"] @ v)))
        # nodal forces by shell.md's formulas: mz = tx mx + ty my, then the moment balance
        f = tmap.T @ fb
        mz = q.tx * fb[3::6] + q.ty * fb[4::6]
        mtot = np.sum(q.xh * fb[1::6] - q.yh * fb[0::6]) + np.sum(mz)
        worst = max(worst, np.max(np.abs(f[0::6] - (fb[0::6] + 0.5 * mtot * q.b2))),
                    np.max(np.abs(f[1::6] - (fb[1::6] - 0.5 * mtot * q.b1))),
                    np.max(np.abs(f[2::6] - fb[2::6])), np.max(np.abs(f[3::6] - fb[3::6])),
                    np.max(np.abs(f[4::6] - fb[4::6])), np.max(np.abs(f[5::6] - mz)),
                    abs(f @ v - fb @ tv),
                    abs(np.sum(q.xh * f[1::6] - q.yh * f[0::6]) + np.sum(f[5::6])))
    # a nodal rotation about the fibre (corner normal) is invisible to the element
    for i in range(4):
        u = np.zeros(24)
        u[6 * i + 3:6 * i + 6] = [-q.tx[i], -q.ty[i], 1.0]
        worst = max(worst, np.max(np.abs(np.delete(tmap @ u, np.arange(5, 24, 6)))))
    check(f"drill treatment identities ({worst:.1e})", worst < 1e-12)
    print(f"  200 random velocities and forces: Pf² = Pf, Ω(Pf v) = 0, T v and Tᵀ f̄ as shell.md writes")
    print(f"  them, Dm unchanged, power kept, zero moment about ẑ (drilling moments included), and a")
    print(f"  nodal rotation about the corner normal invisible to the element, all to {worst:.0e}")
    # Unit values for the test velocity
    v = TEST_V
    tv = tmap @ v
    omega = om @ v
    print(f"  test velocity of shell.md (v̂, θ̂ per node): Ω = {omega:.15g}")
    print(f"    after the drill treatment: θ̄z = θ̂z − Ω = {fmt(tv[5::6])}")
    print(f"      θ̄x = {fmt(tv[3::6])}")
    print(f"      θ̄y = {fmt(tv[4::6])}")
    print(f"    Dm = {fmt(r['dm'] @ v)}")
    print(f"    κ̇ (BWC and drill treatment) = {fmt(r['kap'] @ tv)}")
    print(f"    κ̇ without the BWC terms and without the drill treatment = {fmt(quad_rows(q, False)['kap'] @ v)}")
    print(f"    γ̇ (assumed, constant part) = {fmt(g0 @ tv)}")
    print(f"    γ̇ (BT, M1, no drill treatment) = {fmt(r['bt'] @ v)}")
    print(f"    q̇m = {fmt(r['qm'] @ tv)}, q̇b = {fmt(r['qb'] @ tv)}, q̇s = {fmt(r['qs'] @ tv)}")
    print(f"    edge strains γ12, γ43, γ14, γ23 = {fmt([r['edge'][k] @ tv for k in ('12', '43', '14', '23')])}")
    jd, dmg, kg, gg = gauss_ops[0]
    hx, hy = q.hgrad(*GAUSS2[0])
    print(f"    accurate mode, Gauss point 1 (ξ, η) = (−1/√3, −1/√3): det J = {jd:.15g},"
          f" (h,x̂, h,ŷ) = {fmt([hx, hy])}")
    print(f"      Dm = {fmt(dmg @ tv)}")
    print(f"      κ̇ = {fmt(kg @ tv)}")
    print(f"      γ̇ = {fmt(gg @ tv)}")
    # second way: the Gauss-point rates from the exact bilinear derivatives where they apply
    nder = np.linalg.solve(q.jac(*GAUSS2[0]), np.vstack([
        0.25 * XI * (1 + ETA * GAUSS2[0][1]), 0.25 * ETA * (1 + XI * GAUSS2[0][0])]))
    dm_exact = np.array([nder[0] @ tv[0::6], nder[1] @ tv[1::6], nder[1] @ tv[0::6] + nder[0] @ tv[1::6]])
    hg_part = np.array([hx * (r["qm"][0] @ tv - q.gam @ tv[0::6]), hy * (r["qm"][1] @ tv - q.gam @ tv[1::6]),
                        hy * (r["qm"][0] @ tv - q.gam @ tv[0::6]) + hx * (r["qm"][1] @ tv - q.gam @ tv[1::6])])
    close_all("accurate Dm at Gauss point 1 = exact bilinear Dm + warping terms", dmg @ tv,
              dm_exact + hg_part, rel=1e-13, floor=1e-15)
    # κ̇ there: the exact bilinear derivatives of θ̄ plus the BWC term of the centre
    vx, vy, vz, thx, thy = tv[0::6], tv[1::6], tv[2::6], tv[3::6], tv[4::6]
    kap_exact = np.array([nder[0] @ thy, -nder[1] @ thx, nder[1] @ thy - nder[0] @ thx])
    kap_bwc = np.array([q.bc1 @ vx, q.bc2 @ vy, q.bc1 @ vy + q.bc2 @ vx])
    close_all("accurate κ̇ at Gauss point 1 = exact bilinear derivatives of θ̄ + centre BWC term",
              kg @ tv, kap_exact + kap_bwc, rel=1e-13, floor=1e-15)
    # γ̇ there: the covariant shear strains e_s = w,s + θ̄y x̂,s − θ̄x ŷ,s (s = ξ or η) at the
    # tying points (0, ∓1) and (∓1, 0), with v̂z and θ̄ interpolated by N; interpolated linearly
    # between the tying points; transformed with the Jacobian of the bilinear map at the point,
    # built from the shape-function derivatives

    def shape(xi, eta):
        return (0.25 * (1 + XI * xi) * (1 + ETA * eta), 0.25 * XI * (1 + ETA * eta),
                0.25 * ETA * (1 + XI * xi))

    def covariant(xi, eta, along_xi):
        n, n_xi, n_eta = shape(xi, eta)
        dn = n_xi if along_xi else n_eta
        return dn @ vz + (n @ thy) * (dn @ q.xh) - (n @ thx) * (dn @ q.yh)

    xi_g, eta_g = GAUSS2[0]
    e_xi = 0.5 * (1 - eta_g) * covariant(0.0, -1.0, True) + 0.5 * (1 + eta_g) * covariant(0.0, 1.0, True)
    e_eta = 0.5 * (1 - xi_g) * covariant(-1.0, 0.0, False) + 0.5 * (1 + xi_g) * covariant(1.0, 0.0, False)
    _, n_xi, n_eta = shape(xi_g, eta_g)
    j_g = np.array([[n_xi @ q.xh, n_xi @ q.yh], [n_eta @ q.xh, n_eta @ q.yh]])
    close_all("accurate γ̇ at Gauss point 1 = covariant strains at the tying points", gg @ tv,
              np.linalg.solve(j_g, [e_xi, e_eta]), rel=1e-13, floor=1e-15)
    print("    second ways at Gauss point 1: Dm and κ̇ from the exact bilinear derivatives (plus the")
    print("    warping terms and the centre BWC term), γ̇ from the covariant strains at the tying points")
    return tv


# ---------------------------------------------------------------------------------------
# 3. Assumed transverse shear
# ---------------------------------------------------------------------------------------

def bl94_shear_index_form(q, v):
    """BL94 eqs. (3.38a, b) and (5.9a, b), in their index form, for the velocity v."""
    vz, tx, ty = v[2::6], v[3::6], v[4::6]
    a, ax, ay, bx, by, cx, cy = q.area, q.ax, q.ay, q.bx, q.by, q.cx, q.cy
    g = np.zeros(2)
    for i in range(4):
        b1 = np.array([[4 * by * XI[i], -by * (ay + ETA[i] * cy), by * (ax + ETA[i] * cx)],
                       [-4 * bx * XI[i], bx * (ay + ETA[i] * cy), -bx * (ax + ETA[i] * cx)]]) / (16 * a)
        b2 = np.array([[-4 * ay * ETA[i], ay * (by + XI[i] * cy), -ay * (bx + XI[i] * cx)],
                       [4 * ax * ETA[i], -ax * (by + XI[i] * cy), ax * (bx + XI[i] * cx)]]) / (16 * a)
        g += (b1 + b2) @ np.array([vz[i], tx[i], ty[i]])
    qsx = sum(4 * HV[i] * vz[i] - (ay * ETA[i] + cy) * tx[i] + (ax * ETA[i] + cx) * ty[i] for i in range(4))
    qsy = sum(4 * HV[i] * vz[i] - (by * XI[i] + cy) * tx[i] + (bx * XI[i] + cx) * ty[i] for i in range(4))
    return g, np.array([qsx, qsy])


def kirchhoff(coef, x, y):
    """w = ½(a x² + 2b xy + c y²) + d x + e y + f with θx = ∂w/∂y, θy = −∂w/∂x."""
    a, b, c, d, e, f = coef
    w = 0.5 * (a * x * x + 2 * b * x * y + c * y * y) + d * x + e * y + f
    return w, b * x + c * y + e, -(a * x + b * y + d)


def section_shear(q):
    print("\n== 3. Assumed transverse shear")
    r = quad_rows(q)
    g0 = mitc_rows(r, 0.0, 0.0, q.jac(0.0, 0.0))
    rng = np.random.default_rng(3)
    worst = 0.0
    for _ in range(50):
        v = rng.normal(size=24)
        g_idx, qs_idx = bl94_shear_index_form(q, v)
        worst = max(worst, np.max(np.abs(g0 @ v - g_idx)), np.max(np.abs(r["qs"] @ v - qs_idx)))
    check(f"edge form vs BL94 index form ({worst:.1e})", worst < 1e-13)
    print(f"  constant shear and q̇s: shell.md's edge form equals BL94's eqs. (3.38) and (5.9) to {worst:.0e}")
    # Kirchhoff modes on the (non-parallelogram) reference element
    xyz = np.column_stack([q.xh, q.yh])
    worst_mitc, bt_vals = 0.0, []
    for coef in ((2.0, 0.0, 0.0, 0.0, 0.0, 0.0), (0.0, 1.0, 0.0, 0.0, 0.0, 0.0),
                 (0.0, 0.0, 2.0, 0.0, 0.0, 0.0), (0.7, -0.4, 1.3, 0.2, -0.5, 0.1)):
        v = np.zeros(24)
        for a in range(4):
            w, tx, ty = kirchhoff(coef, *xyz[a])
            v[6 * a + 2], v[6 * a + 3], v[6 * a + 4] = w, tx, ty
        gs = np.concatenate([g0 @ v, r["qs"] @ v]
                            + [mitc_rows(r, xi, eta, q.jac(xi, eta)) @ v for xi, eta in GAUSS2])
        worst_mitc = max(worst_mitc, np.max(np.abs(gs)))
        bt_vals.append(r["bt"] @ v)
    check(f"Kirchhoff modes: zero assumed shear ({worst_mitc:.1e})", worst_mitc < 1e-13)
    print(f"  Kirchhoff modes (quadratic w, θ = Kirchhoff rotations): the assumed shear, constant part,")
    print(f"  q̇s and the MITC4 field at the Gauss points are zero to {worst_mitc:.0e}")
    print(f"  M1's BT shear for w = x², w = xy, w = y² on the reference element: "
          f"{fmt(bt_vals[0], 6)}, {fmt(bt_vals[1], 6)}, {fmt(bt_vals[2], 6)}")
    # w = x² with θy = −2x: the BT shear is (B1·x̂², B2·x̂²), since Σ x̂I = 0
    close_all("BT shear of w = x²: (B1·x̂², B2·x̂²)", bt_vals[0], [q.b1 @ q.xh**2, q.b2 @ q.xh**2])
    # Constant shear state w = a x̂ + b ŷ with θ = 0: γ̇ = (a, b) at the centre and at every Gauss
    # point of the warped reference element; a Jacobian J0, Jᵀ or swapped weights would fail
    a_s, b_s = 0.37, -0.81
    v = np.zeros(24)
    v[2::6] = a_s * q.xh + b_s * q.yh
    gs = np.vstack([g0 @ v] + [mitc_rows(r, xi, eta, q.jac(xi, eta)) @ v for xi, eta in GAUSS2])
    close_all("constant shear state: γ̇ = (a, b) at the centre and the Gauss points", gs,
              np.tile([a_s, b_s], (5, 1)), rel=1e-14)
    print(f"  constant shear state w = a x̂ + b ŷ, θ = 0: γ̇ = (a, b) at the centre and at the four Gauss")
    print(f"  points of the warped reference element to {np.max(np.abs(gs - [a_s, b_s])):.0e}")


# ---------------------------------------------------------------------------------------
# 4. Nodal forces by the printed formulas: power and FS-105's step
# ---------------------------------------------------------------------------------------

def section_forces(q):
    print("\n== 4. Nodal forces by shell.md's printed formulas")
    r = quad_rows(q)
    tmap = fibre_map(q)
    g0 = mitc_rows(r, 0.0, 0.0, q.jac(0.0, 0.0))
    gauss_ops = [acc_point(q, r, xi, eta) for xi, eta in GAUSS2]
    tr = Tri(REF_QUAD[:3])
    trr = tri_rows(tr)
    rng = np.random.default_rng(4)
    w_rates = w_fast = w_acc = w_tri = 0.0
    for _ in range(200):
        v = rng.normal(size=24)
        tv = tmap @ v
        rt = rates_by_formulas(q, v)
        pairs = [(rt["dm"], r["dm"]), (rt["kap"], r["kap"]), (rt["g0"], g0), (rt["qm"], r["qm"]),
                 (rt["qb"], r["qb"]), (rt["qs"], r["qs"])]
        pairs += [(p, mat) for pt, (_, dmg, kg, gg) in zip(rt["pts"], gauss_ops)
                  for p, mat in zip(pt, (dmg, kg, gg))]
        w_rates = max(w_rates, max(np.max(np.abs(a - mat @ tv)) for a, mat in pairs))
        # fast mode: f̂, m̂, (f̂31, f̂23), Qm, Qb, Qs at random
        res = {k: rng.normal(size=n) for k, n in (("f", 3), ("m", 3), ("fs", 2), ("Qm", 2), ("Qb", 2),
                                                  ("Qs", 2))}
        p_rates = (q.area * (res["f"] @ (r["dm"] @ tv) - res["m"] @ (r["kap"] @ tv)
                             + KAPPA * res["fs"] @ (g0 @ tv))
                   + res["Qm"] @ (r["qm"] @ tv) + res["Qb"] @ (r["qb"] @ tv) + res["Qs"] @ (r["qs"] @ tv))
        w_fast = max(w_fast, abs(forces_by_formulas(q, "fast", res) @ v - p_rates) / max(abs(p_rates), 1.0))
        # accurate mode: resultants at the four Gauss points
        resa = {k: [rng.normal(size=n) for _ in range(4)] for k, n in (("f", 3), ("m", 3), ("fs", 2))}
        p_acc = sum(jd * (resa["f"][g] @ (dmg @ tv) - resa["m"][g] @ (kg @ tv) + KAPPA * resa["fs"][g] @ (gg @ tv))
                    for g, (jd, dmg, kg, gg) in enumerate(gauss_ops))
        w_acc = max(w_acc, abs(forces_by_formulas(q, "acc", resa) @ v - p_acc) / max(abs(p_acc), 1.0))
        # triangle
        vt = rng.normal(size=18)
        rest = {k: rng.normal(size=n) for k, n in (("f", 3), ("m", 3), ("fs", 2))}
        p_tri = tr.area * (rest["f"] @ (trr["dm"] @ vt) - rest["m"] @ (trr["kap"] @ vt)
                           + KAPPA * rest["fs"] @ (trr["gs"] @ vt))
        w_tri = max(w_tri, abs(tri_forces(tr, rest) @ vt - p_tri) / max(abs(p_tri), 1.0))
    check(f"rates written out from shell.md = the rate rows ({w_rates:.1e})", w_rates < 1e-13)
    check(f"fast mode: power of the printed forces = power of the resultants ({w_fast:.1e})", w_fast < 1e-13)
    check(f"accurate mode: power of the printed forces = power of the resultants ({w_acc:.1e})", w_acc < 1e-13)
    check(f"triangle: power of the printed forces = power of the resultants ({w_tri:.1e})", w_tri < 1e-13)
    print(f"  the rates written out from the formulas equal the rate rows to {w_rates:.0e}; with 200 random")
    print("  velocities and resultants, the power of the printed nodal forces (membrane, bending and BWC")
    print("  forces, the edge rule with its factors S, the stabilization forces, the accurate mode's list,")
    print("  the transpose of the drill treatment) equals the power of the resultants on the rates:")
    print(f"  fast mode {w_fast:.0e}, accurate mode {w_acc:.0e}, triangle {w_tri:.0e} (relative)")
    # FS-105's step: the stiffness by central differences of the forces at x_n+1 of a step
    # from the unstressed state (midpoint configuration, printed forces) equals BᵀCB
    for kind, x, label in (("fast", REF_QUAD, "fast mode"), ("acc", REF_QUAD, "accurate mode"),
                           ("fast", REF_QUAD[:3], "triangle")):
        for t in (1.0, 0.01):
            kb = element(kind, x, t, STEEL)[0]
            kf = fd_stiffness(x, [list(range(len(x)))], kind, t, STEEL, FD_EPS)
            dev = np.max(np.abs(kf - kb)) / np.max(np.abs(kb))
            check(f"{label}, t = {t}: stiffness from FS-105's step = BᵀCB ({dev:.1e})", dev < 1e-14)
    print(f"  FS-105's step from the unstressed state (rates at the midpoint, the printed forces at x_n+1),")
    print(f"  differentiated centrally with ε = {FD_EPS:g}, gives the element stiffness BᵀCB of both modes and")
    print("  the triangle to 1e-14 of the largest entry, at t = 1 and t = 0.01 on the reference element")


# ---------------------------------------------------------------------------------------
# 5. Element stiffness: zero-energy modes, fast = accurate on parallelograms
# ---------------------------------------------------------------------------------------

def null_report(name, kg, x, el, expected_rank, fibre=False):
    w = np.linalg.eigvalsh(kg)
    tol = 1e-10 * w.max()
    rank = int(np.sum(w > tol))
    rigid, drills = rigid_and_drill(el, x, fibre)
    res = max(np.max(np.abs(kg @ v)) for v in rigid + drills) / np.max(np.abs(kg))
    sv = np.linalg.svd(kg, compute_uv=False)
    rank_svd = int(np.sum(sv > 1e-10 * sv.max()))
    check(f"{name}: rank {rank} (eigvalsh) = {rank_svd} (svd) = {expected_rank}",
          rank == rank_svd == expected_rank)
    check(f"{name}: rigid and drilling vectors in the null space ({res:.1e})", res < 1e-12)
    print(f"  {name}: rank {rank} of {kg.shape[0]} by two routines; the six rigid modes and the "
          f"{len(drills)} nodal drilling rotations give |K v|/max|K| ≤ {res:.0e}")
    return rank


def section_stiffness():
    print("\n== 5. Element stiffness: zero-energy modes")
    t = 0.8
    for kind, label, exp, fib in (("fast", "fast mode (BWC, drill treatment, physical stabilization)", 14, True),
                                  ("acc", "accurate mode (2 x 2, MITC4, BWC, drill treatment)", 14, True),
                                  ("bt", "M1 BT element (BLT's five hourglass modes)", 13, False)):
        kg, el, *_ = element(kind, REF_QUAD, t, STEEL)
        null_report(label, kg, REF_QUAD, el, exp, fib)
    kq, elq, *_ = element("fast", REF_QUAD, t, STEEL, drill="none")
    rigid, ez_drills = rigid_and_drill(elq, REF_QUAD)
    spin = rigid[5]
    e_spin = spin @ kq @ spin
    print(f"  fast mode without the drill treatment: the rigid rotation about Z has energy vᵀKv = {e_spin:.6g}"
          " (nonzero: the warped element resists a rigid spin)")
    check("fast mode without the drill treatment resists the spin", e_spin > 1e-6 * np.max(np.abs(kq)))
    kf, elf, *_ = element("fast", REF_QUAD, t, STEEL)
    e_ez = max(v @ kf @ v for v in ez_drills) / np.max(np.abs(kf))
    check(f"drill treatment: a nodal rotation about ê3 has energy ({e_ez:.1e})", e_ez > 1e-6)
    print(f"  with the drill treatment a nodal rotation about ê3 (not the fibre) has energy up to"
          f" {e_ez:.2e} max|K|: the free nodal rotations are those about the corner normals")
    tri_x = REF_QUAD[:3]
    kt, elt, *_ = element("tri", tri_x, t, STEEL)
    null_report("C0 triangle, one element (one spurious plate mode)", kt, tri_x, elt, 8)
    # Two triangles of a square: no spurious mode left
    sq = np.array([[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0]], float)
    k2, m2, els = assemble(sq, [[0, 1, 2], [0, 2, 3]], "tri", t, STEEL)
    w = np.linalg.eigvalsh(k2)
    rank2 = int(np.sum(w > 1e-10 * w.max()))
    check(f"two triangles: rank {rank2} = 14", rank2 == 14)
    print(f"  two triangles of a square: rank {rank2} of 24 (24 − 6 rigid − 4 drilling): the")
    print("    single triangle's spurious mode does not survive assembly")
    # fast = accurate on parallelograms (warped and flat), not on general quadrilaterals
    par = np.array([[0, 0, 0], [2, 0, 0.1], [2.6, 1.3, 0], [0.6, 1.3, 0.1]], float)
    for label, x in (("warped parallelogram", par), ("flat parallelogram", par * [1, 1, 0])):
        ka = element("acc", x, t, STEEL)[0]
        kf = element("fast", x, t, STEEL)[0]
        close_all(f"fast = accurate on a {label}", kf, ka, rel=1e-12)
    ka = element("acc", REF_QUAD, t, STEEL)[0]
    kf = element("fast", REF_QUAD, t, STEEL)[0]
    diff = np.max(np.abs(kf - ka)) / np.max(np.abs(ka))
    print(f"  fast and accurate stiffness agree to 1e-12 on parallelograms (flat and warped); on the")
    print(f"  reference element they differ by {diff:.2e} of the largest entry (shape, BL94's omitted coupling)")


# ---------------------------------------------------------------------------------------
# 6. Patch tests
# ---------------------------------------------------------------------------------------

MH_NODES = np.array([[0, 0, 0], [0.24, 0, 0], [0.24, 0.12, 0], [0, 0.12, 0], [0.04, 0.02, 0],
                     [0.18, 0.03, 0], [0.16, 0.08, 0], [0.08, 0.08, 0]], float)
MH_QUADS = [[0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6], [3, 0, 4, 7], [4, 5, 6, 7]]


def split(quads):
    return [t for e in quads for t in ([e[0], e[1], e[2]], [e[0], e[2], e[3]])]


def membrane_field(p):
    x, y = p[0], p[1]
    return np.array([1e-3 * (x + y / 2), 1e-3 * (y + x / 2), 0, 0, 0, 0])


def bending_field(p):
    w, tx, ty = kirchhoff((1e-3, 0.5e-3, 1e-3, 0, 0, 0), p[0], p[1])
    return np.array([0, 0, w, tx, ty, 0])


def linear_bending_field(p):
    # w = 1e-3 (0.6x² − 0.8xy + 1.4y²) + 2e-4 x − 1e-4 y + 5e-5: other constant curvatures,
    # with rigid rotations and a translation of the same size added
    w, tx, ty = kirchhoff((1.2e-3, -0.8e-3, 2.8e-3, 2e-4, -1e-4, 5e-5), p[0], p[1])
    return np.array([0, 0, w, tx, ty, 0])


def patch_solve(coords, elems, kind, t, mat, field, interior, **kw):
    k, _, els = assemble(coords, elems, kind, t, mat, **kw)
    n = len(coords)
    d_ex = np.concatenate([field(p) for p in coords])
    fixed = np.ones(6 * n, bool)
    for a in interior:
        fixed[6 * a:6 * a + 5] = False  # θz stays fixed: no drilling stiffness on a flat patch
    free = ~fixed
    d = d_ex.copy()
    d[free] = np.linalg.solve(k[np.ix_(free, free)], -k[np.ix_(free, fixed)] @ d_ex[fixed])
    resid = (k @ d_ex)[free]
    fmax = np.max(np.abs(k @ d_ex))
    return d, d_ex, np.max(np.abs(resid)) / fmax, els


def samples(kind, el, dl):
    """(Dm, κ̇, γ̇) at the sampling points of an element for local displacements dl."""
    if isinstance(el, Tri):
        r = tri_rows(el)
        return [(r["dm"] @ dl, r["kap"] @ dl, r["gs"] @ dl)]
    if kind == "bt":
        r = quad_rows(el, bwc=False)
        return [(r["dm"] @ dl, r["kap"] @ dl, r["bt"] @ dl)]
    r = quad_rows(el)
    dp = fibre_map(el) @ dl
    if kind == "fast":
        g0 = mitc_rows(r, 0.0, 0.0, el.jac(0.0, 0.0))
        hg = np.concatenate([r["qm"] @ dp, r["qb"] @ dp, r["qs"] @ dp])
        # relative to the largest nodal rotation or displacement gradient (about 1e-3 here)
        check(f"fast patch: generalized hourglass strains zero ({np.max(np.abs(hg)):.1e})",
              np.max(np.abs(hg)) < 1e-12)
        return [(r["dm"] @ dp, r["kap"] @ dp, g0 @ dp)]
    return [(dm @ dp, kap @ dp, gs @ dp) for _, dm, kap, gs in
            (acc_point(el, r, xi, eta) for xi, eta in GAUSS2)]


def global_tensor(frame, v):
    """Voigt stress-like (s11, s22, s12) in the element frame to the global XY components."""
    s = np.array([[v[0], v[2]], [v[2], v[1]]])
    rot = frame[:2, :2]
    g = rot @ s @ rot.T
    return np.array([g[0, 0], g[1, 1], g[0, 1]])


def section_patch():
    print("\n== 6. Patch tests (MacNeal and Harder 1985)")
    mat, t = (1e6, 0.25), 0.001
    c = cmat(*mat)
    sx = (1e6 / (1 - 0.0625)) * 1.25e-3
    print(f"  exact membrane: σx = σy = E(1 + ν)/(1 − ν²) · 1e-3 = {sx:.10g}, τ = G · 1e-3 = {c[2, 2] * 1e-3:.10g}")
    dfl = 1e6 * t**3 / (12 * (1 - 0.0625))
    m_ex = np.array([dfl * 1.25e-3, dfl * 1.25e-3, (1e6 / 2.5) * t**3 / 12 * 1e-3])
    print(f"  exact bending: D = {dfl:.10g}; mx = my = {m_ex[0]:.10g}, mxy = {m_ex[2]:.10g};"
          f" surface σ = ±{6 * m_ex[0] / t**2:.10g}, τ = ±{6 * m_ex[2] / t**2:.10g}")
    close("mx = 1.1111e-7", m_ex[0], 1e-6 / 9)
    close("mxy = 3.3333e-8", m_ex[2], 1e-6 / 30)
    close("σx = 1333.33", sx, 4000 / 3)
    # moments of w = ½(a x² + 2b xy + c y²) + ...: m = (t³/12) C (a, c, 2b)
    close_all("MacNeal-Harder moments: closed form vs (t³/12) C (a, c, 2b)", m_ex,
              t**3 / 12 * c @ np.array([1e-3, 1e-3, 1e-3]), rel=1e-14)
    m_ex2 = t**3 / 12 * c @ np.array([1.2e-3, 2.8e-3, -1.6e-3])
    print(f"  second bending field: mx, my, mxy = {fmt(m_ex2, 10)}")
    tri_mh = split(MH_QUADS)
    cases = [("membrane", membrane_field, None),
             ("bending", bending_field, m_ex),
             ("bending 2", linear_bending_field, m_ex2)]
    for label, field, m_expect in cases:
        for kind, elems in (("fast", MH_QUADS), ("acc", MH_QUADS), ("tri", tri_mh), ("bt", MH_QUADS)):
            d, d_ex, resid, els = patch_solve(MH_NODES, elems, kind, t, mat, field, range(4, 8))
            err = np.max(np.abs(d - d_ex)) / np.max(np.abs(d_ex))
            worst = 0.0
            for (el, tm, dofs) in els:
                for dmv, kap, gs in samples(kind, el, tm @ d[dofs]):
                    if m_expect is None:
                        s = global_tensor(el.frame, c @ dmv)
                        worst = max(worst, np.max(np.abs(s - [sx, sx, 400.0])) / sx)
                    else:
                        m = global_tensor(el.frame, -(t**3 / 12) * (c @ kap))
                        worst = max(worst, np.max(np.abs(m - m_expect)) / np.max(np.abs(m_expect)))
                    worst = max(worst, np.max(np.abs(gs)) / (1e-3 if m_expect is not None else 1.0))
            # round-off: t = 0.001 puts the bending terms 1e-6 below the membrane terms
            ok = err < 1e-9 and worst < 1e-9 and resid < 1e-8
            if kind == "bt" and label != "membrane":
                print(f"  {label:12s} M1 BT, inner nodes solved for (for comparison): interior error {err:.2e},"
                      f" stresses {worst:.2e}, residual of the exact field {resid:.2e}")
                check(f"{label}: M1's BT element fails the bending patch with the inner nodes solved for", not ok)
                continue
            check(f"{label} {kind}: error {err:.1e}, stress {worst:.1e}, residual {resid:.1e}", ok)
            print(f"  {label:12s} {kind:4s}, inner nodes solved for: interior displacements within {err:.0e},"
                  f" stresses, moments and shear within {worst:.0e}, residual of the exact field {resid:.0e}")
    # FS-105's procedure, as shell.md proposes it for FS-211 and FS-212: the exact field times
    # s = 1e-6 imposed on all nodes in one step from the unstressed state (step_forces: rates at
    # the midpoint configuration, the printed forces at x_n+1); the stresses or moments at the
    # sampling points against s times the exact values, the shear strains against the largest
    # nodal rotation, and the net force (membrane) or net moment (bending) at the inner nodes
    # against the largest nodal force or moment
    s_sc = 1e-6
    limits = {"membrane": (1e-6, 1e-9), "bending": (1e-6, 1e-8), "bending 2": (1e-6, 1e-8)}
    for label, field, m_expect in cases:
        for kind, elems in (("fast", MH_QUADS), ("acc", MH_QUADS), ("tri", tri_mh)):
            f_tot = np.zeros(6 * len(MH_NODES))
            d_all = s_sc * np.concatenate([field(p) for p in MH_NODES])
            rot_max = np.max(np.abs(np.concatenate([d_all[3::6], d_all[4::6]])))
            worst = worst_gs = 0.0
            for e in elems:
                dofs = [6 * a + d for a in e for d in range(6)]
                f, pts, emid = step_forces("fast" if kind == "tri" else kind, MH_NODES[e], d_all[dofs], t, mat)
                f_tot[dofs] += f
                for dmv, kap, gs in pts:
                    if m_expect is None:
                        sg = global_tensor(emid.frame, c @ dmv)
                        worst = max(worst, np.max(np.abs(sg - s_sc * np.array([sx, sx, 400.0]))) / (s_sc * sx))
                    else:
                        mg = global_tensor(emid.frame, -(t**3 / 12) * (c @ kap))
                        worst = max(worst, np.max(np.abs(mg - s_sc * m_expect)) / (s_sc * np.max(np.abs(m_expect))))
                        worst_gs = max(worst_gs, np.max(np.abs(gs)) / rot_max)
            comp = (0, 1, 2) if m_expect is None else (3, 4, 5)
            inner = np.max(np.abs([f_tot[6 * a + k] for a in range(4, 8) for k in comp]))
            largest = np.max(np.abs([f_tot[6 * a + k] for a in range(8) for k in comp]))
            lim_s, lim_f = limits[label]
            check(f"{label} {kind}, FS-105's procedure: stresses {worst:.1e}, shear {worst_gs:.1e}, net"
                  f" {'force' if m_expect is None else 'moment'} {inner / largest:.1e}",
                  worst < lim_s and worst_gs < lim_s and inner / largest < lim_f)
            print(f"  {label:12s} {kind:4s}, FS-105's procedure (s = 1e-6): stresses or moments within {worst:.0e}"
                  f" (limit {lim_s:g}), shear {worst_gs:.0e}, net {'force' if m_expect is None else 'moment'}"
                  f" at the inner nodes {inner / largest:.0e} of the largest (limit {lim_f:g})")
    # The triangle's shear: the compact form against the nodal form and against the matrix
    # form in its own frame; zero for Kirchhoff modes and rigid modes, (a, b) for the constant
    # shear state w = a x̂ + b ŷ with θ = 0
    rng = np.random.default_rng(12)
    worst_nodal = worst_mat = worst_kirch = worst_const = 0.0
    for x in (REF_QUAD[:3], np.array([[0, 0, 0], [1.3, 0.2, 0.1], [0.4, 0.9, -0.2]]),
              np.array([[0.0, 0, 0], [3.0, 0, 0], [2.6, 0.4, 0]])):
        tr = Tri(x)
        rows = tri_rows(tr)
        for _ in range(20):
            v = rng.normal(size=18)
            worst_nodal = max(worst_nodal, np.max(np.abs(rows["gs"] @ v - tri_shear_nodal_form(tr, v))))
            worst_mat = max(worst_mat, np.max(np.abs(rows["gs"] @ v - tri_shear_matrix_form(tr, v))))
            # a Kirchhoff mode (random quadratic w, its linear part the rigid rotations about x̂
            # and ŷ), with random in-plane velocities and drilling rates that the shear must
            # not see
            v = np.zeros(18)
            coef = rng.normal(size=6)
            for a in range(3):
                w, tx, ty = kirchhoff(coef, tr.xh[a], tr.yh[a])
                v[6 * a:6 * a + 6] = [*rng.normal(size=2), w, tx, ty, rng.normal()]
            worst_kirch = max(worst_kirch, np.max(np.abs(rows["gs"] @ v)))
            a_s, b_s = rng.normal(size=2)
            v = np.zeros(18)
            v[2::6] = a_s * tr.xh + b_s * tr.yh
            worst_const = max(worst_const, np.max(np.abs(rows["gs"] @ v - [a_s, b_s])))
    check(f"triangle shear: compact vs nodal form ({worst_nodal:.1e})", worst_nodal < 1e-13)
    check(f"triangle shear: compact vs matrix form ({worst_mat:.1e})", worst_mat < 1e-12)
    check(f"triangle shear: Kirchhoff and rigid modes give zero ({worst_kirch:.1e})", worst_kirch < 1e-13)
    check(f"triangle shear: constant shear states ({worst_const:.1e})", worst_const < 1e-13)
    print(f"  triangle shear: the compact form equals the nodal form to {worst_nodal:.0e} and the matrix form on")
    print(f"  θdef to {worst_mat:.0e}; Kirchhoff modes with rigid and in-plane motion give {worst_kirch:.0e}, and")
    print(f"  the constant shear states w = a x̂ + b ŷ give (a, b) to {worst_const:.0e} (three triangles)")


# ---------------------------------------------------------------------------------------
# 7. Twisted beam (MacNeal and Harder 1985)
# ---------------------------------------------------------------------------------------

# Load and MacNeal and Harder's reference values (in-plane, out-of-plane), from secondary
# sources (shell.md, Tests of the M2 elements); section 7 checks them against pretwisted-beam
# theory, which catches a typing error of more than 1.5 %.
MH_TWIST = {0.32: (1.0, 5.424e-3, 1.754e-3), 0.0032: (1e-6, 5.256e-3, 1.294e-3)}
TWIST_MAT = (29e6, 0.22)
BEAM_DIRS = {"in-plane": np.array([0.0, 0.0, 1.0]), "out-of-plane": np.array([0.0, 1.0, 0.0])}
# Drilling springs of the static solve, relative to the largest rotational diagonal entry.
# The quadrilaterals' tip values do not depend on them (section 7); the triangles' do at
# t = 0.0032 down to 1e-12, so they use 1e-14.
KD_QUAD, KD_TRI = 1e-8, 1e-14
# The step of central differences for the stiffness from FS-105's step (mm and rad): the
# truncation error falls as ε² to the round-off floor at about 1e-8 (section 7).
FD_EPS = 1e-8
_BEAM_K = {}


def twisted_beam(nl=12, nw=2, length=12.0, width=1.1, twist=0.5 * math.pi):
    coords, elems = [], []
    for i in range(nl + 1):
        s = length * i / nl
        phi = twist * s / length
        for j in range(nw + 1):
            w = -0.5 * width + width * j / nw
            coords.append((s, w * math.cos(phi), w * math.sin(phi)))
    for i in range(nl):
        for j in range(nw):
            a = i * (nw + 1) + j
            elems.append([a, a + nw + 1, a + nw + 2, a + 1])
    return np.array(coords), elems


def beam_stiffness(kind, t, triangles=False, twist=0.5 * math.pi, fd=False, **kw):
    """The twisted beam's mesh and stiffness, BᵀCB or (fd=True) from FS-105's step; cached."""
    key = (kind, t, triangles, twist, fd, tuple(sorted(kw.items())))
    if key not in _BEAM_K:
        coords, elems = twisted_beam(twist=twist)
        if triangles:
            elems = split(elems)
        if fd:
            k = fd_stiffness(coords, elems, kind, t, TWIST_MAT, FD_EPS)
        else:
            k = assemble(coords, elems, kind, t, TWIST_MAT, **kw)[0]
        _BEAM_K[key] = (coords, elems, k)
    return _BEAM_K[key]


def beam_solve(coords, elems, k, t, direction, kd_rel):
    """Drilling springs kd_rel times the largest rotational diagonal entry about the mean
    nodal normal, the root clamped, the load split equally over the three tip nodes; the mean
    tip displacement along the load."""
    n = len(coords)
    normals = np.zeros((n, 3))
    for e in elems:
        el = Tri(coords[e]) if len(e) == 3 else Quad(coords[e])
        for a in e:
            normals[a] += el.frame[:, 2]
    k = k.copy()
    rot = max(k[6 * a + 3 + j, 6 * a + 3 + j] for a in range(n) for j in range(3))
    for a in range(n):
        nn = normals[a] / np.linalg.norm(normals[a])
        k[6 * a + 3:6 * a + 6, 6 * a + 3:6 * a + 6] += kd_rel * rot * np.outer(nn, nn)
    free = np.ones(6 * n, bool)
    free[:18] = False
    f = np.zeros(6 * n)
    for a in range(n - 3, n):
        f[6 * a:6 * a + 3] = MH_TWIST[t][0] / 3 * direction
    d = np.zeros(6 * n)
    d[free] = np.linalg.solve(k[np.ix_(free, free)], f[free])
    return np.mean([d[6 * a:6 * a + 3] @ direction for a in range(n - 3, n)])


def beam_tip(kind, t, direction, kd_rel=None, triangles=False, twist=0.5 * math.pi, fd=False, **kw):
    if kd_rel is None:
        kd_rel = KD_TRI if triangles else KD_QUAD
    coords, elems, k = beam_stiffness(kind, t, triangles, twist, fd, **kw)
    return beam_solve(coords, elems, k, t, direction, kd_rel)


def beam_theory(t, p, inplane, e=29e6, nu=0.22, length=12.0, width=1.1):
    """Pretwisted Euler-Bernoulli cantilever, 90 degrees, tip load in the tip's plane or
    normal to it; the shear deflection p L/(κ G b t) separately."""
    i_strong, i_weak = t * width**3 / 12, width * t**3 / 12
    cc = 1 / 6 + 1 / math.pi**2   # ∫0^1 (1 − u)² cos²(πu/2) du
    ss = 1 / 6 - 1 / math.pi**2
    cc_q = mp.quad(lambda u: (1 - u)**2 * mp.cos(mp.pi * u / 2)**2, [0, 1])
    ss_q = mp.quad(lambda u: (1 - u)**2 * mp.sin(mp.pi * u / 2)**2, [0, 1])
    close("beam integral cos²: closed form vs quadrature", cc, cc_q, rel=1e-15)
    close("beam integral sin²: closed form vs quadrature", ss, ss_q, rel=1e-15)
    f = p * length**3 / e
    eb = f * (cc / i_weak + ss / i_strong) if inplane else f * (cc / i_strong + ss / i_weak)
    shear = p * length / (KAPPA * e / (2 * (1 + nu)) * width * t)
    return eb, shear


def section_twisted():
    print("\n== 7. Twisted beam (MacNeal and Harder 1985): L = 12, b = 1.1, 90° twist, E = 29e6, ν = 0.22,")
    print("   12 x 2 mesh, root clamped, total tip load split equally over the three tip nodes, the mean")
    print("   tip displacement in the load direction; static, with drilling springs about the mean nodal")
    print(f"   normal of {KD_QUAD:g} (quadrilaterals) and {KD_TRI:g} (triangles) of the largest rotational diagonal")
    # Why only the thin beam needs small springs: transverse shear, which scales with t,
    # dominates the largest rotational diagonal, while bending scales with t³.
    for label, tri in (("quadrilaterals (fast mode)", False), ("triangles", True)):
        diag = []
        for t in (0.32, 0.0032):
            coords, _, k = beam_stiffness("fast", t, triangles=tri)
            diag.append(max(k[6 * a + 3 + j, 6 * a + 3 + j] for a in range(len(coords)) for j in range(3)))
        print(f"  largest rotational diagonal, {label}: {diag[0]:.6g} at t = 0.32, {diag[1]:.6g} at"
              f" t = 0.0032, {diag[0] / diag[1]:.1f} times smaller (bending: 1e6 times)")
    results = {}
    tests = (("fast", "fast mode", "fast", {}), ("acc", "accurate mode", "acc", {}),
             ("tri", "C0 triangles (each quadrilateral split)", "fast", {"triangles": True}))
    for t in (0.32, 0.0032):
        load, ref_in, ref_out = MH_TWIST[t]
        refs = {"in-plane": ref_in, "out-of-plane": ref_out}
        print(f"  t = {t}, load {load:g}: MacNeal and Harder's reference {ref_in:.4g} (in-plane), {ref_out:.4g} (out-of-plane)")
        theory = {}
        for name, ref in refs.items():
            eb, sh = beam_theory(t, load, name == "in-plane")
            theory[name] = eb
            print(f"    pretwisted-beam theory, {name}: Euler-Bernoulli {eb:.6g}, plus shear {eb + sh:.6g};"
                  f" the reference is {ref / eb - 1:+.2%} from Euler-Bernoulli")
            check(f"t = {t}, {name}: MacNeal and Harder's value within 1.5 % of pretwisted Euler-Bernoulli"
                  f" theory ({ref / eb - 1:+.2%})", abs(ref / eb - 1) < 0.015)
        for key, label, kind, kw in tests + (("nobwc", "fast mode without the BWC term", "fast", {"bwc": False}),):
            results[(t, key)] = {name: beam_tip(kind, t, BEAM_DIRS[name], **kw) for name in refs}
            vals = results[(t, key)]
            print(f"    {label:40s}: {vals['in-plane']:.6g} ({vals['in-plane'] / ref_in:.4f}),"
                  f" {vals['out-of-plane']:.6g} ({vals['out-of-plane'] / ref_out:.4f})")
        for name, ref in refs.items():
            uf, ua = results[(t, "fast")][name], results[(t, "acc")][name]
            # Equal stiffness on parallelograms; the beam's elements are not quite, and the solve
            # at t = 0.0032 (condition number about 3e10) leaves differences of up to 4e-7.
            close(f"t = {t}, {name}: fast mode against accurate mode", uf, ua, rel=1e-6)
            for key in ("fast", "acc"):
                u = results[(t, key)][name]
                check(f"t = {t}, {name}, {key}: within 10 % of MacNeal and Harder ({u / ref:.4f}),"
                      f" open point 10", abs(u / ref - 1) < 0.10)
                check(f"t = {t}, {name}, {key}: within 10 % of pretwisted-beam theory ({u / theory[name]:.4f})",
                      abs(u / theory[name] - 1) < 0.10)
        # Second way: the stiffness column by column from FS-105's step (rates at the midpoint
        # configuration, the printed force formulas, central differences with FD_EPS), the
        # procedure proposed for FS-211; the floor is round-off, which the solve magnifies
        # (condition numbers about 7e9 and 3e10): about 5e-10 at t = 0.32 and 1e-6 at t = 0.0032
        worst_fd = 0.0
        for key, label, kind, kw in tests:
            for name in refs:
                u_fd = beam_tip(kind, t, BEAM_DIRS[name], fd=True, **kw)
                worst_fd = max(worst_fd, close(f"t = {t}, {name}, {key}: stiffness from FS-105's step against"
                                               f" BᵀCB", u_fd, results[(t, key)][name],
                                               rel=1e-8 if t == 0.32 else 2e-6))
        print(f"    second way, the stiffness from FS-105's step by central differences (ε = {FD_EPS:g}): the same tip")
        print(f"    values for both modes and the triangles to {worst_fd:.0e}")
    # The step ε: the forces of the step are nonlinear in ε (the geometry moves), so the central
    # difference carries an error of order ε², which the thin beam magnifies; ε = 1e-5 misses
    # 1e-4 at t = 0.0032, ε ≤ 1e-6 meets it, and FD_EPS = 1e-8 sits at the round-off floor
    coords, elems = twisted_beam()
    for eps in (1e-5, 1e-6, 1e-7):
        k_eps = fd_stiffness(coords, elems, "fast", 0.0032, TWIST_MAT, eps)
        dev = max(abs(beam_solve(coords, elems, k_eps, 0.0032, BEAM_DIRS[name], KD_QUAD)
                      / results[(0.0032, "fast")][name] - 1) for name in BEAM_DIRS)
        print(f"    fast mode, t = 0.0032, ε = {eps:g}: tip values {dev:.1e} from BᵀCB")
        if eps <= 1e-6:
            check(f"twisted beam, t = 0.0032: central differences with ε = {eps:g} meet 1e-4 ({dev:.1e})",
                  dev < 1e-4)
    # The drilling springs. In this mesh the edges at each node lie in one plane (the centre
    # line is straight, and a half-turn about the width line at a station maps the helical
    # edges onto each other), so the elements at a node share their corner normal and the node
    # keeps one exactly free drilling rotation about it, which the load does not excite: the
    # quadrilaterals' values do not depend on the springs, to the solve's round-off at
    # t = 0.0032. The triangles meet at small angles, so their drilling rotations are stiff
    # only through those angles: near-zero modes, which springs of 1e-8 stiffen at t = 0.0032.
    print("  drilling springs (in-plane and out-of-plane):")
    for key, label, kind, kw, main, others, tol in (
            ("fast", "fast mode", "fast", {}, KD_QUAD, (1e-6, 1e-10, 1e-2), (1e-9, 1e-6)),
            ("acc", "accurate mode", "acc", {}, KD_QUAD, (1e-6, 1e-10, 1e-2), (1e-9, 1e-6)),
            ("tri", "C0 triangles", "fast", {"triangles": True}, KD_TRI, (1e-12, 1e-16), (1e-8, 2e-5))):
        for t, tl in zip((0.32, 0.0032), tol):
            worst_kd = 0.0
            for name in BEAM_DIRS:
                main_v = results[(t, key)][name]
                devs = [beam_tip(kind, t, BEAM_DIRS[name], kd_rel=kd, **kw) / main_v - 1 for kd in others]
                worst_kd = max(worst_kd, max(abs(d) for d in devs))
                check(f"{label}, t = {t}, {name}: springs {others} change the tip by {fmt(devs, 2)}, against"
                      f" {main:g}", max(abs(d) for d in devs) < tl)
            print(f"    {label}, t = {t}: springs {', '.join(f'{kd:g}' for kd in others)} instead of {main:g}"
                  f" change the tip values by at most {worst_kd:.1e} (limit {tl:g})")
    for t in (0.32, 0.0032):
        vals = [beam_tip("fast", t, BEAM_DIRS[name], kd_rel=kd, triangles=True)
                for name in BEAM_DIRS for kd in (1e-6, 1e-8, 1e-10)]
        print(f"    C0 triangles, t = {t}, springs 1e-6, 1e-8, 1e-10: in-plane {fmt(vals[:3], 8)},"
              f" out-of-plane {fmt(vals[3:], 8)}")
    # Illustrations, not test targets: their values depend on the springs (the hinges)
    print("  illustrations (fast mode unless stated; the values depend on the springs):")
    for key, label, kind, kw in (("spin", "spin removed only", "fast", {"drill": "spin"}),
                                 ("none", "no drill treatment", "fast", {"drill": "none"}),
                                 ("bt", "M1's BT element", "bt", {}),
                                 ("orth", "option (d), drilling axes on the corner normals", "fast", {"drill": "orth"}),
                                 ("orth-e3", "option (d), drilling axes along ê3", "fast", {"drill": "orth-e3"})):
        for t in (0.32, 0.0032):
            load, ref_in, ref_out = MH_TWIST[t]
            vals = {name: beam_tip(kind, t, BEAM_DIRS[name], **kw) for name in BEAM_DIRS}
            results[(t, key)] = vals
            print(f"    {label}, t = {t}: {vals['in-plane']:.6g} ({vals['in-plane'] / ref_in:.4f}),"
                  f" {vals['out-of-plane']:.6g} ({vals['out-of-plane'] / ref_out:.4f})")
        sens = [beam_tip(kind, 0.32, BEAM_DIRS["in-plane"], kd_rel=kd, **kw) for kd in (1e-6, 1e-8, 1e-10)]
        print(f"      t = 0.32, in-plane, springs 1e-6, 1e-8, 1e-10: {fmt(sens, 6)}")
        if key in ("spin", "none", "bt", "orth-e3"):
            check(f"{label}: the twisted beam depends on the springs", (max(sens) - min(sens)) / sens[1] > 0.1)
    for t in (0.32, 0.0032):
        for name in BEAM_DIRS:
            close(f"option (d) within 1 % of the chapter's map, t = {t}, {name}", results[(t, "orth")][name],
                  results[(t, "fast")][name], rel=0.01)
    # For the open point on in-plane bending: the same mesh without twist, loaded in its plane
    # (the strip's strong axis), against Timoshenko beam theory P L³/(3EI) + P L/(κ G b t)
    t, b, length, e_b, nu_b = 0.32, 1.1, 12.0, 29e6, 0.22
    eb = length**3 / (3 * e_b * t * b**3 / 12)
    eb_q = float(mp.quad(lambda s: (length - s)**2, [0, length])) / (e_b * t * b**3 / 12)
    close("flat cantilever: P L³/(3EI) vs ∫ M²/(EI)", eb, eb_q, rel=1e-14)
    exact = eb + length / (KAPPA * e_b / (2 * (1 + nu_b)) * b * t)
    print(f"  flat 12 x 2 strip (no twist), t = 0.32, unit load in its plane: beam theory {exact:.6g}")
    for kind, label, kw in (("fast", "fast mode", {}), ("acc", "accurate mode", {}),
                            ("tri", "C0 triangles", {"triangles": True})):
        k_name = "fast" if kind == "tri" else kind
        u = beam_tip(k_name, t, BEAM_DIRS["out-of-plane"], twist=0.0, **kw)
        print(f"    {label:14s}: {u:.6g} ({u / exact:.4f}): the membrane field locks in in-plane bending")
    return results


# ---------------------------------------------------------------------------------------
# 8. Time step, mass and rotary inertia
# ---------------------------------------------------------------------------------------

ALPHA_TRI = 1.0 / 4.0


def omega_max(k, m):
    w2s = np.linalg.eigvalsh(k / np.sqrt(np.outer(m, m))).max()
    w2g = np.linalg.eigvals(k / m[:, None]).real.max()
    return math.sqrt(w2s), math.sqrt(max(w2g, 0.0))


def ls_of(el):
    if isinstance(el, Tri):
        return 2 * el.area / max(el.edges3d)
    return el.area / max(el.edges3d)


def wave_speed(e=E, nu=NU, rho=RHO):
    return math.sqrt(e / (rho * (1 - nu * nu)))


def mesh_frequency(coords, elems, kind, t, **kw):
    k, m, els = assemble(coords, elems, kind, t, STEEL, **kw)
    w1, w2 = omega_max(k, m)
    close(f"omega max by two routines ({kind})", w1, w2, rel=1e-9)
    ls = min(ls_of(el) for el, _, _ in els)
    # membrane-only frequency of a flat mesh: the in-plane dofs alone
    mem = [6 * a + d for a in range(len(coords)) for d in (0, 1)]
    wm = omega_max(k[np.ix_(mem, mem)], m[mem])[0]
    return w1, wm, ls


def grid(n, a=1.0, shear=0.0):
    coords = np.array([(i * a + shear * j * a, j * a, 0.0) for j in range(n + 1) for i in range(n + 1)])
    elems = [[j * (n + 1) + i, j * (n + 1) + i + 1, (j + 1) * (n + 1) + i + 1, (j + 1) * (n + 1) + i]
             for j in range(n) for i in range(n)]
    return coords, elems


def section_time_step():
    print("\n== 8. Time step: highest frequency of free single elements and meshes (lumped mass, rotary")
    print("   inertia α m; quadrilaterals α = max(t²/12, A/8), triangles α = max(t²/12, A/4)),")
    print("   as ω Ls/c with the smallest Ls (quadrilateral A/max L, triangle 2A/max L), and ω Δt at 0.9")
    c = wave_speed()
    eq = np.array([[0, 0, 0], [1, 0, 0], [0.5, math.sqrt(3) / 2, 0]], float)
    right = np.array([[0, 0, 0], [1, 0, 0], [0, 1, 0]], float)
    obtuse = np.array([[0, 0, 0], [1, 0, 0], [0.8, 0.25, 0]], float)
    cases = [("square", *grid(1)), ("2 x 2 squares", *grid(2)), ("4 x 4 squares", *grid(4)),
             ("2 x 2 parallelograms 45°", *grid(2, shear=1.0))]
    table = {}
    for t in (0.001, 0.1):
        print(f"  t/a = {t}:")
        for label, coords, elems in cases:
            for kind in ("fast", "acc", "bt"):
                w, wm, ls = mesh_frequency(coords, elems, kind, t)
                table[(t, label, kind)] = w * ls / c
                print(f"    {label:26s} {kind:4s}: ω Ls/c = {w * ls / c:.6f} (membrane alone {wm * ls / c:.6f}),"
                      f" ω Δt = {0.9 * w * ls / c:.6f}")
                check(f"{label} {kind}, t/a = {t}: the highest mode is the membrane one ({w / wm - 1:.1e})",
                      w <= wm * (1 + 1e-9))
                if len(elems) > 1:
                    check(f"{label} {kind}, t/a = {t}: stable at 0.9 ({0.9 * w * ls / c:.4f} < 2)", 0.9 * w * ls / c < 2)
        for label, x, elems in (("equilateral triangle", eq, [[0, 1, 2]]),
                                ("right triangle", right, [[0, 1, 2]]),
                                ("obtuse triangle", obtuse, [[0, 1, 2]]),
                                ("2 x 2 squares as 8 triangles", grid(2)[0], split(grid(2)[1])),
                                ("4 x 4 squares as 32 triangles", grid(4)[0], split(grid(4)[1]))):
            w, wm, ls = mesh_frequency(x, elems, "tri", t)
            table[(t, label, "tri")] = w * ls / c
            print(f"    {label:30s} tri: ω Ls/c = {w * ls / c:.6f} (membrane alone {wm * ls / c:.6f}),"
                  f" ω Δt = {0.9 * w * ls / c:.6f}")
            check(f"{label}, t/a = {t}: the highest mode is the membrane one ({w / wm - 1:.1e})",
                  w <= wm * (1 + 1e-9))
            if len(elems) > 1:
                check(f"{label}, t/a = {t}: stable at 0.9 ({0.9 * w * ls / c:.4f} < 2)", 0.9 * w * ls / c < 2)
    # A warped mesh, 4 x 4 unit squares in plan on the saddle z = 0.2 (x − 2)(y − 2), so that
    # zw = 0.05 in every element: the drill treatment stiffens the drilling rotations, but
    # the highest frequency stays the membrane one
    coords, elems = grid(4)
    coords[:, 2] = 0.2 * (coords[:, 0] - 2) * (coords[:, 1] - 2)
    for t in (0.001, 0.1):
        for kind in ("fast", "acc"):
            wf, _, ls = mesh_frequency(coords, elems, kind, t)
            ws, _, _ = mesh_frequency(coords, elems, kind, t, drill="spin")
            print(f"  warped 4 x 4 mesh (zw = 0.05), t/a = {t}, {kind}: ω Ls/c = {wf * ls / c:.6f} with the drill"
                  f" treatment, {ws * ls / c:.6f} with the spin removed only")
            check(f"warped mesh, t/a = {t}, {kind}: the drill treatment does not raise ω max ({wf / ws - 1:.1e})",
                  wf <= ws * (1 + 1e-6))
    # closed forms of single elements
    close("single square: 2√(1 + ν)", table[(0.001, "square", "fast")], 2 * math.sqrt(1 + NU), rel=1e-9)
    close("single equilateral triangle: (3/√2)√(1 + ν)", table[(0.001, "equilateral triangle", "tri")],
          3 / math.sqrt(2) * math.sqrt(1 + NU), rel=1e-9)
    # rotary inertia: the rotation mode √(κG/(αρ)) stays below 2c/Ls when α ≥ κ(1 − ν) Ls²/8
    for label, x in (("equilateral", eq), ("right", right)):
        tr = Tri(x)
        ls = ls_of(tr)
        need = KAPPA * (1 - NU) * ls**2 / 8 / tr.area
        print(f"  {label} triangle: the rotation mode needs α ≥ κ(1 − ν)Ls²/8 = {need:.4f} A;"
              f" Ls²/A = {ls**2 / tr.area:.4f} (at most √3 for any triangle)")
    print(f"  any triangle: Ls² ≤ √3 A, so α = A/4 ≥ √3 A/8 = {math.sqrt(3) / 8:.4f} A keeps it below for every ν")
    return table


def section_reference_steps():
    print("\n== 9. Element time steps and masses for FS-213 (ρ = 7.85e-9, E = 207000, ν = 0.28)")
    c = wave_speed()
    c_mp = mp.sqrt(mp.mpf(E) / (mp.mpf("7.85e-9") * (1 - mp.mpf("0.28")**2)))
    close("c in f64 vs 30 digits", c, c_mp, rel=1e-15)
    print(f"  c = {c:.15g} mm/s")
    q = Quad(REF_QUAD)
    tr = Tri(REF_QUAD[:3])
    xs = [[mp.mpf(str(v)) for v in row] for row in REF_QUAD]

    def mp_norm(a, b):
        return mp.sqrt(sum((a[k] - b[k])**2 for k in range(3)))

    def mp_cross(u, v):
        return [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]

    # quadrilateral: A from the diagonals, Ls = A/max L
    d31 = [xs[2][k] - xs[0][k] for k in range(3)]
    d42 = [xs[3][k] - xs[1][k] for k in range(3)]
    a_q = mp.sqrt(sum(v * v for v in mp_cross(d31, d42))) / 2
    lmax_q = max(mp_norm(xs[(i + 1) % 4], xs[i]) for i in range(4))
    ls_q = a_q / lmax_q
    close("quad Ls f64 vs 30 digits", ls_of(q), ls_q, rel=1e-15)
    close("quad Ls vs shell.md", ls_of(q), 1.24696477507518, rel=1e-14)
    dt_q = ls_q / c_mp
    close("quad Δte f64 vs 30 digits", ls_of(q) / c, dt_q, rel=1e-15)
    # triangle 1-2-3 of the reference element, in 30 digits by other formulas: Heron's
    # formula for A, and for Ls = 2A/max L the distance of the opposite node from the line of
    # the longest edge, through the foot of the perpendicular
    lens = [mp_norm(xs[(i + 1) % 3], xs[i]) for i in range(3)]
    s_h = sum(lens) / 2
    a_t = mp.sqrt(s_h * (s_h - lens[0]) * (s_h - lens[1]) * (s_h - lens[2]))
    lmax_t = max(lens)
    i_l = lens.index(lmax_t)
    p0, p1, p2 = xs[i_l], xs[(i_l + 1) % 3], xs[(i_l + 2) % 3]
    u_l = [(p1[k] - p0[k]) / lmax_t for k in range(3)]
    proj = sum((p2[k] - p0[k]) * u_l[k] for k in range(3))
    ls_t = mp.sqrt(sum((p2[k] - p0[k] - proj * u_l[k])**2 for k in range(3)))
    close("triangle area: cross product (f64) vs Heron (30 digits)", tr.area, a_t, rel=1e-15)
    close("triangle Ls: 2A/max L (f64) vs the altitude onto the longest edge (30 digits)", ls_of(tr), ls_t,
          rel=1e-15)
    dt_t = ls_t / c_mp
    close("triangle Δte f64 vs 30 digits", ls_of(tr) / c, dt_t, rel=1e-15)
    print(f"  reference quadrilateral: A = {float(a_q):.15g}, max L = {float(lmax_q):.15g},"
          f" Ls = {float(ls_q):.15g}, Δte = {float(dt_q):.15g} s")
    print(f"  reference triangle (nodes 1, 2, 3): A = {float(a_t):.15g}, max L = {float(lmax_t):.15g},"
          f" Ls = 2A/max L = {float(ls_t):.15g}, Δte = {float(dt_t):.15g} s")
    for t0 in (1.0, 0.8):
        m_q, m_t = RHO * t0 * float(a_q), RHO * t0 * float(a_t)
        al_q, al_t = max(t0 * t0 / 12, float(a_q) / 8), max(t0 * t0 / 12, float(a_t) / 4)
        # against the lumped nodal mass and rotary inertia that element() gives the meshes
        _, _, mq_el, iq_el, _ = element("fast", REF_QUAD, t0, STEEL)
        _, _, mt_el, it_el, _ = element("tri", REF_QUAD[:3], t0, STEEL)
        close(f"t0 = {t0}: quadrilateral nodal mass, 30 digits vs element()", mp.mpf("7.85e-9") * mp.mpf(t0) * a_q / 4,
              mq_el, rel=1e-15)
        close(f"t0 = {t0}: triangle nodal mass, 30 digits vs element()", mp.mpf("7.85e-9") * mp.mpf(t0) * a_t / 3,
              mt_el, rel=1e-15)
        close(f"t0 = {t0}: quadrilateral α, max(t0²/12, A/8) vs element()", al_q, iq_el / mq_el, rel=1e-15)
        close(f"t0 = {t0}: triangle α, max(t0²/12, A/4) vs element()", al_t, it_el / mt_el, rel=1e-15)
        close(f"t0 = {t0}: quadrilateral nodal rotary inertia vs element()", al_q * m_q / 4, iq_el, rel=1e-15)
        close(f"t0 = {t0}: triangle nodal rotary inertia vs element()", al_t * m_t / 3, it_el, rel=1e-15)
        print(f"  t0 = {t0}: quadrilateral me = {m_q:.15g} t, α = {al_q:.15g} mm², nodal m = {m_q / 4:.15g},"
              f" I = {al_q * m_q / 4:.15g} t mm²")
        print(f"           triangle me = {m_t:.15g} t, α = {al_t:.15g} mm², nodal m = {m_t / 3:.15g},"
              f" I = {al_t * m_t / 3:.15g} t mm²")


# ---------------------------------------------------------------------------------------
# 10. Lobatto rules
# ---------------------------------------------------------------------------------------

def legendre_pp(n, x):
    p0, p1 = mp.mpf(1), x
    for k in range(2, n + 1):
        p0, p1 = p1, ((2 * k - 1) * x * p1 - (k - 1) * p0) / k
    return p1, n * (x * p1 - p0) / (x * x - 1)


def lobatto_newton(n):
    m = n - 1
    pts = [mp.mpf(-1)]
    for k in range(1, n - 1):
        x = -mp.cos(mp.pi * k / (n - 1))
        for _ in range(100):
            p, dp = legendre_pp(m, x)
            d2p = (2 * x * dp - m * (m + 1) * p) / (1 - x * x)
            dx = dp / d2p
            x -= dx
            if abs(dx) < mp.mpf(10)**-28:
                break
        pts.append(x)
    pts.append(mp.mpf(1))
    wts = [2 / (mp.mpf(n) * (n - 1) * legendre_pp(m, x)[0]**2) if abs(x) < 1 else
           2 / (mp.mpf(n) * (n - 1)) for x in pts]
    return pts, wts


def lobatto_jacobi(n):
    m = n - 2
    beta = [math.sqrt(k * (k + 2) / ((2 * k + 1) * (2 * k + 3))) for k in range(1, m)]
    jm = np.diag(beta, 1) + np.diag(beta, -1) if m > 1 else np.zeros((1, 1))
    pts = np.concatenate([[-1.0], np.sort(np.linalg.eigvalsh(jm)), [1.0]])
    vand = np.vander(pts, n, increasing=True).T
    mom = np.array([2.0 / (k + 1) if k % 2 == 0 else 0.0 for k in range(n)])
    return pts, np.linalg.solve(vand, mom)


def section_lobatto():
    print("\n== 10. Gauss-Lobatto rules through the thickness (Abramowitz and Stegun 1964, Table 25.6)")
    rows = []
    for n in range(3, 10):
        p_mp, w_mp = lobatto_newton(n)
        p_np, w_np = lobatto_jacobi(n)
        close_all(f"Lobatto {n} points", [float(v) for v in p_mp], p_np, rel=1e-14, floor=1.0)
        close_all(f"Lobatto {n} weights", [float(v) for v in w_mp], w_np, rel=1e-13, floor=1.0)
        deg = 2 * n - 3
        for k in range(deg + 2):
            s = sum(w * x**k for x, w in zip(p_mp, w_mp))
            exact = mp.mpf(2) / (k + 1) if k % 2 == 0 else mp.mpf(0)
            if k <= deg:
                check(f"Lobatto {n}: exact for degree {k}", abs(s - exact) < mp.mpf(10)**-25)
            elif k % 2 == 0:
                check(f"Lobatto {n}: not exact for degree {k}", abs(s - exact) > mp.mpf(10)**-10)
        half = [(p, w) for p, w in zip(p_mp, w_mp) if p >= -mp.mpf(10)**-25]
        zs = ", ".join(mp.nstr(abs(p), 22) if abs(p) > 1e-25 else "0" for p, _ in half)
        ws = ", ".join(mp.nstr(w, 22) for _, w in half)
        rows.append(f"  | {n} | {zs} | {ws} |")
    print("  | NIP | ±ζk | wk |")
    print("  |---|---|---|")
    for row in rows:
        print(row)
    print("  each rule is exact for polynomials of degree 2 NIP − 3 and not beyond (30-digit check)")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")  # Greek letters on a Windows console or pipe
    q_ref = section_reference()
    section_projection(q_ref)
    section_shear(q_ref)
    section_forces(q_ref)
    section_stiffness()
    section_patch()
    section_twisted()
    section_time_step()
    section_reference_steps()
    section_lobatto()
    if FAILURES:
        print(f"\n{len(FAILURES)} check(s) failed:")
        for failure in FAILURES:
            print(f"  {failure}")
        sys.exit(1)
    print("\nAll checks agree.")
