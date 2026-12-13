"""Reference values for the M1 theory chapters (FS-004).

Computes the numbers quoted in the "Reference values" sections of docs/theory/material.md,
shell.md, explicit.md, mesh.md and geometry.md. Each value is computed a second, independent
way where one exists, and the script exits with status 1 if any pair disagrees:

- material: the Simo-Taylor scalar equation solved by bisection, against Newton's method on
  the full closest-point residual in (sigma, dlambda); an elastic step through C and C^-1;
  the tolerance of material.md against the step solved in 30 digits at the edges of the
  convergence criterion;
- element: the identities of B and tau; the frame of a rotated and translated copy against
  the rotated frame; the membrane hourglass rates of a rigid rotation against their closed
  form, and with the correction of Belytschko, Lin and Tsay (1984), eq. (B.11), against zero;
  the hourglass forces against equilibrium and against the power Q . qdot; the hourglass
  constants against their closed forms on a square;
- Gauss points: numpy's leggauss against Newton's method on the Legendre polynomial in
  30-digit arithmetic (mpmath, required);
- stability: the highest frequency of free meshes by two eigenvalue routines (symmetric and
  general), and the closed form for one square element;
- explicit: the stroke in closed form against quadrature of its velocity, and its velocity
  against numerical differentiation; central differences against their closed-form
  discrete solution; the two forms of the variable-step update; the penalty bounce against
  its continuous limit;
- O-grid: the node and element counts against the unique node positions and Euler's
  formula, the area against the exact inscribed polygon, and the rounding of N and M
  against decimal rounding;
- closest point: the region test of geometry.md against enumeration of the face, the edges
  and the vertices.

Run: python tools/refcalc/fs_004_theory_m1.py
"""

import math
import random
import sys
from decimal import ROUND_HALF_UP, Decimal

import numpy as np

try:
    import mpmath as mp
except ImportError:
    sys.exit("fs_004_theory_m1.py needs mpmath for its 30-digit checks: pip install mpmath")

# Set once: mp.diff and mp.quad raise the precision internally, and a function that reset it
# inside them would lose their extra digits.
mp.mp.dps = 30

FAILURES = []


def check(what, ok):
    """Record a failed check; the script exits with status 1 at the end if there is one."""
    if not ok:
        FAILURES.append(what)


def close(what, a, b, rel=1e-13, floor=0.0):
    """Check |a - b| <= rel * max(|a|, |b|, floor); return the relative deviation."""
    a, b = float(a), float(b)
    scale = max(abs(a), abs(b), floor)
    dev = abs(a - b) / scale if scale > 0 else 0.0
    check(f"{what}: {a!r} against {b!r}", dev <= rel)
    return dev


def fmt(values, digits=15):
    return "(" + ", ".join(f"{float(v):.{digits}g}" for v in values) + ")"


# ---------------------------------------------------------------------------------------
# Material (docs/theory/material.md)
# ---------------------------------------------------------------------------------------

E, NU = 207000.0, 0.28  # material.md, "Reference values"
G = E / (2 * (1 + NU))
TABLE_EP = [0.0, 0.01, 0.05, 0.2]
TABLE_SY = [300.0, 340.0, 400.0, 480.0]
SWIFT_K, SWIFT_E0, SWIFT_N = 550.0, 0.01, 0.22  # illustrative, material.md


def sy_table(ep):
    """Piecewise-linear table, the last segment continued (material.md, "Hardening")."""
    k = len(TABLE_EP) - 2
    for i in range(len(TABLE_EP) - 1):
        if ep <= TABLE_EP[i + 1]:
            k = i
            break
    slope = (TABLE_SY[k + 1] - TABLE_SY[k]) / (TABLE_EP[k + 1] - TABLE_EP[k])
    return TABLE_SY[k] + slope * (ep - TABLE_EP[k])


def sy_swift(ep):
    """Swift hardening (material.md, "Hardening")."""
    return SWIFT_K * (SWIFT_E0 + ep) ** SWIFT_N


def von_mises(s):
    """material.md, "Von Mises yield function"."""
    return math.sqrt(s[0] ** 2 - s[0] * s[1] + s[1] ** 2 + 3 * s[2] ** 2)


def trial(sn, de):
    """Elastic predictor with engineering shear (material.md, "Elasticity")."""
    c = E / (1 - NU * NU)
    return (sn[0] + c * (de[0] + NU * de[1]), sn[1] + c * (NU * de[0] + de[1]), sn[2] + G * de[2])


def return_map(sn, epn, de, sy):
    """Method 1: material.md, "Return mapping", with F(dgamma) = 0 solved by bisection."""
    st = trial(sn, de)
    if von_mises(st) <= sy(epn):  # step 2: elastic, no tolerance
        return st, 0.0, -(NU / E) * (st[0] - sn[0] + st[1] - sn[1]), 0.0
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
        sig = ((a1 - a2) / math.sqrt(2), (a1 + a2) / math.sqrt(2), a3)
        return sig, dg * math.sqrt(2 * xi / 3), xi

    def f(dg):
        _, dep, xi = state(dg)
        return xi / 2 - sy(epn + dep) ** 2 / 3

    lo, hi = 0.0, 1e-6
    while f(hi) > 0:
        hi *= 2
    while True:  # bisection to adjacent doubles
        mid = 0.5 * (lo + hi)
        if mid in (lo, hi):
            break
        if f(mid) > 0:
            lo = mid
        else:
            hi = mid
    dg = 0.5 * (lo + hi)
    sig, dep, _ = state(dg)
    # step 5: elastic part with the stress change, plastic part with the new stress
    de33 = -(NU / E) * (sig[0] - sn[0] + sig[1] - sn[1]) - dg * (sig[0] + sig[1]) / 3
    return sig, dep, de33, dg


