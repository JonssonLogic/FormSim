"""FS-104 reference values (verifier): plane-stress von Mises with table and Swift hardening.

Task: FS-104, "Material v0: von Mises with table and Swift hardening, plane-stress return
mapping". Computed from the task and the theory chapter only; the implementation under
crates/ was not read.

Theory: docs/theory/material.md, all sections: Conventions, Elasticity, Von Mises yield
function, Hardening, Return mapping, Uniaxial check, Reference values and Pitfalls.
docs/decisions/0005-units-frames-precision-and-determinism.md: the Voigt order (11, 22, 12),
tensor shear stress σ12 and engineering shear strain γ12 = 2ε12. Units: MPa for stresses and
moduli, 1/MPa for Δγ; strains are dimensionless.

Papers:
- Simo, J.C. & Taylor, R.L. (1986), IJNME 22:649-670: the plane-stress return mapping in the
  eigenbasis of CP (way 1, as material.md#return-mapping writes it).
- Simo, J.C. & Hughes, T.J.R. (1998), Computational Inelasticity, ch. 3: the radial return of
  J2 flow theory (way 2), here with plane stress enforced by an outer iteration on the
  thickness strain, as in de Souza Neto, E.A., Perić, D. & Owen, D.R.J. (2008), Computational
  Methods for Plasticity, ch. 9 (plane stress enforced at the Gauss point level).
- Swift, H.W. (1952), JMPS 1:1-18: σy = K (ε0 + ε̄p)^n.
- Press, W.H. et al. (2007), Numerical Recipes, 3rd ed., §9.4: Newton's method safeguarded by
  bisection (rtsafe), in the f64 runs of section 7.
- Steele, G.L., Lea, D. & Flood, C.H. (2014), OOPSLA: SplitMix64, in section 7.

Sections and the acceptance criteria they serve:
1. AC #4: G, C (0, 0, 1e-3) and C (1e-3, 0, 0) for E = 207000 MPa and ν = 0.28, in exact
   rational arithmetic; checked against 3-D Hooke's law with σ33 condensed out, and with C⁻¹.
2. AC #5: σy, H and beyond_table of material.md's illustrative table at, between and past
   its points; H checked by one-sided differences, and σy's continuity at the points.
3. AC #6: Swift with K = 609 MPa, ε0 = 0.0101 and n = 0.167 at ε̄p = 0 and 0.5; H checked by
   the identity H = n σy/(ε0 + ε̄p) and by a central difference.
4. AC #1 to #3: cases A to F of material.md#reference-values in 50-digit arithmetic, in two
   ways (below), compared with each other and with the chapter's printed table.
5. AC #1 and #2: how far a return map that stops anywhere within the convergence criterion
   |F| <= 1e-12 σy²/3 moves the values, and how far rounding the inputs to f64 moves them.
6. AC #7: the uniaxial ratios, and their sensitivity to the driver's σ22 residual.
7. AC #1, #7 and #8, plausibility only: an f64 implementation of material.md's algorithm
   on cases A to F, in a uniaxial driver and on 1000 random states. The tests' BH250 curve
   lives under crates/, which the verifier does not read, so these runs use stand-in curves:
   they show that the tolerances and the budget of 50 evaluations of F leave room. They are
   not reference values.

The two ways for the cases:
- Way 1: the scalar equation F(Δγ) = 0 of material.md#return-mapping, in the eigenbasis of
  CP, solved by bisection.
- Way 2: a 3-D elastic predictor and radial return with the hardening at the end of the step,
  and Δε33 found by bisection so that σ33 = 0. It uses neither the eigenbasis, P, ξ nor step
  5's formula for Δε33, so it checks all of them. Δγ = 3Δλ/(2σ̄) (material.md#reference-values).

Every check the script prints is also enforced by check(), so a rerun stops when a value
drifts. The thresholds:
- 1e-40 where two 50-digit computations must agree (way 1 and way 2, identities, values
  worked out by hand);
- 1e-14 against values printed to 15 or 16 digits (material.md's table, the task's values);
- the acceptance criteria's own tolerances for the f64 runs;
- material.md's tolerance figures (4.9e-13, 7.5e-13, 1.2e-11) to their two printed digits,
  because the unrounded maxima lie slightly above them; plus AC #1's 1e-12 as a hard bound.
The last line of the output counts the checks that held.

Run: python tools/refcalc/fs_104_material_v0.py   (numpy and mpmath; about 10 s)
"""

import bisect
import math
from dataclasses import dataclass
from fractions import Fraction

import mpmath as mp
import numpy as np

mp.mp.dps = 50
mpf = mp.mpf
SQ2 = mp.sqrt(2)
TINY = mpf(10) ** -45  # the bisections stop at this relative width
MASK64 = (1 << 64) - 1
# Thresholds of the checks: a rerun stops when a value drifts past one
AGREE = mpf("1e-40")  # two 50-digit computations of one value (way 1 and way 2, identities)
PRINTED_TOL = mpf("1e-14")  # values printed to 15 or 16 digits (material.md, the task)
CHECKED = []  # the checks that held

# Inputs of material.md#reference-values
E = mpf("207000")  # MPa
NU = mpf("0.28")
TABLE_POINTS = [("0", "300"), ("0.01", "340"), ("0.05", "400"), ("0.2", "480")]  # (ε̄p, σy MPa)
SWIFT_F_PARAMS = ("550", "0.01", "0.22")  # case F: K (MPa), ε0, n

CASES = [
    # name, description, σn (MPa), ε̄pn, Δε = (Δε11, Δε22, Δγ12), hardening
    ("A", "first yield, within one segment", ("0", "0", "0"), "0", ("0.004", "-0.001", "0.003"), "table"),
    ("B", "crosses the table point at 0.01", ("0", "0", "0"), "0", ("0.02", "-0.005", "0.01"), "table"),
    ("C", "from a prestrained state", ("250", "120", "60"), "0.03", ("-0.002", "0.006", "-0.004"), "table"),
    ("D", "elastic, from a prestrained state", ("250", "120", "60"), "0.03", ("0.0005", "0", "0"), "table"),
    ("E", "beyond the last table point", ("470", "0", "0"), "0.19", ("0.03", "-0.015", "0"), "table"),
    ("F", "Swift hardening", ("0", "0", "0"), "0", ("0.01", "0.002", "0.004"), "swift"),
]

