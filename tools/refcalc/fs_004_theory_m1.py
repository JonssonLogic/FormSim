"""Reference values for the M1 theory chapters (FS-004).

Computes the numbers quoted in:
- docs/theory/material.md, "Reference values": three plane-stress von Mises steps;
- docs/theory/shell.md, "Reference values": the geometry of one Belytschko-Tsay element and
  the Gauss-Legendre points;
- docs/theory/mesh.md, "Reference values": the quality of the O-grid circle mesh;
- docs/theory/geometry.md, "Reference values": closest points on a triangle.

Each value is computed a second, independent way where one exists:
- material: the Simo-Taylor scalar equation (Simo & Taylor 1986) solved by bisection, and
  Newton's method on the full closest-point residual in (sigma, dlambda);
- element: the identities of B and tau (shell.md, "Area and B" and "Hourglass control");
- Gauss points: numpy's leggauss, and Newton's method in 30-digit arithmetic (mpmath, if
  installed);
- O-grid: the exact area of the inscribed polygon, and the node and element counts;
- closest point: enumeration of the face, the three edges and the three vertices, instead of
  the region test of geometry.md.

Run: python tools/refcalc/fs_004_theory_m1.py
"""

import math

import numpy as np

# ---------------------------------------------------------------------------------------
# Material (docs/theory/material.md)
# ---------------------------------------------------------------------------------------

E, NU = 207000.0, 0.28  # material.md, "Reference values"
G = E / (2 * (1 + NU))
TABLE_EP = [0.0, 0.01, 0.05, 0.2]
TABLE_SY = [300.0, 340.0, 400.0, 480.0]


def sigma_y(ep):
    """Piecewise-linear table, the last segment continued (material.md, "Hardening")."""
    k = len(TABLE_EP) - 2
    for i in range(len(TABLE_EP) - 1):
        if ep <= TABLE_EP[i + 1]:
            k = i
            break
    slope = (TABLE_SY[k + 1] - TABLE_SY[k]) / (TABLE_EP[k + 1] - TABLE_EP[k])
    return TABLE_SY[k] + slope * (ep - TABLE_EP[k])


def von_mises(s):
    """material.md, "Von Mises yield function"."""
    return math.sqrt(s[0] ** 2 - s[0] * s[1] + s[1] ** 2 + 3 * s[2] ** 2)


def trial(sn, de):
    """Elastic predictor with engineering shear (material.md, "Elasticity")."""
    c = E / (1 - NU * NU)
    return (sn[0] + c * (de[0] + NU * de[1]), sn[1] + c * (NU * de[0] + de[1]), sn[2] + G * de[2])


def simo_taylor(sn, epn, de):
    """Method 1: the scalar equation F(dgamma) = 0 of material.md, "Return mapping"."""
    st = trial(sn, de)
    a1t = (st[0] + st[1]) / math.sqrt(2)
    a2t = (st[1] - st[0]) / math.sqrt(2)
    a3t = st[2]
    c1 = E / (3 * (1 - NU))
    c2 = 2 * G

    def state(dg):
        a1 = a1t / (1 + c1 * dg)
        a2 = a2t / (1 + c2 * dg)
        a3 = a3t / (1 + c2 * dg)
        xi = a1 * a1 / 3 + a2 * a2 + 2 * a3 * a3
        dep = dg * math.sqrt(2 * xi / 3)
        sig = ((a1 - a2) / math.sqrt(2), (a1 + a2) / math.sqrt(2), a3)
        return sig, xi, dep

    def f(dg):
        _, xi, dep = state(dg)
        return xi / 2 - sigma_y(epn + dep) ** 2 / 3

    lo, hi = 0.0, 1e-6
    while f(hi) > 0:
        hi *= 2
    for _ in range(400):  # bisection to machine precision
        mid = 0.5 * (lo + hi)
        if mid in (lo, hi):
            break
        if f(mid) > 0:
            lo = mid
        else:
            hi = mid
    dg = 0.5 * (lo + hi)
    sig, _, dep = state(dg)
    # material.md, step 5: elastic part with the stress change, plastic part with the new stress
    de33 = -(NU / E) * (sig[0] - sn[0] + sig[1] - sn[1]) - dg * (sig[0] + sig[1]) / 3
    return sig, dep, de33, dg