def closest_point_newton(sn, epn, de, sy):
    """Method 2: Newton on R = C^-1 (sigma - sigma*) + dl n(sigma), f = vm(sigma) - sy."""
    st = np.array(trial(sn, de))
    cinv = np.array([[1 / E, -NU / E, 0], [-NU / E, 1 / E, 0], [0, 0, 1 / G]])

    def grad(s):  # d(von Mises)/d(sigma), the conjugate of engineering shear
        v = von_mises(s)
        return np.array([(2 * s[0] - s[1]) / (2 * v), (2 * s[1] - s[0]) / (2 * v), 3 * s[2] / v])

    def resid(x):
        s, dl = x[:3], x[3]
        r = cinv @ (s - st) + dl * grad(s)
        return np.append(r, von_mises(s) - sy(epn + dl))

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
        if np.all(np.abs(dx) <= 1e-15 * np.abs(x)):
            break
    s, dl = x[:3], float(x[3])
    if abs(von_mises(s) - sy(epn + dl)) > 1e-12 * sy(epn + dl):
        raise RuntimeError("the closest-point Newton iteration did not converge")
    n = grad(s)
    de33 = -(NU / E) * (s[0] - sn[0] + s[1] - sn[1]) - dl * (n[0] + n[1])
    return tuple(float(v) for v in s), dl, float(de33)


def criterion_spread(sn, epn, de, sy):
    """How far a return map that stops at material.md's criterion, |F| <= 1e-12 sy^2/3, can
    lie from the root. The step is solved in 30 digits for F = 0 and for F = +-1e-12 sy^2/3.
    Returns the largest relative change of sigma (normwise, then per nonzero component),
    d ep, d eps33 and d gamma."""
    e, nu = mp.mpf(E), mp.mpf(NU)
    g = e / (2 * (1 + nu))
    sn = [mp.mpf(x) for x in sn]
    c = e / (1 - nu * nu)
    st = (sn[0] + c * (de[0] + nu * de[1]), sn[1] + c * (nu * de[0] + de[1]), sn[2] + g * de[2])
    a1t = (st[0] + st[1]) / mp.sqrt(2)
    a2t = (st[1] - st[0]) / mp.sqrt(2)
    c1, c2 = e / (3 * (1 - nu)), 2 * g

    def state(dg):
        a1, a2, a3 = a1t / (1 + c1 * dg), a2t / (1 + c2 * dg), st[2] / (1 + c2 * dg)
        xi = a1 * a1 / 3 + a2 * a2 + 2 * a3 * a3
        sig = ((a1 - a2) / mp.sqrt(2), (a1 + a2) / mp.sqrt(2), a3)
        de33 = -(nu / e) * (sig[0] - sn[0] + sig[1] - sn[1]) - dg * (sig[0] + sig[1]) / 3
        return sig, dg * mp.sqrt(2 * xi / 3), de33, xi

    def root(shift):
        def f(dg):
            _, dep, _, xi = state(dg)
            third = sy(epn + dep) ** 2 / 3
            return xi / 2 - third - shift * mp.mpf("1e-12") * third

        lo, hi = mp.mpf(0), mp.mpf("1e-6")
        while f(hi) > 0:
            hi *= 2
        for _ in range(120):
            mid = (lo + hi) / 2
            lo, hi = (mid, hi) if f(mid) > 0 else (lo, mid)
        return (lo + hi) / 2

    g0 = root(0)
    s0, p0, t0, _ = state(g0)
    spread = [mp.mpf(0)] * 5
    for shift in (1, -1):
        g1 = root(shift)
        s1, p1, t1, _ = state(g1)
        norm = mp.sqrt(sum((a - b) ** 2 for a, b in zip(s1, s0)) / sum(b * b for b in s0))
        comp = max(abs(a - b) / abs(b) for a, b in zip(s1, s0) if b != 0)
        new = (norm, comp, abs(p1 - p0) / p0, abs(t1 - t0) / abs(t0), abs(g1 - g0) / g0)
        spread = [max(a, b) for a, b in zip(spread, new)]
    return [float(x) for x in spread]


def material():
    print("== material.md: plane-stress von Mises steps (E = 207000 MPa, nu = 0.28)")
    cases = [
        ("A", sy_table, (0.0, 0.0, 0.0), 0.0, (0.004, -0.001, 0.003)),
        ("B", sy_table, (0.0, 0.0, 0.0), 0.0, (0.02, -0.005, 0.01)),
        ("C", sy_table, (250.0, 120.0, 60.0), 0.03, (-0.002, 0.006, -0.004)),
        ("D", sy_table, (250.0, 120.0, 60.0), 0.03, (0.0005, 0.0, 0.0)),
        ("E", sy_table, (470.0, 0.0, 0.0), 0.19, (0.03, -0.015, 0.0)),
        ("F", sy_swift, (0.0, 0.0, 0.0), 0.0, (0.01, 0.002, 0.004)),
    ]
    worst = 0.0
    for name, sy, sn, epn, de in cases:
        s1, dep1, de33_1, dg = return_map(sn, epn, de, sy)
        print(f"case {name}: sigma_n = {sn} MPa, ep_n = {epn}, deps = {de}")
        print(f"  sigma_n+1 (MPa) = {fmt(s1)}")
        print(f"  d ep = {dep1:.15g}   d eps33 = {de33_1:.15g}   d gamma (1/MPa) = {dg:.15g}")
        if dep1 == 0.0:
            # an elastic step: C^-1 applied to the stress change gives the strain back
            ds = np.array(s1) - np.array(sn)
            back = np.array([[1 / E, -NU / E, 0], [-NU / E, 1 / E, 0], [0, 0, 1 / G]]) @ ds
            scale = max(abs(d) for d in de)
            for i in range(3):
                worst = max(worst, close(f"case {name} C^-1 component {i}", back[i], de[i],
                                         rel=1e-14, floor=scale))
            vm = von_mises(s1)
            print(f"  elastic: von Mises {vm:.15g} MPa, sigma_y(ep_n) = {sy(epn):.15g},"
                  f" sigma_y(0) = {sy(0.0):.15g}")
            check(f"case {name} lies between sigma_y(0) and sigma_y(ep_n)", sy(0.0) < vm <= sy(epn))
            continue
        s2, dl, de33_2 = closest_point_newton(sn, epn, de, sy)
        scale = max(abs(s) for s in s1)  # stress components relative to the largest one
        devs = [close(f"case {name} sigma {i}", s1[i], s2[i], rel=1e-14, floor=scale)
                for i in range(3)]
        devs.append(close(f"case {name} d ep", dep1, dl, rel=1e-14))
        devs.append(close(f"case {name} d eps33", de33_1, de33_2, rel=1e-14))
        # the two plastic multipliers: dgamma = 3 dlambda / (2 sigma_bar)
        devs.append(close(f"case {name} d gamma", dg, 3 * dl / (2 * von_mises(s2)), rel=1e-13))
        yield_dev = abs(von_mises(s1) - sy(epn + dep1)) / sy(epn + dep1)
        check(f"case {name} yield condition", yield_dev <= 1e-15)
        print(f"  method 2 differs by {max(devs):.1e} relative; yield condition {yield_dev:.1e}")
        worst = max(worst, *devs)
        # material.md's tolerance: what an implementation stopping at the criterion may differ
        sp = criterion_spread(sn, epn, de, sy)
        check(f"case {name}: stopping at the criterion stays within 1e-12 (normwise sigma,"
              f" relative d ep, d eps33, d gamma)", max(sp[0], sp[2], sp[3], sp[4]) <= 1e-12)
        print(f"  stopping at |F| = 1e-12 sy^2/3 moves sigma {sp[0]:.1e} normwise"
              f" ({sp[1]:.1e} per component), d ep {sp[2]:.1e}, d eps33 {sp[3]:.1e},"
              f" d gamma {sp[4]:.1e}")
        if name == "E":
            check("case E: per component, stopping at the criterion moves sigma beyond 1e-12",
                  sp[1] > 1e-12)
        if name == "E":
            check("case E ends beyond the table", epn + dep1 > TABLE_EP[-1])
            print(f"  ep_n+1 = {epn + dep1:.15g}, beyond the last table point 0.2")
    print(f"  all cases: the two methods agree to {worst:.1e} relative")