# The chapter's printed table (material.md#reference-values): σn+1, Δε̄p, Δε33, Δγ
PRINTED = {
    "A": (("308.893558792542", "60.3891265382656", "74.5513296762829"),
          "0.00289494821886064", "-0.00221505129688137", "1.39367905993406e-5"),
    "B": (("379.958458956891", "100.404076072150", "55.9108765769482"),
          "0.0196740566463229", "-0.0139789395390687", "8.32444632077573e-5"),
    "C": (("125.240419357341", "406.740559202060", "-63.7230445459446"),
          "0.00487486174061892", "-0.00365569260596069", "1.93799480009748e-5"),
    "D": (("362.3046875", "151.4453125", "60"), "0", "-1.94444444444444e-4", "0"),
    "E": (("490.396298933587", "-0.434727011618081", "0"),
          "0.0299008879221518", "-0.0149575696055765", "9.14188130321370e-5"),
    "F": (("265.707503375435", "164.892292653872", "25.2038026803907"),
          "0.0115312663181042", "-0.0110847154094063", "7.31695301010805e-5"),
}


def num(x, digits=17):
    """x with `digits` significant digits."""
    return mp.nstr(mpf(x), digits)


def vec(v, digits=17):
    return "(" + ", ".join(num(x, digits) for x in v) + ")"


def rel(a, b):
    """|a - b| / |b|, or |a - b| when b = 0."""
    return abs(a - b) / abs(b) if b != 0 else abs(a - b)


def norm_rel(v, ref):
    """|v - ref| / |ref|, Euclidean norm of the three stress components (AC #1)."""
    return mp.sqrt(sum((a - b) ** 2 for a, b in zip(v, ref))) / mp.sqrt(sum(b**2 for b in ref))


def check(ok, what):
    """Stop the run when a check fails; unlike assert, this also runs under python -O."""
    if not ok:
        raise AssertionError(f"check failed: {what}")
    CHECKED.append(what)


def elastic(e, nu):
    """G, C11 and C12 of plane stress, and Lamé's λ; for Fraction, mpf or float."""
    g = e / (2 * (1 + nu))  # material.md#elasticity: shear entry E/(2(1 + ν)) = G
    c11 = e / (1 - nu * nu)  # material.md#elasticity: C = E/(1 − ν²)·[[1, ν, 0], [ν, 1, 0], [0, 0, (1 − ν)/2]]
    c12 = nu * c11
    lam = e * nu / ((1 + nu) * (1 - 2 * nu))  # 3-D Hooke's law: Lamé's λ, with μ = G
    return g, c11, c12, lam


def mises(s11, s22, s12, sqrt=mp.sqrt):
    """material.md#von-mises-yield-function: σ̄ = √(σ11² − σ11 σ22 + σ22² + 3 σ12²)."""
    return sqrt(s11 * s11 - s11 * s22 + s22 * s22 + 3 * s12 * s12)


class Table:
    """material.md#hardening, table: linear between points; at a point, the slope of the
    segment that starts there; past the last point, the last segment continues."""

    def __init__(self, points):
        self.e = [mpf(a) for a, _ in points]
        self.y = [mpf(b) for _, b in points]

    def at(self, ep):
        m = len(self.e) - 1
        k = 0
        for i in range(1, m):  # the last segment that starts at or before ep
            if self.e[i] <= ep:
                k = i
        h = (self.y[k + 1] - self.y[k]) / (self.e[k + 1] - self.e[k])
        return self.y[k] + h * (ep - self.e[k]), h, ep > self.e[m]


class Swift:
    """material.md#hardening, Swift (1952): σy = K (ε0 + ε̄p)^n, H = nK (ε0 + ε̄p)^(n − 1)."""

    def __init__(self, k, e0, n):
        self.k, self.e0, self.n = mpf(k), mpf(e0), mpf(n)

    def at(self, ep):
        b = self.e0 + ep
        return self.k * b**self.n, self.n * self.k * b ** (self.n - 1), False


TABLE = Table(TABLE_POINTS)
SWIFT_F = Swift(*SWIFT_F_PARAMS)


def root_decreasing(fun, lo, hi):
    """The root of a decreasing fun with fun(lo) > 0 >= fun(hi), by bisection."""
    for _ in range(400):
        if hi - lo <= TINY * abs(hi):
            break
        mid = (lo + hi) / 2
        if fun(mid) > 0:
            lo = mid
        else:
            hi = mid
    return (lo + hi) / 2


@dataclass
class Result:
    sig: tuple  # σn+1 = (σ11, σ22, σ12), MPa
    d_eps_p: object  # Δε̄p
    d_eps33: object  # Δε33
    d_gamma: object  # Δγ, 1/MPa
    eps_p: object  # ε̄pn+1
    sy: object  # σy(ε̄pn+1), MPa
    beyond: bool  # ε̄pn+1 lies past the last table point


class ScalarReturn:
    """Way 1: material.md#return-mapping, steps 1 to 5, as functions of Δγ."""

    def __init__(self, sig_n, ep_n, d_eps, hard, e, nu):
        g, c11, c12, _ = elastic(e, nu)
        self.sig_n, self.ep_n, self.hard, self.e, self.nu = sig_n, ep_n, hard, e, nu
        # Step 1, the elastic predictor σ* = σn + C Δε (material.md#elasticity)
        self.trial = (
            sig_n[0] + c11 * d_eps[0] + c12 * d_eps[1],
            sig_n[1] + c12 * d_eps[0] + c11 * d_eps[1],
            sig_n[2] + g * d_eps[2],
        )
        t11, t22, t12 = self.trial
        self.a_star = ((t11 + t22) / SQ2, (t22 - t11) / SQ2, t12)  # step 3: a1*, a2*, a3*
        self.c1 = e / (3 * (1 - nu))  # step 3: eigenvalue of CP on (1, 1, 0)/√2
        self.c2 = 2 * g  # step 3: eigenvalue of CP on (−1, 1, 0)/√2 and (0, 0, 1)

    def plastic(self):
        # Step 2: plastic iff σ̄(σ*) > σy(ε̄pn); the comparison has no tolerance
        return mises(*self.trial) > self.hard.at(self.ep_n)[0]

    def at(self, dg):
        """The state for a given Δγ, and F(Δγ)."""
        a1 = self.a_star[0] / (1 + self.c1 * dg)  # step 3: a1(Δγ)
        a2 = self.a_star[1] / (1 + self.c2 * dg)  # step 3: a2(Δγ)
        a3 = self.a_star[2] / (1 + self.c2 * dg)  # step 3: a3(Δγ)
        xi = a1**2 / 3 + a2**2 + 2 * a3**2  # step 3: ξ = σᵀPσ
        dep = dg * mp.sqrt(2 * xi / 3)  # step 3: Δε̄p = Δγ √(2ξ/3)
        sy, _, beyond = self.hard.at(self.ep_n + dep)  # hardening at the end of the step
        f = xi / 2 - sy**2 / 3  # step 3: F(Δγ)
        sig = ((a1 - a2) / SQ2, (a1 + a2) / SQ2, a3)  # step 4
        d_sum = (sig[0] - self.sig_n[0]) + (sig[1] - self.sig_n[1])
        d33 = -(self.nu / self.e) * d_sum - dg * (sig[0] + sig[1]) / 3  # step 5
        return Result(sig, dep, d33, dg, self.ep_n + dep, sy, beyond), f

    def solve(self, t=0):
        """The root of F(Δγ) − t σy²/3. t = 0 is the return map; t = ±1e-12 are the two ends of
        the convergence criterion |F| <= 1e-12 σy²/3 (material.md#return-mapping)."""
        if not self.plastic():
            # Step 2, elastic: σn+1 = σ*, ε̄pn+1 = ε̄pn, Δε33 = −(ν/E)(Δσ11 + Δσ22)
            d_sum = (self.trial[0] - self.sig_n[0]) + (self.trial[1] - self.sig_n[1])
            sy, _, beyond = self.hard.at(self.ep_n)
            return Result(self.trial, mpf(0), -(self.nu / self.e) * d_sum, mpf(0), self.ep_n, sy, beyond)

        def fun(dg):
            r, f = self.at(dg)
            return f - t * r.sy**2 / 3

        hi = mpf("1e-9")
        while fun(hi) > 0:
            hi *= 2
        return self.at(root_decreasing(fun, mpf(0), hi))[0]