def closest_point_newton(sn, epn, de):
    """Method 2: Newton on R = C^-1 (sigma - sigma*) + dl * n(sigma), f = vm(sigma) - sy."""
    st = np.array(trial(sn, de))
    cinv = np.array([[1 / E, -NU / E, 0], [-NU / E, 1 / E, 0], [0, 0, 1 / G]])

    def grad(s):  # d(von Mises)/d(sigma), engineering-shear conjugate
        v = von_mises(s)
        return np.array([(2 * s[0] - s[1]) / (2 * v), (2 * s[1] - s[0]) / (2 * v), 3 * s[2] / v])

    def resid(x):
        s, dl = x[:3], x[3]
        r = cinv @ (s - st) + dl * grad(s)
        return np.append(r, von_mises(s) - sigma_y(epn + dl))

    x = np.append(st, 0.0)
    for _ in range(100):
        r = resid(x)
        jac = np.zeros((4, 4))
        for j in range(4):
            h = 1e-7 * max(abs(x[j]), 1e-3)
            xp, xm = x.copy(), x.copy()
            xp[j] += h
            xm[j] -= h
            jac[:, j] = (resid(xp) - resid(xm)) / (2 * h)
        dx = np.linalg.solve(jac, -r)
        x = x + dx
        if np.max(np.abs(dx)) < 1e-14 * max(1.0, np.max(np.abs(x))):
            break
    s, dl = x[:3], x[3]
    n = grad(s)
    de33 = -(NU / E) * (s[0] - sn[0] + s[1] - sn[1]) - dl * (n[0] + n[1])
    return tuple(float(v) for v in s), float(dl), float(de33)


def material():
    print("== material.md: plane-stress von Mises steps (E = 207000 MPa, nu = 0.28)")
    cases = [
        ("A", (0.0, 0.0, 0.0), 0.0, (0.004, -0.001, 0.003)),
        ("B", (0.0, 0.0, 0.0), 0.0, (0.02, -0.005, 0.01)),
        ("C", (250.0, 120.0, 60.0), 0.03, (-0.002, 0.006, -0.004)),
    ]
    for name, sn, epn, de in cases:
        s1, dep1, de33_1, dg = simo_taylor(sn, epn, de)
        s2, dep2, de33_2 = closest_point_newton(sn, epn, de)
        rel = max(
            max(abs(a - b) / max(abs(b), 1.0) for a, b in zip(s1, s2)),
            abs(dep1 - dep2) / dep2,
            abs(de33_1 - de33_2) / abs(de33_2),
        )
        print(f"case {name}: sigma_n = {sn} MPa, ep_n = {epn}, deps = {de}")
        print(f"  sigma_n+1 (MPa)  = ({s1[0]:.15g}, {s1[1]:.15g}, {s1[2]:.15g})")
        print(f"  d ep             = {dep1:.15g}")
        print(f"  d eps33          = {de33_1:.15g}")
        print(f"  d gamma (1/MPa)  = {dg:.15g}")
        print(f"  method 2 differs by {rel:.1e} relative;"
              f" yield check {abs(von_mises(s1) - sigma_y(epn + dep1)) / sigma_y(epn + dep1):.1e}")


# ---------------------------------------------------------------------------------------
# Shell element (docs/theory/shell.md)
# ---------------------------------------------------------------------------------------