# ---------------------------------------------------------------------------------------
# Shell element (docs/theory/shell.md)
# ---------------------------------------------------------------------------------------

X_REF = np.array([[0.0, 0.0, 0.0], [2.0, 0.0, 0.1], [2.2, 1.5, 0.0], [-0.1, 1.2, 0.1]])
KAPPA = 5.0 / 6.0
H = np.array([1.0, -1.0, 1.0, -1.0])


def frame(x):
    """shell.md, "Corotational frame": the columns are e1, e2, e3."""
    r31, r42, r21 = x[2] - x[0], x[3] - x[1], x[1] - x[0]
    s3 = np.cross(r31, r42)
    e3 = s3 / np.linalg.norm(s3)
    s1 = r21 - (r21 @ e3) * e3
    e1 = s1 / np.linalg.norm(s1)
    return np.column_stack([e1, np.cross(e3, e1), e3])


def local(x):
    """The frame and the local coordinates about the centroid."""
    fr = frame(x)
    loc = (x - x.mean(axis=0)) @ fr
    return fr, loc[:, 0], loc[:, 1], loc[:, 2]


def b_and_tau(xh, yh):
    """shell.md, "Area and B" and "Hourglass control"."""
    two_a = (xh[2] - xh[0]) * (yh[3] - yh[1]) - (xh[3] - xh[1]) * (yh[2] - yh[0])
    b1 = np.array([yh[1] - yh[3], yh[2] - yh[0], yh[3] - yh[1], yh[0] - yh[2]]) / two_a
    b2 = np.array([xh[3] - xh[1], xh[0] - xh[2], xh[1] - xh[3], xh[2] - xh[0]]) / two_a
    tau = H - (H @ xh) * b1 - (H @ yh) * b2
    return two_a / 2, b1, b2, tau


def hourglass_constants(area, bb, t, rm=0.05, rb=0.05, rw=0.05):
    """shell.md, "Hourglass control", after Belytschko, Lin and Tsay (1984), eq. (4.8)."""
    return (rm * E * t * area * bb / 8, rb * E * t ** 3 * area * bb / 192,
            rw * KAPPA * G * t ** 3 * bb / 12)


def hourglass_rates(tau, zw, vh, th):
    """shell.md, "Hourglass control": the membrane, bending and w-mode rates from the local
    nodal velocities vh and angular velocities th (4 x 3 each). The membrane rates carry the
    warping correction of Belytschko, Lin and Tsay (1984), eq. (B.11), with the mean nodal
    angular velocity: 4 zw times the mean is zw times the sum."""
    q_m = np.array([tau @ vh[:, 0] - zw * th[:, 1].sum(), tau @ vh[:, 1] + zw * th[:, 0].sum()])
    q_b = np.array([tau @ th[:, 0], tau @ th[:, 1]])
    return q_m, q_b, float(tau @ vh[:, 2])


def hourglass_forces(tau, zw, q_m, q_b, q_w):
    """shell.md, "Hourglass control": nodal forces and moments in the element frame, including
    the moments conjugate to the corrected membrane rates."""
    f = np.column_stack([tau * q_m[0], tau * q_m[1], tau * q_w])
    m = np.column_stack([tau * q_b[0] + zw * q_m[1], tau * q_b[1] - zw * q_m[0], np.zeros(4)])
    return f, m


def rotation(axis, angle):
    u = np.asarray(axis, dtype=float) / np.linalg.norm(axis)
    k = np.array([[0, -u[2], u[1]], [u[2], 0, -u[0]], [-u[1], u[0], 0]])
    return np.eye(3) + math.sin(angle) * k + (1 - math.cos(angle)) * (k @ k)