def radial_return(sig_n, ep_n, d_eps, hard, e, nu):
    """Way 2: 3-D elastic predictor and radial return (Simo & Hughes 1998, ch. 3), with Δε33
    found by bisection so that σ33 = 0 (de Souza Neto, Perić & Owen 2008, ch. 9)."""
    g, _, _, lam = elastic(e, nu)
    sy_n = hard.at(ep_n)[0]

    def update(x):
        # 3-D Hooke's law Δσ = λ tr(Δε) I + 2G Δε with Δε33 = x; σ33,n = 0 (plane stress)
        tr = d_eps[0] + d_eps[1] + x
        t = (sig_n[0] + lam * tr + 2 * g * d_eps[0],
             sig_n[1] + lam * tr + 2 * g * d_eps[1],
             lam * tr + 2 * g * x)
        t12 = sig_n[2] + g * d_eps[2]  # 2G Δε12 = G Δγ12 (ADR-0005: engineering shear strain)
        p = (t[0] + t[1] + t[2]) / 3
        dev = [ti - p for ti in t]
        q = mp.sqrt(mpf(3) / 2 * (dev[0] ** 2 + dev[1] ** 2 + dev[2] ** 2 + 2 * t12**2))  # √(3/2 s:s)
        dl = mpf(0)
        if q > sy_n:
            # Radial return: Δεᵖ = Δλ (3/2) s/σ̄, so s = (1 − 3G Δλ/q*) s* and the
            # consistency condition is q* − 3G Δλ = σy(ε̄pn + Δλ); Δλ = Δε̄p
            dl = root_decreasing(lambda d: q - 3 * g * d - hard.at(ep_n + d)[0], mpf(0), q / (3 * g))
        k = 1 - 3 * g * dl / q
        return [d * k + p for d in dev], t12 * k, dl  # the pressure p is elastic and stays

    # σ33 rises with Δε33, so −σ33 is decreasing
    x = root_decreasing(lambda x: -update(x)[0][2], mpf("-0.5"), mpf("0.5"))
    s3, s12, dl = update(x)
    sig = (s3[0], s3[1], s12)
    sy, _, beyond = hard.at(ep_n + dl)
    d_gamma = 3 * dl / (2 * mises(*sig))  # material.md#reference-values: Δγ = 3Δλ/(2σ̄)
    return Result(sig, dl, x, d_gamma, ep_n + dl, sy, beyond), s3[2]


def case_inputs(case, rounded=False):
    """σn, ε̄pn, Δε and the hardening of a case; rounded=True rounds every input to f64."""
    _, _, sig_n, ep_n, d_eps, hard = case
    conv = (lambda v: mpf(float(v))) if rounded else mpf
    if hard == "table":
        h = Table([(conv(a), conv(b)) for a, b in TABLE_POINTS]) if rounded else TABLE
    else:
        h = Swift(*(conv(v) for v in SWIFT_F_PARAMS)) if rounded else SWIFT_F
    return tuple(conv(v) for v in sig_n), conv(ep_n), tuple(conv(v) for v in d_eps), h


def section_elastic():
    print("\n1. Elasticity (AC #4): E = 207000 MPa, nu = 0.28, exact rational arithmetic")
    e, nu = Fraction(207000), Fraction(28, 100)
    g, c11, c12, lam = elastic(e, nu)
    d = Fraction(1, 1000)
    shear = g * d  # C (0, 0, 1e-3) = (0, 0, G 1e-3): only the shear entry
    tension = (c11 * d, c12 * d)  # C (1e-3, 0, 0) = (1, ν, 0) E 1e-3/(1 − ν²)
    # Second way: 3-D Hooke's law with σ33 = 0 condensed out, Q11 = λ + 2μ − λ²/(λ + 2μ), Q12 = λ − λ²/(λ + 2μ)
    q11 = lam + 2 * g - lam**2 / (lam + 2 * g)
    q12 = lam - lam**2 / (lam + 2 * g)
    # Third: C⁻¹ (ε11 = (σ11 − ν σ22)/E, ε22 = (σ22 − ν σ11)/E, γ12 = σ12/G) gives the strains back
    back = ((tension[0] - nu * tension[1]) / e, (tension[1] - nu * tension[0]) / e, shear / g)
    check((q11, q12) == (c11, c12), "elasticity: condensed 3-D Hooke's law gives C11 and C12")
    check(back == (d, 0, d), "elasticity: C^-1 gives the strains back")
    values = [g, shear, tension[0], tension[1]]
    check(all(Fraction(float(v)) == v for v in values), "elasticity: the values are dyadic, so they print exactly")
    print(f"  G              = {float(g)!r} MPa (exact)")
    print(f"  C (0, 0, 1e-3) = (0, 0, {float(shear)!r}) MPa (exact)")
    print(f"  C (1e-3, 0, 0) = ({float(tension[0])!r}, {float(tension[1])!r}, 0) MPa (exact)")
    print("  check: 3-D Hooke's law with sigma33 = 0 condensed out gives the same C11 and C12, and")
    print("         C^-1 applied to both results gives (1e-3, 0, 0) and (0, 0, 1e-3) back, exactly")
    ef, nf = 207000.0, 0.28
    orders = [
        (ef / (2.0 * (1.0 + nf)), g), (0.5 * ef / (1.0 + nf), g),
        (ef / (2.0 * (1.0 + nf)) * 1e-3, shear), (ef / (1.0 - nf * nf) * (1.0 - nf) / 2.0 * 1e-3, shear),
        (ef / (1.0 - nf * nf) * 1e-3, tension[0]), (ef * 1e-3 / (1.0 - nf * nf), tension[0]),
        (ef / (1.0 - nf**2) * 1e-3, tension[0]), (nf * ef / (1.0 - nf * nf) * 1e-3, tension[1]),
        (ef / (1.0 - nf * nf) * nf * 1e-3, tension[1]), (nf * (ef / (1.0 - nf * nf) * 1e-3), tension[1]),
    ]
    worst = max(abs(Fraction(x) - y) / y for x, y in orders)
    check(worst <= Fraction(1, 10**15), "elasticity: f64 evaluation orders within AC #4's 1e-15")
    print(f"  f64: {len(orders)} evaluation orders of these values in f64 differ from the exact values")
    print(f"       by at most {float(worst):.2e} relative (AC #4 allows 1e-15)")