def element():
    print("== shell.md: element geometry")
    x = np.array([[0.0, 0.0, 0.0], [2.0, 0.0, 0.1], [2.2, 1.5, 0.0], [-0.1, 1.2, 0.1]])
    r31, r42, r21 = x[2] - x[0], x[3] - x[1], x[1] - x[0]
    s3 = np.cross(r31, r42)  # shell.md, "Corotational frame"
    e3 = s3 / np.linalg.norm(s3)
    s1 = r21 - (r21 @ e3) * e3
    e1 = s1 / np.linalg.norm(s1)
    e2 = np.cross(e3, e1)
    xc = x.mean(axis=0)
    xh, yh, zh = (x - xc) @ e1, (x - xc) @ e2, (x - xc) @ e3
    two_a = (xh[2] - xh[0]) * (yh[3] - yh[1]) - (xh[3] - xh[1]) * (yh[2] - yh[0])  # "Area and B"
    b1 = np.array([yh[1] - yh[3], yh[2] - yh[0], yh[3] - yh[1], yh[0] - yh[2]]) / two_a
    b2 = np.array([xh[3] - xh[1], xh[0] - xh[2], xh[1] - xh[3], xh[2] - xh[0]]) / two_a
    h = np.array([1.0, -1.0, 1.0, -1.0])
    tau = h - (h @ xh) * b1 - (h @ yh) * b2  # "Hourglass control"
    edges = [np.linalg.norm(x[(i + 1) % 4] - x[i]) for i in range(4)]
    fmt = lambda v: "(" + ", ".join(f"{float(c):.15g}" for c in v) + ")"
    print(f"  e1 {fmt(e1)}  e2 {fmt(e2)}  e3 {fmt(e3)}")
    print(f"  xhat {fmt(xh)}  yhat {fmt(yh)}  zhat {fmt(zh)}")
    print(f"  A = {two_a / 2:.15g}   (|r31 x r42|/2 = {np.linalg.norm(s3) / 2:.15g})")
    print(f"  B1 = {fmt(b1)}")
    print(f"  B2 = {fmt(b2)}")
    print(f"  tau = {fmt(tau)}")
    print(f"  BB = {float(b1 @ b1 + b2 @ b2):.15g}")
    print(f"  max L = {max(edges):.15g}, Ls = {two_a / 2 / max(edges):.15g}")
    checks = [b1.sum(), b2.sum(), b1 @ xh - 1, b1 @ yh, b2 @ xh, b2 @ yh - 1, b1 @ h, b2 @ h,
              tau @ xh, tau @ yh, tau.sum()]
    print(f"  identities: largest deviation {max(abs(float(c)) for c in checks):.1e}")