def element():
    print("== shell.md: element geometry")
    fr, xh, yh, zh = local(X_REF)
    area, b1, b2, tau = b_and_tau(xh, yh)
    bb = float(b1 @ b1 + b2 @ b2)
    print(f"  e1 {fmt(fr[:, 0])}  e2 {fmt(fr[:, 1])}  e3 {fmt(fr[:, 2])}")
    print(f"  xhat {fmt(xh)}  yhat {fmt(yh)}  zhat {fmt(zh)}")
    s3 = np.cross(X_REF[2] - X_REF[0], X_REF[3] - X_REF[1])
    close("A from B against |r31 x r42|/2", area, np.linalg.norm(s3) / 2, rel=1e-15)
    print(f"  A = {area:.15g}")
    print(f"  B1 = {fmt(b1)}")
    print(f"  B2 = {fmt(b2)}")
    print(f"  tau = {fmt(tau)}")
    print(f"  BB = {bb:.15g}")
    edges3 = [np.linalg.norm(X_REF[(i + 1) % 4] - X_REF[i]) for i in range(4)]
    edges2 = [math.hypot(xh[(i + 1) % 4] - xh[i], yh[(i + 1) % 4] - yh[i]) for i in range(4)]
    print(f"  3-D edges {fmt(edges3)}: max L = {max(edges3):.15g}, Ls = {area / max(edges3):.15g}")
    print(f"  (projected edges would give Ls = {area / max(edges2):.15g}: wrong)")
    identities = [b1.sum(), b2.sum(), b1 @ xh - 1, b1 @ yh, b2 @ xh, b2 @ yh - 1, b1 @ H, b2 @ H,
                  tau @ xh, tau @ yh, tau.sum(), zh[0] * H @ H / 4 - zh @ H / 4 * 1.0]
    worst = max(abs(float(c)) for c in identities)
    check(f"B and tau identities ({worst:.1e})", worst <= 1e-15)
    close("zhat = zw h", float(np.max(np.abs(zh - zh[0] * H))), 0.0, rel=1.0, floor=1e-16)
    print(f"  identities: largest deviation {worst:.1e}; zw = {zh[0]:.15g}")

    # A rotated and translated copy: frame R E, the same local coordinates, A, B and tau.
    rot = rotation((1.0, 2.0, 3.0), 0.7)
    shift = np.array([10.0, -5.0, 3.0])
    xr = X_REF @ rot.T + shift
    frr, xhr, yhr, zhr = local(xr)
    print("  rotated copy: x' = R x + d, R by 0.7 rad about (1, 2, 3)/sqrt(14), d = (10, -5, 3)")
    for i, label in enumerate(("e1'", "e2'", "e3'")):
        print(f"    {label} = {fmt(frr[:, i])}")
        for k in range(3):
            close(f"rotated frame {label}[{k}]", frr[k, i], (rot @ fr)[k, i], rel=1e-14, floor=1.0)
    area_r, b1r, b2r, taur = b_and_tau(xhr, yhr)
    edges_r = [np.linalg.norm(xr[(i + 1) % 4] - xr[i]) for i in range(4)]
    close("rotated copy A", area_r, area, rel=1e-13)
    close("rotated copy Ls", area_r / max(edges_r), area / max(edges3), rel=1e-13)
    for name, a, b in (("xhat", xhr, xh), ("yhat", yhr, yh), ("zhat", zhr, zh), ("B1", b1r, b1),
                       ("B2", b2r, b2), ("tau", taur, tau)):
        for k in range(4):
            close(f"rotated copy {name}[{k}]", a[k], b[k], rel=1e-13, floor=1.0)

    # Hourglass rates of a rigid motion (Belytschko, Lin and Tsay 1984, Appendix B): the
    # uncorrected membrane rates are 4 zw (w_y, -w_x), from v = w x x with zhat = zw h; the
    # corrected rates, and the bending and w-mode rates, are zero.
    zw = zh[0]
    w_hat = np.array([0.003, 0.01, 0.02])  # angular velocity times dt, element components
    v0 = np.array([0.5, -0.2, 0.1])  # translation times dt, global components
    vh = (np.cross(fr @ w_hat, X_REF - X_REF.mean(axis=0)) + v0) @ fr  # local, times dt
    th = np.tile(w_hat, (4, 1))
    raw = np.array([tau @ vh[:, 0], tau @ vh[:, 1]])
    expected = np.array([4 * zw * w_hat[1], -4 * zw * w_hat[0]])
    q_m, q_b, q_w = hourglass_rates(tau, zw, vh, th)
    scale = float(np.max(np.abs(vh)))  # round-off is relative to the nodal velocities
    for k in range(2):
        close(f"rigid motion: uncorrected q_M[{k}] against 4 zw (w_y, -w_x)", raw[k], expected[k],
              rel=1e-14, floor=scale)
        close(f"rigid motion: corrected q_M[{k}]", q_m[k], 0.0, rel=1e-14, floor=scale)
        close(f"rigid motion: q_B[{k}]", q_b[k], 0.0, rel=1e-14, floor=scale)
    close("rigid motion: q_W", q_w, 0.0, rel=1e-14, floor=scale)
    print(f"  rigid motion, w dt = {fmt(w_hat)}, v0 dt = {fmt(v0)}:")
    print(f"    q_M dt without the correction = {fmt(raw)}; with (B.11)"
          f" ({q_m[0]:.1e}, {q_m[1]:.1e}); q_B dt ({q_b[0]:.1e}, {q_b[1]:.1e}); q_W dt {q_w:.1e}")

    # Hourglass forces: with the conjugate moments they are self-equilibrated also on a warped
    # element, and their power is Q . qdot for any velocities.
    rng = random.Random(105)
    qm_res = np.array([rng.uniform(-1, 1) for _ in range(2)])
    qb_res = np.array([rng.uniform(-1, 1) for _ in range(2)])
    qw_res = rng.uniform(-1, 1)
    f, m = hourglass_forces(tau, zw, qm_res, qb_res, qw_res)
    pos = np.column_stack([xh, yh, zh])
    net_f = f.sum(axis=0)
    net_m = (np.cross(pos, f) + m).sum(axis=0)
    no_conj = np.cross(pos, f).sum(axis=0) + np.array([tau.sum() * qb_res[0], tau.sum() * qb_res[1], 0])
    for k in range(3):
        close(f"hourglass net force[{k}]", net_f[k], 0.0, rel=1e-15, floor=1.0)
        close(f"hourglass net moment[{k}]", net_m[k], 0.0, rel=1e-15, floor=1.0)
    close("net moment without the conjugate moments, x", no_conj[0], -4 * zw * qm_res[1], rel=1e-13)
    close("net moment without the conjugate moments, y", no_conj[1], 4 * zw * qm_res[0], rel=1e-13)
    vr = np.array([[rng.uniform(-1, 1) for _ in range(3)] for _ in range(4)])
    tr = np.array([[rng.uniform(-1, 1) for _ in range(3)] for _ in range(4)])
    q_m, q_b, q_w = hourglass_rates(tau, zw, vr, tr)
    close("hourglass power: nodes against Q . qdot", (f * vr).sum() + (m * tr).sum(),
          qm_res @ q_m + qb_res @ q_b + qw_res * q_w, rel=1e-14, floor=1.0)
    print(f"  hourglass forces from random Q: net force {fmt(net_f, 2)}, net moment {fmt(net_m, 2)};"
          f" without the conjugate moments the net moment is {fmt(no_conj, 6)}"
          f" = (-4 zw Q_My, 4 zw Q_Mx, 0)")

    # Hourglass constants, eq. (4.8), for the reference element and against a square.
    for t in (1.0, 0.8):
        cm, cb, cw = hourglass_constants(area, bb, t)
        print(f"  t = {t}: C_M = {cm:.15g} N/mm, C_B = {cb:.15g} N mm, C_W = {cw:.15g} N/mm")
    a, t = 2.0, 1.0
    sq = np.array([[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]) * a / 2
    asq, sb1, sb2, stau = b_and_tau(sq[:, 0], sq[:, 1])
    cm, cb, cw = hourglass_constants(asq, float(sb1 @ sb1 + sb2 @ sb2), t)
    close("square C_M", cm, 0.05 * E * t / 4)
    close("square C_B", cb, 0.05 * E * t ** 3 / 96)
    close("square C_W", cw, 0.05 * KAPPA * G * t ** 3 / (6 * a * a))
    # Pure twist w = k x y on the square: q_W = k a^2, so the w-mode adds the energy
    # (1/2) C_W (k a^2)^2 to the plate's twist energy G t^3 k^2 a^2 / 6.
    q = stau @ (sq[:, 0] * sq[:, 1])  # k = 1
    close("twist q_W = k a^2", q, a * a)
    print("  w-mode share of the twist stiffness on a square, r_w = 0.05:")
    for a_over_t in (2.0, 4.0, 6.25, 10.0):
        thin = 1 + (0.05 * KAPPA * G * t ** 3 / (6 * a * a)) / 2 * q * q / (G * t ** 3 * a * a / 6)
        thick = 1 + 0.05 * KAPPA / 2 * a_over_t ** 2
        print(f"    a/t = {a_over_t}: with t^3 (eq. 4.8) x{thin:.4f}; with t A x{thick:.4f}")
    close("t^3 twist factor", thin, 1 + 0.05 * KAPPA / 2)


def legendre_newton(n, x0):
    """Newton's method on P_n in 30 digits, with P_n' from the three-term recurrence."""

    def p_and_dp(x):
        p0, p1 = mp.mpf(1), x
        for k in range(2, n + 1):
            p0, p1 = p1, ((2 * k - 1) * x * p1 - (k - 1) * p0) / k
        return p1, n * (x * p1 - p0) / (x * x - 1)

    x = mp.mpf(x0)
    for _ in range(50):
        p, dp = p_and_dp(x)
        dx = p / dp
        x -= dx
        if abs(dx) < mp.mpf(10) ** -28:
            break
    else:
        raise RuntimeError(f"Newton on P_{n} did not converge")
    _, dp = p_and_dp(x)
    return x, 2 / ((1 - x * x) * dp * dp)


def gauss():
    print("== shell.md: Gauss-Legendre points, numpy and 30-digit Newton")
    worst = 0.0
    for n in range(3, 10):
        x, w = np.polynomial.legendre.leggauss(n)
        print(f"  NIP {n}:")
        for k in range((n - 1) // 2 + (0 if n % 2 else 1), n):
            xk, wk = legendre_newton(n, float(x[k]))
            print(f"    {mp.nstr(xk, 22)}  {mp.nstr(wk, 22)}")
            worst = max(worst, abs(float(xk) - x[k]), abs(float(wk) - w[k]))
    check(f"Gauss points: numpy against 30 digits ({worst:.1e})", worst <= 1e-15)
    print(f"  numpy differs from the 30-digit values by at most {worst:.1e}")


# ---------------------------------------------------------------------------------------
# Stability of the time step (docs/theory/explicit.md and shell.md)
# ---------------------------------------------------------------------------------------

RHO = 7.85e-9  # t/mm^3
C_WAVE = math.sqrt(E / (RHO * (1 - NU * NU)))


def membrane(xy, t=1.0, rm=0.05):
    """One-point membrane stiffness of a flat element, with its membrane hourglass stiffness,
    and the lumped mass per node (shell.md)."""
    xc = xy.mean(axis=0)
    area, b1, b2, tau = b_and_tau(xy[:, 0] - xc[0], xy[:, 1] - xc[1])
    bm = np.zeros((3, 8))
    bm[0, 0::2], bm[1, 1::2], bm[2, 0::2], bm[2, 1::2] = b1, b2, b2, b1
    cmat = E / (1 - NU * NU) * np.array([[1, NU, 0], [NU, 1, 0], [0, 0, (1 - NU) / 2]])
    k = area * t * bm.T @ cmat @ bm
    cm = hourglass_constants(area, float(b1 @ b1 + b2 @ b2), t, rm=rm)[0]
    k[0::2, 0::2] += cm * np.outer(tau, tau)
    k[1::2, 1::2] += cm * np.outer(tau, tau)
    edges = [np.linalg.norm(xy[(i + 1) % 4] - xy[i]) for i in range(4)]
    return k, RHO * t * area / 4, area / max(edges)


def highest_frequency(coords, elems):
    """The highest frequency of a free membrane mesh, by two eigenvalue routines, and the
    smallest Ls."""
    nn = len(coords)
    kg, mg, ls_min = np.zeros((2 * nn, 2 * nn)), np.zeros(2 * nn), math.inf
    for el in elems:
        ke, me, ls = membrane(coords[el])
        dofs = [2 * a + d for a in el for d in (0, 1)]
        kg[np.ix_(dofs, dofs)] += ke
        mg[dofs] += me
        ls_min = min(ls_min, ls)
    w2_sym = np.linalg.eigvalsh(kg / np.sqrt(np.outer(mg, mg))).max()
    w2_gen = np.linalg.eigvals(kg / mg[:, None]).real.max()
    return math.sqrt(w2_sym), math.sqrt(w2_gen), ls_min


def grid_mesh(n, h=2.0, shear=0.0):
    """An n x n mesh of squares of side h; shear = 1 makes them 45-degree parallelograms."""
    coords = [(i * h + shear * j * h, j * h) for j in range(n + 1) for i in range(n + 1)]
    elems = [[j * (n + 1) + i, j * (n + 1) + i + 1, (j + 1) * (n + 1) + i + 1, (j + 1) * (n + 1) + i]
             for j in range(n) for i in range(n)]
    return np.array(coords), elems


def stability():
    print("== explicit.md: highest frequency of free meshes (one-point membrane, lumped mass,")
    print("   r_m = 0.05), as omega Ls / c with the smallest Ls, and as omega dt at the factor 0.9")
    single = 2 * math.sqrt(1 + NU)
    for label, n, shear in (("1 square", 1, 0.0), ("2 x 2 squares", 2, 0.0),
                            ("4 x 4 squares", 4, 0.0), ("16 x 16 squares", 16, 0.0),
                            ("2 x 2 parallelograms (45 deg)", 2, 1.0),
                            ("12 x 12 parallelograms (45 deg)", 12, 1.0)):
        coords, elems = grid_mesh(n, shear=shear)
        w_sym, w_gen, ls = highest_frequency(coords, elems)
        close(f"{label}: symmetric against general eigenvalues", w_sym, w_gen, rel=1e-9)
        ratio = w_sym * ls / C_WAVE
        print(f"  {label}: omega Ls / c = {ratio:.6f}, omega dt = {0.9 * ratio:.6f},"
              f" (omega dt)^2 + 0.1 = {(0.9 * ratio) ** 2 + 0.1:.4f}")
        if n == 1:
            close("one square against 2 sqrt(1 + nu)", ratio, single, rel=1e-12)
    print(f"  closed form: one square 2 sqrt(1 + nu) = {single:.6f} (omega dt {0.9 * single:.6f})")
    print(f"  single-element tests need a factor <= 0.9 / sqrt(1 + nu) = {0.9 / math.sqrt(1 + NU):.6f}")
    # The rotary-inertia mode (shell.md, "Why A/8"): omega_r Ls / c = sqrt(4 kappa (1 - nu)) on a
    # square with alpha = A0/8, against the membrane limit 2 and the step's limit 2 / 0.9.
    wr = math.sqrt(4 * KAPPA * (1 - NU))
    lam_membrane = math.sqrt(1 / (KAPPA * (1 - NU)))
    lam_step = math.sqrt(1 / (0.81 * KAPPA * (1 - NU)))
    print(f"  rotary-inertia mode on a square: omega Ls / c = {wr:.6f}; it passes the membrane limit"
          f" at an equibiaxial stretch of {100 * (lam_membrane - 1):.1f} % and omega dt = 2 at"
          f" {100 * (lam_step - 1):.1f} %")


# ---------------------------------------------------------------------------------------
# Explicit time loop (docs/theory/explicit.md)
# ---------------------------------------------------------------------------------------


def stroke_mp(t, s_len, v, tr):
    """explicit.md, "The stroke with smooth ramps", in 30 digits: s(t) and s'(t)."""
    t, s_len, v, tr = mp.mpf(t), mp.mpf(s_len), mp.mpf(v), mp.mpf(tr)
    t_end = s_len / v + tr
    if t <= 0:
        return mp.mpf(0), mp.mpf(0)
    if t <= tr:
        return v / 2 * (t - tr / mp.pi * mp.sin(mp.pi * t / tr)), v * (1 - mp.cos(mp.pi * t / tr)) / 2
    if t <= t_end - tr:
        return v * (t - tr / 2), v
    if t <= t_end:
        tau = t_end - t
        return (s_len - v / 2 * (tau - tr / mp.pi * mp.sin(mp.pi * tau / tr)),
                v * (1 - mp.cos(mp.pi * tau / tr)) / 2)
    return s_len, mp.mpf(0)


def explicit():
    print("== explicit.md: stroke S = 30 mm, V = 2000 mm/s, tr = 5 ms (T = 20 ms)")
    s_len, v, tr = 30.0, 2000.0, 0.005
    t_end = s_len / v + tr
    for label, t in (("tr/3", tr / 3), ("tr", tr), ("T/2", t_end / 2), ("T - tr", t_end - tr),
                     ("T - tr/3", t_end - tr / 3), ("T + tr", t_end + tr)):
        s, ds = stroke_mp(t, s_len, v, tr)
        s_quad = mp.quad(lambda u: stroke_mp(u, s_len, v, tr)[1],
                         [0, min(t, tr), min(t, t_end - tr), min(t, t_end), t])
        ds_num = mp.diff(lambda u: stroke_mp(u, s_len, v, tr)[0], mp.mpf(t))
        close(f"stroke s({label}) against quadrature", s, s_quad, rel=1e-20, floor=1e-6)
        close(f"stroke s'({label}) against differentiation", ds, ds_num, rel=1e-12, floor=1.0)
        print(f"  s({label}) = {mp.nstr(s, 15)} mm, s' = {mp.nstr(ds, 15)} mm/s")

    print("== explicit.md: central differences on x'' = -omega^2 x, x0 = 1 mm, v0 = 0")
    omega = 1000.0

    def run(steps):
        x, vel = 1.0, 0.0
        acc = -omega ** 2 * x
        xs = [x]
        for dt in steps:
            vh = vel + dt / 2 * acc  # step 2
            x = x + dt * vh  # step 4
            acc = -omega ** 2 * x  # step 7
            vel = vh + dt / 2 * acc  # step 8
            xs.append(x)
        return xs

    dt = 1e-4
    xs = run([dt] * 100)
    theta = math.acos(1 - (omega * dt) ** 2 / 2)
    close("x_100 against cos(100 theta)", xs[100], math.cos(100 * theta), rel=1e-12)
    print(f"  omega dt = 0.1: x_100 = {xs[100]:.15g} mm (the exact motion gives cos(10) ="
          f" {math.cos(10.0):.15g})")
    wdt = 0.9 * 2 * math.sqrt(1 + NU)  # one free element at the factor 0.9
    xs = run([wdt / omega] * 80)
    c = 1 - wdt ** 2 / 2
    growth = -c + math.sqrt(c * c - 1)
    close("growth per step against the root of the recurrence", abs(xs[80] / xs[79]), growth,
          rel=1e-10)
    print(f"  omega dt = {wdt:.6f}: the amplitude grows by {growth:.6f} per step")
    # Variable steps: steps 2 and 8 against v_n+1/2 = v_n-1/2 + ((dt_n-1/2 + dt_n+1/2)/2) a_n.
    steps = [1e-4 * (0.8 + 0.2 * ((k * 0.6180339887498949) % 1.0)) for k in range(200)]
    x1 = run(steps)[-1]
    x, vh, prev = 1.0, None, None
    for dt in steps:
        acc = -omega ** 2 * x
        vh = dt / 2 * acc if vh is None else vh + (prev + dt) / 2 * acc
        x, prev = x + dt * vh, dt
    close("variable steps: the two forms", x1, x, rel=1e-12)
    print(f"  200 variable steps dt_k = 1e-4 (0.8 + 0.2 frac(0.618... k)): x = {x1:.15g} mm")

    print("== explicit.md: penalty bounce, m = 1e-8 t, dt = 3e-7 s, tool at 1000 mm/s, t0 = 1 mm")
    m, dt, v0, t0 = 1e-8, 3e-7, 1000.0, 1.0
    k = 0.1 * m / dt ** 2

    def force(z, t):
        g = (z - v0 * t) - t0 / 2  # the tool's face at z = v0 t, normal +z
        return -k * g if g < 0 else 0.0

    z, vel, t = t0 / 2, 0.0, 0.0
    f = force(z, t)
    wc = wtool = 0.0
    steps_in_contact = 0
    while True:
        vh = vel + dt / 2 * f / m
        dz = dt * vh
        z, t = z + dz, t + dt
        fn = force(z, t)
        wc += (f + fn) / 2 * dz
        wtool += (f + fn) / 2 * v0 * dt
        steps_in_contact += fn != 0.0
        f = fn
        vel = vh + dt / 2 * f / m
        if f == 0.0 and t > dt and vel > v0:
            break
    ekin = m * vel * vel / 2
    print(f"  k = {k:.15g} N/mm; a gap of -0.001 mm gives {k * 0.001:.15g} N")
    print(f"  {steps_in_contact} steps in contact; exit velocity / tool speed = {vel / v0:.10f}")
    print(f"  W_tool = {wtool:.10g} N mm (2 m V^2 = {2 * m * v0 * v0:.10g}),"
          f" E_c = W_tool - W_c = {wtool - wc:.3e}, E_kin - W_c = {ekin - wc:.3e}")
    close("penalty bounce: exit velocity against 2 V", vel, 2 * v0, rel=0.01)
    close("penalty bounce: W_tool against 2 m V^2", wtool, 2 * m * v0 * v0, rel=0.01)
    close("penalty bounce: E_kin - W_c (the balance)", ekin - wc, 0.0, rel=1e-12, floor=wtool)
    check("penalty bounce: E_c is small after separation", abs(wtool - wc) <= 0.01 * wtool)


# ---------------------------------------------------------------------------------------
# Circle mesh (docs/theory/mesh.md)
# ---------------------------------------------------------------------------------------


def round_half_away(x):
    """mesh.md, "Conventions": round half away from zero, as Rust's f64::round."""
    return math.floor(x + 0.5) if x >= 0 else -math.floor(-x + 0.5)


def round_half_up_decimal(x):
    """The same rule by a second method: the exact decimal value of x, ROUND_HALF_UP."""
    return int(Decimal(x).quantize(Decimal(1), rounding=ROUND_HALF_UP))


def ogrid(radius, h):
    """The O-grid of mesh.md, "Circle", with its node and element numbering."""
    s = radius / 2
    n = max(2, round_half_away((2 * s + math.pi * radius / 2) / (2 * h)))
    m_max = max(1, round_half_away((radius - s) / h))
    nodes = []
    for j in range(n + 1):
        for i in range(n + 1):
            nodes.append((-s + 2 * s * (i / n), -s + 2 * s * (j / n)))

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
        unique = len({(round(x, 9), round(y, 9)) for x, y in pts})
        edges = {tuple(sorted((el[i], el[(i + 1) % 4]))) for el in elems for i in range(4)}
        check(f"R {radius}: node count", len(pts) == (n + 1) ** 2 + 4 * n * m == unique)
        check(f"R {radius}: element count", len(elems) == n * n + 4 * n * m)
        check(f"R {radius}: Euler's formula for a disc", len(pts) - len(edges) + len(elems) == 1)
        check(f"R {radius}: every corner Jacobian positive", jr > 0)
        close(f"R {radius}: area against the inscribed polygon", area, exact, rel=1e-12)
        nx = (2 * radius / 2 + math.pi * radius / 2) / (2 * h)
        mx = (radius - radius / 2) / h
        check(f"R {radius}: N and M rounded half away from zero (decimal ROUND_HALF_UP)",
              n == max(2, round_half_up_decimal(nx)) and m == max(1, round_half_up_decimal(mx)))
        ties = []
        for name, x in (("N", nx), ("M", mx)):
            if x - math.floor(x) == 0.5:
                ties.append(f"{name}: {x} rounds to {round_half_away(x)}")
        print(f"  R = {radius}, h = {h}: N = {n}, M = {m}, {len(pts)} nodes, {len(elems)} elements"
              + (f" (tie: {'; '.join(ties)})" if ties else ""))
        print(f"    angles {amin:.10g} to {amax:.10g} deg, max aspect ratio {ar:.10g},"
              f" min Jacobian ratio {jr:.10g}")
        print(f"    size/h {smin / h:.10g} to {smax / h:.10g}, area/(pi R^2) ="
              f" {area / (math.pi * radius ** 2):.10g}")


# ---------------------------------------------------------------------------------------
# Closest point on a triangle (docs/theory/geometry.md)
# ---------------------------------------------------------------------------------------


def closest_region_test(x, a, b, c):
    """geometry.md, "Closest point on a triangle" (Ericson 2005, section 5.1.5)."""
    ab, ac, ap = b - a, c - a, x - a
    d1, d2 = ab @ ap, ac @ ap
    if d1 <= 0 and d2 <= 0:
        return "vertex a", a
    bp = x - b
    d3, d4 = ab @ bp, ac @ bp
    if d3 >= 0 and d4 <= d3:
        return "vertex b", b
    vc = d1 * d4 - d3 * d2
    if vc <= 0 and d1 >= 0 and d3 <= 0:
        return "edge ab", a + (d1 / (d1 - d3)) * ab
    cp = x - c
    d5, d6 = ab @ cp, ac @ cp
    if d6 >= 0 and d5 <= d6:
        return "vertex c", c
    vb = d5 * d2 - d1 * d6
    if vb <= 0 and d2 >= 0 and d6 <= 0:
        return "edge ac", a + (d2 / (d2 - d6)) * ac
    va = d3 * d6 - d5 * d4
    if va <= 0 and d4 - d3 >= 0 and d5 - d6 >= 0:
        return "edge bc", b + ((d4 - d3) / ((d4 - d3) + (d5 - d6))) * (c - b)
    denom = va + vb + vc
    return "face", a + (vb / denom) * ab + (vc / denom) * ac


def closest_by_enumeration(x, a, b, c):
    """Independent of the region test: try the face, each edge and each vertex."""
    n = np.cross(b - a, c - a)
    q = x - ((x - a) @ n) / (n @ n) * n  # projection onto the plane
    v0, v1, v2 = b - a, c - a, q - a
    d00, d01, d11, d20, d21 = v0 @ v0, v0 @ v1, v1 @ v1, v2 @ v0, v2 @ v1
    den = d00 * d11 - d01 * d01
    v, w = (d11 * d20 - d01 * d21) / den, (d00 * d21 - d01 * d20) / den
    candidates = [("face", q)] if v >= 0 and w >= 0 and v + w <= 1 else []
    for name, p0, p1 in [("edge ab", a, b), ("edge bc", b, c), ("edge ac", a, c)]:
        t = ((x - p0) @ (p1 - p0)) / ((p1 - p0) @ (p1 - p0))
        if 0 < t < 1:
            candidates.append((name, p0 + t * (p1 - p0)))
    for name, p0 in [("vertex a", a), ("vertex b", b), ("vertex c", c)]:
        candidates.append((name, p0))
    return min(candidates, key=lambda cp: float((x - cp[1]) @ (x - cp[1])))


def closest():
    triangles = [
        ("a = (0, 0, 0), b = (1, 0, 0), c = (0, 1, 0)", (0, 0, 0), (1, 0, 0), (0, 1, 0),
         [(0.25, 0.25, 1), (-1, -1, 0), (2, -0.5, 0), (-0.5, 2, 0), (0.5, -1, 0.5), (1, 1, 0),
          (-0.5, 0.5, 0)]),
        # scalene and not in a coordinate plane; the edge points are not midpoints
        ("a = (0, 0, 1), b = (4, 0, 0), c = (1, 3, 2)", (0, 0, 1), (4, 0, 0), (1, 3, 2),
         [(2, 1, 1), (-1, 0, 1), (5, -1, 0), (1, 3, 3), (3, 0, 0), (3, 1, 1), (0, 1, 1)]),
    ]
    for label, a, b, c, points in triangles:
        a, b, c = (np.array(v, dtype=float) for v in (a, b, c))
        print(f"== geometry.md: closest points on {label}")
        for x in points:
            xa = np.array(x, dtype=float)
            f1, p1 = closest_region_test(xa, a, b, c)
            f2, p2 = closest_by_enumeration(xa, a, b, c)
            check(f"{label}, x = {x}: features {f1} and {f2}", f1 == f2)
            for k in range(3):
                close(f"{label}, x = {x}: p[{k}]", p1[k], p2[k], rel=1e-15, floor=1.0)
            print(f"  x = {x}: {f1}, p = {fmt(p1)}, squared distance {float((xa - p1) @ (xa - p1)):.15g}")
    rng = random.Random(2004)
    worst = 0.0
    for _ in range(20000):
        a, b, c, x = (np.array([rng.uniform(-2, 2) for _ in range(3)]) for _ in range(4))
        _, p1 = closest_region_test(x, a, b, c)
        _, p2 = closest_by_enumeration(x, a, b, c)
        worst = max(worst, float(np.max(np.abs(p1 - p2))))
    check(f"20000 random cases: region test against enumeration ({worst:.1e})", worst <= 1e-12)
    print(f"  20000 random triangles and points: the two methods differ by at most {worst:.1e}")


if __name__ == "__main__":
    material()
    element()
    gauss()
    stability()
    explicit()
    mesh()
    closest()
    if FAILURES:
        print(f"\n{len(FAILURES)} check(s) failed:")
        for failure in FAILURES:
            print(f"  {failure}")
        sys.exit(1)
    print("\nAll checks agree.")