def section_table():
    print("\n2. Table hardening (AC #5): material.md's table (0, 300), (0.01, 340), (0.05, 400), (0.2, 480)")
    h = mpf("1e-25")
    # By hand from material.md's table: σy by linear interpolation, H of the segment that
    # starts at or before ε̄p, and past 0.2 the last segment, 480 + (1600/3)(ε̄p − 0.2)
    last = mpf(1600) / 3
    by_hand = {
        "0": (300, 4000, False), "0.005": (320, 4000, False), "0.01": (340, 1500, False),
        "0.03": (370, 1500, False), "0.05": (400, last, False), "0.125": (440, last, False),
        "0.2": (480, last, False), "0.25": (mpf(1520) / 3, last, True),
    }
    print("  eps_p   sigma_y (MPa)        H (MPa)              beyond_table")
    worst_slope, worst_jump = mpf(0), mpf(0)
    for ep, (sy_hand, h_hand, beyond_hand) in by_hand.items():
        x = mpf(ep)
        sy, hh, beyond = TABLE.at(x)
        check(rel(sy, sy_hand) <= AGREE and rel(hh, h_hand) <= AGREE and beyond == beyond_hand,
              f"table: sigma_y, H and beyond_table at eps_p = {ep}, by hand")
        right = (TABLE.at(x + h)[0] - sy) / h  # one-sided difference: the segment that starts at x
        worst_slope = max(worst_slope, rel(right, hh))
        if x > 0:
            worst_jump = max(worst_jump, abs(sy - TABLE.at(x - h)[0]))  # σy is continuous
        print(f"  {ep:<7} {num(sy, 17):<20} {num(hh, 17):<20} {beyond}")
    # A continuous σy changes by at most H·h = 4e-22 MPa over h = 1e-25; a jump would be far larger
    check(worst_slope <= mpf("1e-20"), "table: the right-hand difference quotient equals H")
    check(worst_jump <= mpf("1e-20"), "table: sigma_y is continuous at the points")
    print("  check: every row equals the value worked out by hand from material.md's table;")
    print(f"         the right-hand difference quotient equals H within {num(worst_slope, 2)} relative;")
    print(f"         sigma_y(eps_p) - sigma_y(eps_p - 1e-25) <= {num(worst_jump, 2)} MPa at every point (continuous)")
    print("  The slope jumps at the points: 4000 -> 1500 -> 1600/3 MPa; past 0.2 the last segment continues.")


def section_swift():
    print("\n3. Swift hardening (AC #6): K = 609 MPa, eps0 = 0.0101, n = 0.167")
    sw = Swift("609", "0.0101", "0.167")
    # The task's values (AC #6), and the research note's, rounded to 0.01 MPa
    task = {"0": ("282.708562321901", "4674.488109678957", "282.71"),
            "0.5": ("544.2466088368976", "178.1791485507977", "544.25")}
    for ep, (sy_task, h_task, sy_note) in task.items():
        x = mpf(ep)
        sy, hh, _ = sw.at(x)
        ident = sw.n * sy / (sw.e0 + x)  # the identity H = n σy/(ε0 + ε̄p), from σy alone
        dx = mpf("1e-15")
        central = (sw.at(x + dx)[0] - sw.at(x - dx)[0]) / (2 * dx)  # central difference, error O(dx²)
        b = 0.0101 + float(ep)
        f64 = (609.0 * b**0.167, 0.167 * 609.0 * b ** (0.167 - 1.0))
        check(rel(mpf(sy_task), sy) <= PRINTED_TOL and rel(mpf(h_task), hh) <= PRINTED_TOL,
              f"Swift: the task's sigma_y and H at eps_p = {ep}")
        check(rel(ident, hh) <= AGREE and rel(central, hh) <= mpf("1e-20"),
              f"Swift: H at eps_p = {ep} by the identity and by a central difference")
        check(rel(mpf(f64[0]), sy) <= mpf("1e-14") and rel(mpf(f64[1]), hh) <= mpf("1e-14"),
              f"Swift: f64 pow at eps_p = {ep} well within AC #6's 1e-12")
        check(abs(sy - mpf(sy_note)) <= mpf("0.005"), f"Swift: the research note's {sy_note} MPa")
        print(f"  eps_p = {ep}: sigma_y = {num(sy, 20)} MPa, H = {num(hh, 20)} MPa")
        print(f"    task: {sy_task}, {h_task}; relative difference {num(rel(mpf(sy_task), sy), 2)}, "
              f"{num(rel(mpf(h_task), hh), 2)}")
        print(f"    check: H = n sigma_y/(eps0 + eps_p) differs by {num(rel(ident, hh), 2)}, the central "
              f"difference by {num(rel(central, hh), 2)}; f64 pow: {num(rel(mpf(f64[0]), sy), 2)}, "
              f"{num(rel(mpf(f64[1]), hh), 2)}")
    print("  check: docs/research/02-materials-and-fld.md gives 282.71 MPa at 0 and 544.25 MPa at 0.5 for this fit")