def gauss():
    print("== shell.md: Gauss-Legendre points (numpy) and a 30-digit check")
    try:
        import mpmath as mp
    except ImportError:
        mp = None
    for n in (3, 5, 7):
        x, w = np.polynomial.legendre.leggauss(n)
        print(f"  NIP {n}: points {[f'{v:.16g}' for v in x[n // 2:]]}")
        print(f"          weights {[f'{v:.16g}' for v in w[n // 2:]]}")
        if mp is not None:
            mp.mp.dps = 30
            worst = 0.0
            for k in range(n // 2, n):
                xk = mp.findroot(lambda t: mp.legendre(n, t), mp.mpf(float(x[k])))
                dp = mp.diff(lambda t: mp.legendre(n, t), xk)
                wk = 2 / ((1 - xk ** 2) * dp ** 2)
                print(f"          30 digits: {mp.nstr(xk, 22)}  {mp.nstr(wk, 22)}")
                worst = max(worst, abs(float(xk) - x[k]), abs(float(wk) - w[k]))
            print(f"          numpy differs by at most {worst:.1e}")


# ---------------------------------------------------------------------------------------
# Circle mesh (docs/theory/mesh.md)
# ---------------------------------------------------------------------------------------


def ogrid(radius, h):
    """The O-grid of mesh.md, "Circle", with its node and element numbering."""
    s = radius / 2
    n = max(2, round((2 * s + math.pi * radius / 2) / (2 * h)))
    m_max = max(1, round((radius - s) / h))
    nodes = []
    for j in range(n + 1):
        for i in range(n + 1):
            nodes.append((-s + 2 * s * i / n, -s + 2 * s * j / n))

    def square_index(p):
        b, k = divmod(p, n)
        i, j = [(n, k), (n - k, n), (0, n - k), (k, 0)][b]
        return j * (n + 1) + i

    for m in range(1, m_max + 1):
        for p in range(4 * n):
            sp = np.array(nodes[square_index(p)])
            phi = -math.pi / 4 + p * math.pi / (2 * n)
            cp = np.array([radius * math.cos(phi), radius * math.sin(phi)])
            q = (1 - m / m_max) * sp + (m / m_max) * cp
            nodes.append((float(q[0]), float(q[1])))

    def ring(m, p):
        p %= 4 * n
        if m == 0:
            return square_index(p)
        return (n + 1) ** 2 + (m - 1) * 4 * n + p

    elems = []
    for j in range(n):
        for i in range(n):
            a = j * (n + 1) + i
            elems.append([a, a + 1, a + n + 2, a + n + 1])
    for m in range(m_max):
        for p in range(4 * n):
            elems.append([ring(m, p), ring(m + 1, p), ring(m + 1, p + 1), ring(m, p + 1)])
    return np.array(nodes), elems, n, m_max


def quality(pts, elems):
    """mesh.md, "Quality metrics", for a planar mesh with normal +Z."""
    angles, ratios, jratios, sizes, area = [], [], [], [], 0.0
    for el in elems:
        p = pts[el]
        e = [p[(i + 1) % 4] - p[i] for i in range(4)]
        lens = [float(np.linalg.norm(v)) for v in e]
        jac = []
        for i in range(4):
            a, b = e[i], -e[i - 1]
            jac.append(a[0] * b[1] - a[1] * b[0])
            cosang = (a @ b) / (np.linalg.norm(a) * np.linalg.norm(b))
            angles.append(math.degrees(math.acos(max(-1.0, min(1.0, cosang)))))
        ratios.append(max(lens) / min(lens))
        jratios.append(min(jac) / max(jac))
        sizes.append(sum(lens) / 4)
        d1, d2 = p[2] - p[0], p[3] - p[1]
        area += 0.5 * (d1[0] * d2[1] - d1[1] * d2[0])
    return min(angles), max(angles), max(ratios), min(jratios), min(sizes), max(sizes), area


def mesh():
    print("== mesh.md: O-grid circle meshes")
    for radius, h in [(50.0, 2.0), (100.0, 2.0), (25.0, 5.0)]:
        pts, elems, n, m = ogrid(radius, h)
        amin, amax, ar, jr, smin, smax, area = quality(pts, elems)
        exact = 2 * n * radius ** 2 * math.sin(math.pi / (2 * n))
        assert len(pts) == (n + 1) ** 2 + 4 * n * m and len(elems) == n * n + 4 * n * m
        print(f"  R = {radius}, h = {h}: N = {n}, M = {m}, {len(pts)} nodes, {len(elems)} elements")
        print(f"    angles {amin:.2f} to {amax:.2f} deg, max aspect ratio {ar:.3f},"
              f" min Jacobian ratio {jr:.3f}, size/h {smin / h:.3f} to {smax / h:.3f}")
        print(f"    area/(pi R^2) = {area / (math.pi * radius ** 2):.6f};"
              f" exact polygon area differs by {abs(area - exact) / exact:.1e} relative")


# ---------------------------------------------------------------------------------------
# Closest point on a triangle (docs/theory/geometry.md)
# ---------------------------------------------------------------------------------------


def closest_by_enumeration(x, a, b, c):
    """Independent of the region test: try the face, each edge and each vertex."""
    best = None
    n = np.cross(b - a, c - a)
    q = x - ((x - a) @ n) / (n @ n) * n  # projection onto the plane
    # barycentric coordinates of q
    v0, v1, v2 = b - a, c - a, q - a
    d00, d01, d11, d20, d21 = v0 @ v0, v0 @ v1, v1 @ v1, v2 @ v0, v2 @ v1
    den = d00 * d11 - d01 * d01
    v, w = (d11 * d20 - d01 * d21) / den, (d00 * d21 - d01 * d20) / den
    if v >= 0 and w >= 0 and v + w <= 1:
        best = ("face", q)
    candidates = [] if best is None else [best]
    for name, p0, p1 in [("edge ab", a, b), ("edge bc", b, c), ("edge ac", a, c)]:
        t = ((x - p0) @ (p1 - p0)) / ((p1 - p0) @ (p1 - p0))
        if 0 < t < 1:
            candidates.append((name, p0 + t * (p1 - p0)))
    for name, p0 in [("vertex a", a), ("vertex b", b), ("vertex c", c)]:
        candidates.append((name, p0))
    return min(candidates, key=lambda cp: float((x - cp[1]) @ (x - cp[1])))


def closest():
    print("== geometry.md: closest points on a = (0,0,0), b = (1,0,0), c = (0,1,0)")
    a, b, c = np.array([0.0, 0, 0]), np.array([1.0, 0, 0]), np.array([0.0, 1, 0])
    for x in [(0.25, 0.25, 1), (-1, -1, 0), (2, -0.5, 0), (0.5, -1, 0.5), (1, 1, 0), (-0.5, 0.5, 0)]:
        xa = np.array(x, dtype=float)
        feature, p = closest_by_enumeration(xa, a, b, c)
        print(f"  x = {x}: {feature}, p = {tuple(float(v) for v in p)},"
              f" squared distance {float((xa - p) @ (xa - p)):.15g}")


if __name__ == "__main__":
    material()
    element()
    gauss()
    mesh()
    closest()