def section_cases():
    print("\n4. Cases A to F (AC #1 to #3), material.md#reference-values: E = 207000 MPa, nu = 0.28")
    print("   way 1 = material.md's scalar equation; way 2 = 3-D radial return with sigma33 = 0 by bisection")
    refs = {}
    for case in CASES:
        name, what, sig_n_s, ep_n_s, d_eps_s, _ = case
        sig_n, ep_n, d_eps, hard = case_inputs(case)
        way1 = ScalarReturn(sig_n, ep_n, d_eps, hard, E, NU)
        r = way1.solve()
        r2, s33 = radial_return(sig_n, ep_n, d_eps, hard, E, NU)
        refs[name] = r
        print(f"\n  Case {name}: {what}")
        print(f"    input: sigma_n = ({', '.join(sig_n_s)}) MPa, eps_p_n = {ep_n_s}, "
              f"d_eps = ({', '.join(d_eps_s)})")
        print(f"    sigma_n+1  = {vec(r.sig)} MPa")
        print(f"    d_eps_p    = {num(r.d_eps_p)}")
        print(f"    d_eps33    = {num(r.d_eps33)}")
        print(f"    d_gamma    = {num(r.d_gamma)} 1/MPa")
        print(f"    eps_p_n+1  = {num(r.eps_p)}, beyond_table = {r.beyond}")
        sbar = mises(*r.sig)
        print(f"    yield: sigma_bar(sigma_n+1) = {num(sbar)} MPa, sigma_y(eps_p_n+1) = {num(r.sy)} MPa")
        w12 = max(norm_rel(r2.sig, r.sig), rel(r2.d_eps_p, r.d_eps_p), rel(r2.d_eps33, r.d_eps33),
                  rel(r2.d_gamma, r.d_gamma))
        check(w12 <= AGREE and abs(s33) <= mpf("1e-35"), f"case {name}: way 2 agrees with way 1, with sigma33 = 0")
        check(r.beyond == (name == "E") and r2.beyond == r.beyond, f"case {name}: beyond_table only in case E")
        print(f"    check, way 2: largest difference {num(w12, 2)} (stress normwise, scalars relative); "
              f"sigma33 = {num(s33, 2)} MPa")
        p_sig, p_dep, p_d33, p_dg = PRINTED[name]
        p_sig = tuple(mpf(v) for v in p_sig)
        diffs = [norm_rel(p_sig, r.sig), rel(mpf(p_dep), r.d_eps_p), rel(mpf(p_d33), r.d_eps33),
                 rel(mpf(p_dg), r.d_gamma)]
        check(max(diffs) <= PRINTED_TOL, f"case {name}: material.md's printed values")
        print(f"    check, material.md's printed table: stress {num(diffs[0], 2)} normwise, d_eps_p "
              f"{num(diffs[1], 2)}, d_eps33 {num(diffs[2], 2)}, d_gamma {num(diffs[3], 2)}")
        if r.d_gamma > 0:
            printed_residual = mises(*p_sig) / hard.at(ep_n + mpf(p_dep))[0] - 1
            check(abs(sbar / r.sy - 1) <= AGREE, f"case {name}: sigma_bar(sigma_n+1) = sigma_y(eps_p_n+1)")
            # material.md#reference-values: the printed values lie on the yield surface to 1e-15
            check(abs(printed_residual) <= mpf("1e-15"), f"case {name}: material.md's values on the yield surface")
            print(f"           printed values: yield residual sigma_bar/sigma_y - 1 = {num(printed_residual, 2)}")
        if name == "D":
            sbar_star = mises(*way1.trial)
            check(not way1.plastic() and r.d_eps_p == 0 and r.d_gamma == 0 and r.sig[2] == 60,
                  "case D: elastic, with exact zeros and sigma12 = 60")
            check(rel(r.d_eps33, mpf(-7) / 36000) <= AGREE, "case D: d_eps33 = -7/36000")
            check(rel(sbar_star, mpf("331.859944319954")) <= PRINTED_TOL and abs(sbar_star - mpf("331.86")) <= mpf("0.005"),
                  "case D: sigma_bar* of material.md and of the task")
            check(TABLE.at(mpf(0))[0] < sbar_star < TABLE.at(ep_n)[0], "case D: sigma_y(0) < sigma_bar* < sigma_y(0.03)")
            print(f"    D: sigma_bar(sigma*) = {num(sbar_star)} MPa; sigma_y(0) = "
                  f"{num(TABLE.at(mpf(0))[0])} MPa < sigma_bar* < sigma_y(0.03) = {num(TABLE.at(ep_n)[0])} MPa")
            print(f"       sigma12 = {num(r.sig[2])} exactly, d_eps_p = d_gamma = 0 exactly; d_eps33 = "
                  f"-7/36000 = {num(mpf(-7) / 36000)} (= -nu/(1 - nu) d_eps11)")
            print("       task, AC #3: sigma_bar* = 331.86 MPa")
        if name == "E":
            cont = 480 + mpf(1600) / 3 * (r.eps_p - mpf("0.2"))  # material.md#hardening: the last segment continues
            check(rel(mpf("0.219900887922152"), r.eps_p) <= PRINTED_TOL, "case E: the task's eps_p_n+1")
            check(rel(cont, sbar) <= AGREE, "case E: on the continued last segment")
            print(f"    E: task eps_p_n+1 = 0.219900887922152, relative difference "
                  f"{num(rel(mpf('0.219900887922152'), r.eps_p), 2)}; sigma_y on the continued segment "
                  f"480 + (1600/3)(eps_p - 0.2) = {num(cont)} MPa")
    # AC #3: a state on the yield surface with a zero and with an unloading increment; by hand,
    # σ* = σn + C Δε and Δε33 = −(ν/E)(Δσ11 + Δσ22) = (0.28/207000)·28.75 = 7/180000
    print("\n  AC #3 examples on material.md's table at eps_p_n = 0 (sigma_y = 300 MPa):")
    by_hand = {("0", "0", "0"): ((300, 0, 0), 0),
               ("-0.0001", "0", "0"): ((mpf("277.5390625"), mpf("-6.2890625"), 0), mpf(7) / 180000)}
    for d_eps, (sig_hand, d33_hand) in by_hand.items():
        sr = ScalarReturn((mpf(300), mpf(0), mpf(0)), mpf(0), tuple(mpf(v) for v in d_eps), TABLE, E, NU)
        r = sr.solve()
        check(not sr.plastic() and r.d_gamma == 0 and norm_rel(r.sig, sig_hand) <= AGREE
              and rel(r.d_eps33, d33_hand) <= AGREE, f"AC #3: d_eps = ({', '.join(d_eps)}) from the yield surface is elastic")
        print(f"    sigma_n = (300, 0, 0), d_eps = ({', '.join(d_eps)}): elastic = {not sr.plastic()}, "
              f"sigma_n+1 = {vec(r.sig, 12)} MPa, d_eps33 = {num(r.d_eps33, 12)}")
    return refs


def section_tolerance(refs):
    print("\n5. Tolerance of AC #1: a return map that stops anywhere within |F| <= 1e-12 sigma_y^2/3")
    print("   (material.md#return-mapping), largest change of each value over that interval of d_gamma")
    print("   case  stress    d_eps_p   d_eps33   d_gamma   sigma22   sigma_bar/sigma_y - 1")
    print("         (norm)                                  (alone)")
    tops = [mpf(0)] * 6
    for case in CASES:
        name = case[0]
        if name == "D":
            continue
        sig_n, ep_n, d_eps, hard = case_inputs(case)
        sr = ScalarReturn(sig_n, ep_n, d_eps, hard, E, NU)
        ref = refs[name]
        dev = [mpf(0)] * 6
        for t in (mpf("1e-12"), mpf("-1e-12")):
            r = sr.solve(t)
            now = [norm_rel(r.sig, ref.sig), rel(r.d_eps_p, ref.d_eps_p), rel(r.d_eps33, ref.d_eps33),
                   rel(r.d_gamma, ref.d_gamma), rel(r.sig[1], ref.sig[1]), abs(mises(*r.sig) / r.sy - 1)]
            dev = [max(a, b) for a, b in zip(dev, now)]
        tops = [max(a, b) for a, b in zip(tops, dev)]
        print(f"   {name}     " + "  ".join(f"{num(v, 2):<8}" for v in dev))
    print("   max   " + "  ".join(f"{num(v, 2):<8}" for v in tops))
    stress_top, scalar_top, e22 = tops[0], max(tops[1:4]), rel_e22(refs)
    # material.md#reference-values prints these maxima to two digits as 4.9e-13, 7.5e-13 and
    # 1.2e-11; the unrounded values lie a little above them, so the check is the rounding,
    # together with the acceptance criteria's 1e-12 for the stress, the scalars and the yield condition
    check(f"{float(stress_top):.1e}" == "4.9e-13" and f"{float(scalar_top):.1e}" == "7.5e-13"
          and f"{float(e22):.1e}" == "1.2e-11", "tolerance: the maxima round to material.md's 4.9e-13, 7.5e-13, 1.2e-11")
    check(stress_top < 1e-12 and scalar_top < 1e-12 and tops[5] < 1e-12,
          "tolerance: any stop within the criterion meets AC #1's and AC #2's 1e-12")
    check(e22 > 1e-12, "tolerance: case E's sigma22 alone exceeds 1e-12, so the stress is compared normwise")
    print(f"   So the stress moves at most {num(stress_top, 3)} normwise and the scalars at most "
          f"{num(scalar_top, 3)} (material.md, to two digits: 4.9e-13 and 7.5e-13);")
    print(f"   E's sigma22 alone moves {num(e22, 3)} (material.md: up to 1.2e-11), so a componentwise 1e-12 would fail.")
    worst = mpf(0)
    for case in CASES:
        r = ScalarReturn(*case_inputs(case, rounded=True), mpf(207000.0), mpf(0.28)).solve()
        ref = refs[case[0]]
        worst = max(worst, norm_rel(r.sig, ref.sig), rel(r.d_eps_p, ref.d_eps_p),
                    rel(r.d_eps33, ref.d_eps33), rel(r.d_gamma, ref.d_gamma))
    check(worst <= mpf("1e-15"), "tolerance: rounding the inputs to f64 moves the values by at most 1e-15")
    print(f"   Rounding every input to f64 (0.28, 0.01, 0.0005, ...) moves the values by at most {num(worst, 2)}.")


def rel_e22(refs):
    """The change of case E's σ22 over the convergence interval."""
    sr = ScalarReturn(*case_inputs(CASES[4]), E, NU)
    return max(rel(sr.solve(t).sig[1], refs["E"].sig[1]) for t in (mpf("1e-12"), mpf("-1e-12")))


def section_uniaxial():
    print("\n6. Uniaxial check (AC #7), material.md#uniaxial-check")

    def ratios(delta):
        p = ((2 - delta) / 3, (-1 + 2 * delta) / 3)  # P (1, δ, 0), the flow direction for σ = σ11 (1, δ, 0)
        sbar = mp.sqrt(1 - delta + delta**2)  # σ̄/|σ11|
        xi = 2 * sbar**2 / 3  # ξ = (2/3) σ̄²
        # Δε22ᵖ/Δε11ᵖ, |σ11|/σ̄, Δε̄p/|Δε11ᵖ| = √(2ξ/3)/(Pσ)11
        return p[1] / p[0], 1 / sbar, mp.sqrt(2 * xi / 3) / p[0]

    exact, tilt = ratios(mpf(0)), ratios(mpf("1e-9"))
    check(rel(exact[0], mpf(-1) / 2) <= AGREE and rel(exact[1], 1) <= AGREE and rel(exact[2], 1) <= AGREE,
          "uniaxial: d_eps22_p/d_eps11_p = -1/2, |sigma11| = sigma_bar, d_eps_p = |d_eps11_p|")
    # AC #7: a residual of 1e-9 σ11 "tilts the flow direction by about 1e-9"; its limits are
    # 1e-6, 1e-8 and 1e-9
    check(abs(tilt[0] + mpf(1) / 2) <= mpf("1e-9") and abs(tilt[1] - 1) <= mpf("1e-9")
          and abs(tilt[2] - 1) <= mpf("1e-15"), "uniaxial: a sigma22 residual of 1e-9 sigma11 stays within AC #7")
    print(f"  sigma22 = 0: d_eps22_p/d_eps11_p = {num(exact[0])}, |sigma11|/sigma_bar = {num(exact[1])}, "
          f"d_eps_p/|d_eps11_p| = {num(exact[2])}")
    print(f"  sigma22 = 1e-9 sigma11 (the driver's residual): ratio + 0.5 = {num(tilt[0] + 0.5, 3)} "
          f"(AC: 1e-6 absolute); |sigma11|/sigma_y - 1 = {num(tilt[1] - 1, 3)} (AC: 1e-8);")
    print(f"  d_eps_p/|d_eps11_p| - 1 = {num(tilt[2] - 1, 3)} per step (AC: 1e-9 for the sum)")
    first = mpf("286.57") / E  # uniaxial stress: ε11 = σ11/E at first yield (material.md#elasticity)
    print(f"  Published BH250 end points (docs/research/02-materials-and-fld.md): sigma_y(0) = 286.57 MPa, so "
          f"uniaxial yield starts at eps11 = {num(first, 6)};")
    print("  the first plastic step (eps11 = 0.002) has a plastic part near 6e-4, not a small one.")


class SplitMix64:
    """SplitMix64 (Steele, Lea & Flood 2014)."""

    def __init__(self, seed):
        self.state = seed & MASK64

    def next(self):
        self.state = (self.state + 0x9E3779B97F4A7C15) & MASK64
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & MASK64
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & MASK64
        return z ^ (z >> 31)

    def uniform(self):
        return (self.next() >> 11) * 2.0**-53  # [0, 1)


def table_f64(points):
    """material.md#hardening in f64, with a binary search for the segment."""
    es = [float(a) for a, _ in points]
    ys = [float(b) for _, b in points]
    m = len(es) - 1
    hs = [(ys[k + 1] - ys[k]) / (es[k + 1] - es[k]) for k in range(m)]

    def at(ep):
        if ep >= es[m]:  # at and past the last point: the last segment continues from the last point
            return ys[m] + hs[m - 1] * (ep - es[m]), hs[m - 1], ep > es[m]
        k = max(bisect.bisect_right(es, ep) - 1, 0)  # the segment that starts at or before ep
        return ys[k] + hs[k] * (ep - es[k]), hs[k], False

    return at


def swift_f64(k, e0, n):
    def at(ep):
        b = e0 + ep
        return k * b**n, n * k * b ** (n - 1.0), False  # Swift (1952), material.md#hardening

    return at


class NotConverged(Exception):
    pass


def return_map_f64(sig_n, ep_n, d_eps, hard, e=207000.0, nu=0.28, budget=50):
    """material.md#return-mapping in f64. rtsafe (Press et al. 2007, §9.4): the bracket is
    found by doubling from the first Newton step, a Newton step that leaves it is replaced
    by bisection, and every evaluation of F counts toward the budget of 50."""
    g, c11, c12, _ = elastic(e, nu)
    t11 = sig_n[0] + c11 * d_eps[0] + c12 * d_eps[1]  # step 1
    t22 = sig_n[1] + c12 * d_eps[0] + c11 * d_eps[1]
    t12 = sig_n[2] + g * d_eps[2]
    if mises(t11, t22, t12, math.sqrt) <= hard(ep_n)[0]:  # step 2, no tolerance
        d33 = -(nu / e) * ((t11 - sig_n[0]) + (t22 - sig_n[1]))
        return dict(sig=(t11, t22, t12), d_eps_p=0.0, d_eps33=d33, d_gamma=0.0, eps_p=ep_n,
                    beyond=hard(ep_n)[2], evals=0)
    r2 = math.sqrt(2.0)
    a1s, a2s, a3s = (t11 + t22) / r2, (t22 - t11) / r2, t12  # step 3
    c1, c2 = e / (3.0 * (1.0 - nu)), 2.0 * g

    def fun(dg):
        q1, q2 = 1.0 / (1.0 + c1 * dg), 1.0 / (1.0 + c2 * dg)
        a1, a2, a3 = a1s * q1, a2s * q2, a3s * q2
        xi = a1 * a1 / 3.0 + a2 * a2 + 2.0 * a3 * a3
        root = math.sqrt(2.0 * xi / 3.0)
        dep = dg * root
        sy, h, beyond = hard(ep_n + dep)
        f = 0.5 * xi - sy * sy / 3.0
        # material.md#return-mapping, "Solving F(Δγ) = 0": ξ′, Δε̄p′ and F′
        dxi = -(2.0 / 3.0) * a1 * a1 * c1 * q1 - 2.0 * a2 * a2 * c2 * q2 - 4.0 * a3 * a3 * c2 * q2
        ddep = (2.0 * xi + dg * dxi) / (3.0 * root)
        df = 0.5 * dxi - (2.0 / 3.0) * sy * h * ddep
        return f, df, abs(f) <= 1e-12 * sy * sy / 3.0, (a1, a2, a3, dep, beyond)

    def finish(dg, aux, evals):
        a1, a2, a3, dep, beyond = aux
        sig = ((a1 - a2) / r2, (a1 + a2) / r2, a3)  # step 4
        d33 = -(nu / e) * ((sig[0] - sig_n[0]) + (sig[1] - sig_n[1])) - dg * (sig[0] + sig[1]) / 3.0  # step 5
        return dict(sig=sig, d_eps_p=dep, d_eps33=d33, d_gamma=dg, eps_p=ep_n + dep, beyond=beyond, evals=evals)

    f, df, conv, aux = fun(0.0)
    evals = 1
    if conv:
        return finish(0.0, aux, evals)
    lo, x = 0.0, -f / df  # the first Newton step
    while True:  # doubling until F < 0
        if evals >= budget:
            raise NotConverged
        f, df, conv, aux = fun(x)
        evals += 1
        if conv:
            return finish(x, aux, evals)
        if f < 0:
            hi = x
            break
        lo, x = x, 2.0 * x
    while evals < budget:
        xn = x - f / df
        if not lo < xn < hi:
            xn = 0.5 * (lo + hi)  # the Newton step left the bracket: bisect
        x = xn
        f, df, conv, aux = fun(x)
        evals += 1
        if conv:
            return finish(x, aux, evals)
        if f > 0:
            lo = x
        else:
            hi = x
    raise NotConverged


def uniaxial_f64(hard, sign, e=207000.0, nu=0.28, ep_max=0.6):
    """material.md#uniaxial-check: Δε11 = ±0.001 per step, Δε22 by a secant iteration to
    |σ22| <= 1e-9 σy, Δγ12 = 0; up to ε̄p = 0.6."""
    sig, ep, sum_p = (0.0, 0.0, 0.0), 0.0, 0.0
    w_stress = w_ratio = w_sum = 0.0
    min_dp, first_beyond, plastic, step = math.inf, None, 0, 0
    while ep < ep_max and step < 1000:
        step += 1
        d11 = sign * 1e-3
        tol = 1e-9 * hard(ep)[0]

        def run(d22, sig=sig, ep=ep, d11=d11):
            return return_map_f64(sig, ep, (d11, d22, 0.0), hard, e, nu)

        x0 = -nu * d11
        r0 = run(x0)
        r, d22 = r0, x0
        if abs(r0["sig"][1]) > tol:
            x1 = -0.5 * d11
            r1 = run(x1)
            for _ in range(100):
                if abs(r1["sig"][1]) <= tol:
                    break
                f0, f1 = r0["sig"][1], r1["sig"][1]
                x0, x1, r0 = x1, x1 - f1 * (x1 - x0) / (f1 - f0), r1
                r1 = run(x1)
            else:
                raise RuntimeError("the secant iteration did not converge")
            r, d22 = r1, x1
        ds11, ds22 = r["sig"][0] - sig[0], r["sig"][1] - sig[1]
        dp11 = d11 - (ds11 - nu * ds22) / e  # Δεᵖ = Δε − C⁻¹Δσ
        dp22 = d22 - (ds22 - nu * ds11) / e
        sum_p += abs(dp11)
        if r["d_gamma"] > 0:
            plastic += 1
            sy = hard(r["eps_p"])[0]
            w_stress = max(w_stress, abs(abs(r["sig"][0]) / sy - 1.0))
            w_ratio = max(w_ratio, abs(dp22 / dp11 + 0.5))
            w_sum = max(w_sum, abs(r["eps_p"] / sum_p - 1.0))
            min_dp = min(min_dp, abs(dp11))
            if r["beyond"] and first_beyond is None:
                first_beyond = (step, ep, r["eps_p"])
        sig, ep = r["sig"], r["eps_p"]
    return dict(steps=step, plastic=plastic, stress=w_stress, ratio=w_ratio, sum=w_sum, min_dp=min_dp,
                first_beyond=first_beyond)


def robustness_f64(hard, n=1000, seed=1, ep_max=0.6):
    """Random admissible states σ̄(σn) < σy(ε̄pn), ε̄pn < ep_max, increments up to 0.05."""
    rng = SplitMix64(seed)
    evals, worst, failures, decreases = [], -math.inf, 0, 0
    for _ in range(n):
        ep_n = ep_max * rng.uniform()
        d = [2.0 * rng.uniform() - 1.0 for _ in range(3)]
        scale = rng.uniform() * hard(ep_n)[0] / mises(*d, sqrt=math.sqrt)
        sig_n = tuple(di * scale for di in d)
        d_eps = tuple(0.05 * (2.0 * rng.uniform() - 1.0) for _ in range(3))
        try:
            r = return_map_f64(sig_n, ep_n, d_eps, hard)
        except NotConverged:
            failures += 1
            continue
        evals.append(r["evals"])
        worst = max(worst, mises(*r["sig"], sqrt=math.sqrt) / hard(r["eps_p"])[0] - 1.0)
        decreases += r["eps_p"] < ep_n
    return np.array(evals), worst, failures, decreases


def section_f64(refs):
    print("\n7. Plausibility in f64 (not reference values): material.md's algorithm, rtsafe, budget 50")
    hards = {"table": table_f64(TABLE_POINTS), "swift": swift_f64(*(float(v) for v in SWIFT_F_PARAMS))}
    worst_s, worst_x, most = mpf(0), mpf(0), 0
    for case in CASES:
        name, _, sig_n, ep_n, d_eps, hard = case
        r = return_map_f64(tuple(float(v) for v in sig_n), float(ep_n), tuple(float(v) for v in d_eps), hards[hard])
        ref = refs[name]
        worst_s = max(worst_s, norm_rel(tuple(mpf(v) for v in r["sig"]), ref.sig))
        worst_x = max(worst_x, *(rel(mpf(r[k]), getattr(ref, k)) for k in ("d_eps_p", "d_eps33", "d_gamma")))
        most = max(most, r["evals"])
    check(worst_s <= mpf("1e-12") and worst_x <= mpf("1e-12") and most <= 50,
          "f64: cases A to F within AC #1's 1e-12, within the budget of 50")
    print(f"  Cases A to F: stress within {num(worst_s, 2)} normwise, scalars within {num(worst_x, 2)} "
          f"(AC #1: 1e-12); at most {most} evaluations of F")
    # Stand-in for the BH250 curve: 251 points, eps_p = 0 to 0.5, from the Swift fit through the
    # published end points (K 608.84, eps0 0.0101, n 0.16399; docs/research/02-materials-and-fld.md)
    stand_in = [(k / 500, round(608.84 * (0.0101 + k / 500) ** 0.16399, 2)) for k in range(251)]
    check(all(b2 >= b1 for (_, b1), (_, b2) in zip(stand_in, stand_in[1:])), "f64: the stand-in curve does not fall")
    print(f"  Stand-in for BH250: 251 points, eps_p = 0 to 0.5, sigma_y from {stand_in[0][1]} to "
          f"{stand_in[-1][1]} MPa, rounded to 0.01 MPa")
    hard = table_f64(stand_in)
    for sign, label in ((1.0, "tension"), (-1.0, "compression")):
        u = uniaxial_f64(hard, sign)
        check(u["stress"] <= 1e-8 and u["ratio"] <= 1e-6 and u["sum"] <= 1e-9,
              f"f64 uniaxial {label}: AC #7's 1e-8, 1e-6 and 1e-9")
        check(u["first_beyond"] is not None and u["first_beyond"][1] <= 0.5 < u["first_beyond"][2],
              f"f64 uniaxial {label}: beyond_table from the first step past eps_p = 0.5")
        check(u["min_dp"] > 1e-4, f"f64 uniaxial {label}: no plastic step has a small plastic part")
        step, ep_before, ep_after = u["first_beyond"]
        print(f"  Uniaxial {label}: {u['steps']} steps, {u['plastic']} plastic; |sigma11|/sigma_y - 1 <= "
              f"{u['stress']:.1e}, |ratio + 0.5| <= {u['ratio']:.1e}, eps_p vs sum |d_eps11_p| <= {u['sum']:.1e};")
        print(f"    smallest plastic |d_eps11_p| = {u['min_dp']:.2e}; beyond_table first at step {step}, "
              f"eps_p {ep_before:.6f} -> {ep_after:.6f}")
    curves = [("material.md's table", hards["table"]), ("the BH250 stand-in", hard),
              ("Swift K 609, eps0 0.0101, n 0.167", swift_f64(609.0, 0.0101, 0.167))]
    for label, h in curves:
        ev, worst, failures, decreases = robustness_f64(h)
        check(failures == 0 and ev.max() <= 50 and worst <= 1e-12 and decreases == 0,
              f"f64 robustness, {label}: AC #8 (converges, yield within 1e-12, eps_p never falls)")
        print(f"  1000 random states (SplitMix64 seed 1; not the test's mapping), {label}: {failures} not converged,")
        print(f"    evaluations of F: median {np.median(ev):.0f}, 99th percentile {np.percentile(ev, 99):.0f}, "
              f"max {ev.max()} of 50; max sigma_bar/sigma_y - 1 = {worst:.1e}; eps_p decreased {decreases} times")
    r = return_map_f64((0.0, 0.0, 0.0), 0.0, (0.05, -0.05, 0.05), hard)
    check(r["evals"] <= 50, "f64: the largest trial within the budget of 50")
    print(f"  Largest trial, d_eps = (0.05, -0.05, 0.05) from zero on the stand-in: {r['evals']} evaluations of F")


def main():
    print("FS-104 reference values (verifier), from docs/theory/material.md; mpmath with", mp.mp.dps, "digits")
    section_elastic()
    section_table()
    section_swift()
    refs = section_cases()
    section_tolerance(refs)
    section_uniaxial()
    section_f64(refs)
    print(f"\nAll {len(CHECKED)} checks hold.")


if __name__ == "__main__":
    main()
