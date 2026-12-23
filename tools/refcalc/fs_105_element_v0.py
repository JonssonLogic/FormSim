"""FS-105 reference values (verifier): the one-point BT shell element v0.

Task: FS-105, "Element v0: the one-point BT shell with hourglass control, lumped mass and time
step". Computed from the task and the theory chapters only; the implementation under crates/,
the task's branch and its pull request were not read.

Theory:
- docs/theory/shell.md, every section from "Nodal variables and element state" to "Pitfalls":
  the frame, A and B, the velocity strains, which configuration, the through-thickness
  integration, the nodal forces, the hourglass control, mass and rotary inertia, the time step,
  element validity and the reference values.
- docs/theory/material.md, "Conventions", "Elasticity" and steps 1 and 2 of "Return mapping":
  the elastic step, which the task's flat table at 1e6 MPa keeps (no stress here comes near it).
- docs/theory/explicit.md, "Central differences": the element pass gets x_n, x_{n+1} and the
  half-step velocities.
- ADR-0005 (mm, t, s, N, MPa; Voigt order (11, 22, 12) with engineering shear strain and tensor
  shear stress) and ADR-0006 (M1's element: no BWC, BLT's hourglass control with the conjugate
  moments, the elastic moduli).
Units: mm, t, s, N, MPa. Strain rates in 1/s, curvature rates in 1/(mm s), resultants per unit
length (N/mm and N mm/mm), nodal forces in N and nodal moments in N mm.

Papers:
- Belytschko, T., Lin, J.I. & Tsay, C.-S. (1984), CMAME 42:225-251: the element as shell.md
  writes it; the hourglass control of section 4 and Appendix B (eqs. 4.6 to 4.8 and B.11).
- Flanagan, D.P. & Belytschko, T. (1981), IJNME 17:679-706: the hourglass vector τ, orthogonal
  to the linear fields, and the mean-gradient B.
- MacNeal, R.H. & Harder, R.L. (1985), Finite Elem. Anal. Des. 1:3-20: the five-element patch,
  its loads and its exact solutions (at unit scale σx = σy = 1333 and τxy = 400; the moments
  1.111e-7 and 0.3333e-7).
- Abramowitz, M. & Stegun, I.A. (1964), Table 25.4, as shell.md prints it: Gauss-Legendre
  points and weights. numpy's leggauss (eigenvalues of the symmetric Legendre companion matrix
  and one Newton step) is a third source.
- Press, W.H. et al. (2007), Numerical Recipes, 3rd ed., §4.6 (gauleg): Newton's method on the
  Legendre polynomial from the guesses cos(π(i - 1/4)/(n + 1/2)).

Sections and the acceptance criteria they serve:
 1. AC #1: the reference element in exact rational arithmetic (its frame is the identity) and
    its edge lengths to 50 digits; checked with B from the isoparametric Jacobian at the
    centre, A from the shoelace formula and from 4 det J, τ as the null vector of (1, x̂, ŷ),
    and against shell.md's table.
 2. AC #2: the rotated copy to 50 digits; R by Rodrigues' formula and by the matrix
    exponential; the frame from the rotated nodes equals R E, and the local values equal the
    unrotated ones; then how far f64 inputs and f64 arithmetic move them.
 3. AC #3: rigid motion of the reference element in exact arithmetic, against the closed form
    4 zw (ω̂y, -ω̂x) Δt; and why the test must take the reference element as the midpoint
    configuration.
 4. AC #4: Cayley rotations in exact arithmetic (checked against their defining relation),
    the strain increments to 50 digits and in f64; the full turn in 1000 steps; the error of
    rates taken at x_{n+1}, against 1 - cos Δθ; and a 1000-step f64 run of the prestressed
    element (plausibility) with shell.md's velocities W x_{n+1/2}/Δt, and for comparison with
    the position differences (x_{n+1} − x_n)/Δt. Each run prints the velocities it prescribes.
 5. AC #5 and #6: the hourglass equilibrium and the two power identities in exact arithmetic.
 6. AC #7: Gauss-Legendre points and weights for NIP 3 to 9 by Newton's method to 50 digits,
    against shell.md's table, numpy and the exactness of the rule; then Newton in f64.
 7. AC #8: MacNeal and Harder's patch tests through the whole element step, against the exact
    plane-stress solutions.
 8. AC #9: bending of a flat element through the whole step for NIP 3 to 9, against the closed
    form.
 9. AC #11: mass, rotary inertia and time step of the reference element against the task's
    values; the square element and the twist against shell.md's closed forms.
10. AC #12: corner Jacobians of the reference element and of an inverted and a non-convex
    element; Σ JI = 4A as the check.
11. AC #13: one full step of a rotated, warped element: rates, layer stresses, thickness,
    resultants, hourglass resultants and energy, nodal forces and Δte. The second ways: the
    forces as derivatives of the internal power (virtual power), the internal-power identity
    for random velocities, equilibrium, the resultants by exact integration of the polynomial
    stress profile, the rates through the isoparametric Jacobian, the rates as the exact
    gradients of affine fields on the warped midpoint configuration (random fields, and the
    scenario's own v and ω through their affine interpolants, which exist because the nodes are
    not coplanar), the hourglass energy as the change of Q²/2C, NIP 7 against NIP 5, and
    objectivity (the same step on the unrotated element). Then how far an f64 run and 1-ulp
    changes of the inputs move the values.
AC #10 compares the element with FS-104's update; its reference is FS-104's function with the
BH250 curve under crates/, so this script gives no values for it. AC #14 and #15 need none.

Every check the script prints is also enforced by check(), so a rerun stops when a value
drifts. The thresholds:
- exact equality in rational arithmetic;
- 1e-40 where two 50-digit computations must agree;
- 1e-14 relative against values printed to 15 or 16 digits (shell.md's tables, the task), and
  1e-21 absolute against shell.md's 22-digit Gauss table;
- the acceptance criteria's own tolerances for the f64 runs, which show the margin.
The last line counts the checks that held.

Run: python tools/refcalc/fs_105_element_v0.py   (numpy and mpmath; a few seconds)
"""

import math
import random
from fractions import Fraction
from types import SimpleNamespace as NS

import mpmath as mp
import numpy as np

mp.mp.dps = 50
mpf = mp.mpf
CHECKED = []  # the checks that held
AGREE = mpf("1e-40")  # two 50-digit computations of one value
PRINTED = mpf("1e-14")  # values printed to 15 or 16 digits (shell.md's tables, the task)
GAUSS_PRINTED = mpf("1e-21")  # shell.md's Gauss table, 22 digits (absolute)
H = (1, -1, 1, -1)  # the hourglass pattern h (shell.md#corotational-frame)

# Inputs of shell.md#reference-values and of the task
E_REF = 207000  # MPa
NU_REF = Fraction(7, 25)  # 0.28, so G = 80859.375 MPa
KAPPA = Fraction(5, 6)  # shear correction factor (shell.md#nodal-forces)
R_REF = Fraction(1, 20)  # rm = rb = rw = 0.05
RHO = Fraction(785, 10**11)  # 7.85e-9 t/mm^3 (AC #11)
REF_NODES = (("0", "0", "0"), ("2", "0", "0.1"), ("2.2", "1.5", "0"), ("-0.1", "1.2", "0.1"))  # mm
ROT_AXIS, ROT_ANGLE, ROT_SHIFT = (1, 2, 3), "0.7", (10, -5, 3)  # AC #2

# shell.md#reference-values, as printed there
SHELL_TABLE = {
    "x_hat": ("-1.025", "0.975", "1.175", "-1.125"),
    "y_hat": ("-0.675", "-0.675", "0.825", "0.525"),
    "z_hat": ("-0.05", "0.05", "-0.05", "0.05"),
    "A": ("2.895",),
    "B1": ("-0.207253886010363", "0.259067357512953", "0.207253886010363", "-0.259067357512953"),
    "B2": ("-0.362694300518135", "-0.379965457685665", "0.362694300518135", "0.379965457685665"),
    "tau": ("1.17098445595855", "-0.963730569948187", "0.829015544041451", "-1.03626943005181"),
    "BB": ("0.771981947315513",),
    "max L, Ls": ("2.32163735324878", "1.24696477507518"),
    "CM, CB, CW at t = 1": ("2891.38601036269", "120.474417098446", "216.742978372275"),
    "CM, CB, CW at t = 0.8": ("2313.10880829016", "61.6829015544042", "110.972404926605"),
}
SHELL_LS_PROJECTED = "1.24812"  # shell.md#time-step, edges projected onto the element plane
ROT_TABLE = (
    ("0.781639173907025", "0.550117230704358", "-0.293957878438581"),
    ("-0.482929284214212", "0.832030133774635", "0.272956338888314"),
    ("0.394739798173800", "-0.0713924994178758", "0.916015066887317"),
)
# shell.md#reference-values (Abramowitz and Stegun 1964, Table 25.4): the points zeta >= 0
# in ascending order, and their weights
GAUSS_TABLE = {
    3: (("0", "0.7745966692414833770359"), ("0.8888888888888888888889", "0.5555555555555555555556")),
    4: (("0.3399810435848562648027", "0.8611363115940525752239"),
        ("0.6521451548625461426269", "0.3478548451374538573731")),
    5: (("0", "0.5384693101056830910363", "0.9061798459386639927976"),
        ("0.5688888888888888888889", "0.4786286704993664680413", "0.2369268850561890875143")),
    6: (("0.2386191860831969086305", "0.6612093864662645136614", "0.9324695142031520278123"),
        ("0.4679139345726910473899", "0.3607615730481386075698", "0.1713244923791703450403")),
    7: (("0", "0.4058451513773971669066", "0.7415311855993944398639", "0.9491079123427585245262"),
        ("0.4179591836734693877551", "0.3818300505051189449504", "0.2797053914892766679015",
         "0.1294849661688696932706")),
    8: (("0.1834346424956498049395", "0.5255324099163289858177", "0.7966664774136267395916",
         "0.9602898564975362316836"),
        ("0.3626837833783619829652", "0.3137066458778872873380", "0.2223810344533744705444",
         "0.1012285362903762591525")),
    9: (("0", "0.3242534234038089290385", "0.6133714327005903973087", "0.8360311073266357942994",
         "0.9681602395076260898356"),
        ("0.3302393550012597631645", "0.3123470770400028400686", "0.2606106964029354623187",
         "0.1806481606948574040585", "0.08127438836157441197189")),
}
# AC #11, "computed by the orchestrator"
TASK_MASS = {"me": "2.272575e-8", "alpha": "0.361875", "Ie": "8.22388078125e-9",
             "c": "5349080.223334549", "dte": "2.331176058335199e-7"}

# MacNeal and Harder's (1985) patch: the corners of 0.24 x 0.12 and the four interior nodes
PATCH_XY = (("0", "0"), ("0.24", "0"), ("0.24", "0.12"), ("0", "0.12"),
            ("0.04", "0.02"), ("0.18", "0.03"), ("0.16", "0.08"), ("0.08", "0.08"))
PATCH_ELEMENTS = ((0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7), (4, 5, 6, 7))
PATCH_INTERIOR = (4, 5, 6, 7)

# AC #13: the scenario of section 11 (all inputs exact in f64 except dt and t_n)
SC_V = ((150, -90, 60), (-80, 130, -40), (110, 50, 120), (-60, -100, -70))  # mm/s, global
SC_W = ((200, -150, 120), (-180, 220, -90), (160, 90, -210), (-110, -170, 140))  # rad/s, global
SC_DT = 1e-5  # s, the f64 value of the literal 1e-5
SC_T = "0.8"  # mm, t_n
SC_NIP = 5
SC_SIG = ((120, 60, 0), (-40, 35, 0), (25, -30, 20))  # sigma_n,c(zeta) = a0 + a1 zeta + a2 zeta^2 (MPa)
SC_S31, SC_S23 = 15, -8  # MPa
SC_Q = (40, -30, 8, -5, 25)  # Q^M_x, Q^M_y (N), Q^B_x, Q^B_y (N mm), Q^W (N)
SC_R = (Fraction(1, 20), Fraction(1, 25), Fraction(3, 100))  # rm, rb, rw = 0.05, 0.04, 0.03


# ---------------------------------------------------------------- numbers and helpers

class Arith:
    """The number type of one computation: exact rationals, 50-digit mpmath or f64."""

    def __init__(self, name, num, sqrt, exp):
        self.name, self.num, self.sqrt, self.exp = name, num, sqrt, exp


def M(x):
    """Any number (Fraction, int, float, str, mpf) as an mpf; a float converts exactly."""
    if isinstance(x, Fraction):
        return mpf(x.numerator) / x.denominator
    return mpf(x)


def to_f64(x):
    """x rounded to the nearest f64, through its exact binary value (mpmath's man_exp is the
    unsigned mantissa, and rounding to nearest is symmetric)."""
    x = M(x)
    if x == 0:
        return 0.0
    man, exp = x.man_exp
    f = float(Fraction(man) * Fraction(2) ** exp)
    return -f if x < 0 else f


def _q_num(x):
    if isinstance(x, float):
        raise TypeError("a float in exact arithmetic")
    return Fraction(x)


def _q_sqrt(q):
    """The square root of the square of a rational; anything else is an error."""
    rn, rd = math.isqrt(q.numerator), math.isqrt(q.denominator)
    if rn * rn != q.numerator or rd * rd != q.denominator:
        raise ValueError(f"{q} is not the square of a rational")
    return Fraction(rn, rd)


def _f_num(x):
    return to_f64(x) if isinstance(x, mpf) else float(x)


QQ = Arith("exact", _q_num, _q_sqrt, None)
MP = Arith("50-digit", M, mp.sqrt, mp.exp)
F64 = Arith("f64", _f_num, math.sqrt, math.exp)


def num(x, digits=17):
    """x with `digits` significant digits."""
    return mp.nstr(M(x), digits)


def vec(v, digits=17):
    return "(" + ", ".join(num(x, digits) for x in v) + ")"


def fracs(v):
    return "(" + ", ".join(str(x) for x in v) + ")"


def rel(a, b):
    """|a - b| / |b|, or |a - b| when b = 0."""
    a, b = M(a), M(b)
    return abs(a - b) / abs(b) if b != 0 else abs(a - b)


def nrel(a, b):
    """|a - b| / |b| with the Euclidean norm, or |a - b| when b = 0."""
    d = mp.sqrt(sum((M(x) - M(y)) ** 2 for x, y in zip(a, b)))
    n = mp.sqrt(sum(M(y) ** 2 for y in b))
    return d / n if n != 0 else d


def maxabs(v):
    return max(abs(M(x)) for x in v)


def check(ok, what):
    """Stop the run when a check fails; unlike assert, this also runs under python -O."""
    if not ok:
        raise AssertionError(f"check failed: {what}")
    CHECKED.append(what)


def sub(a, b):
    return [a[0] - b[0], a[1] - b[1], a[2] - b[2]]


def add(a, b):
    return [a[0] + b[0], a[1] + b[1], a[2] + b[2]]


def scale(s, a):
    return [s * a[0], s * a[1], s * a[2]]


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def dot4(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def local(frame, a):
    """â = Eᵀ a with E = [ê1 ê2 ê3] (shell.md#corotational-frame)."""
    return [dot(frame[0], a), dot(frame[1], a), dot(frame[2], a)]


def to_global(frame, a):
    """a = E â."""
    return [frame[0][k] * a[0] + frame[1][k] * a[1] + frame[2][k] * a[2] for k in range(3)]


def skew(w):
    """The skew matrix W of w, W a = w × a (rows)."""
    return [[0, -w[2], w[1]], [w[2], 0, -w[0]], [-w[1], w[0], 0]]


def matmul(a, b):
    return [[a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j] for j in range(3)] for i in range(3)]


def matvec(a, x):
    return [a[i][0] * x[0] + a[i][1] * x[1] + a[i][2] * x[2] for i in range(3)]


def transpose(a):
    return [[a[j][i] for j in range(3)] for i in range(3)]


def det3(a):
    return dot(a[0], cross(a[1], a[2]))


def eye():
    return [[1 if i == j else 0 for j in range(3)] for i in range(3)]


def edges(x):
    return [sub(x[(i + 1) % 4], x[i]) for i in range(4)]


# ---------------------------------------------------------------- the element (shell.md)

def geometry(x, ar):
    """The frame, local coordinates, A, B, τ, zw and BB at the configuration x (four nodes)."""
    s3 = cross(sub(x[2], x[0]), sub(x[3], x[1]))  # s3 = r31 × r42 (shell.md#corotational-frame)
    n3 = ar.sqrt(dot(s3, s3))
    e3 = [c / n3 for c in s3]  # ê3 = s3/|s3|
    r21 = sub(x[1], x[0])
    s1 = sub(r21, scale(dot(r21, e3), e3))  # s1 = r21 − (r21·ê3) ê3
    n1 = ar.sqrt(dot(s1, s1))
    e1 = [c / n1 for c in s1]  # ê1 = s1/|s1|
    e2 = cross(e3, e1)  # ê2 = ê3 × ê1
    frame = (e1, e2, e3)
    xbar = [(x[0][k] + x[1][k] + x[2][k] + x[3][k]) / 4 for k in range(3)]  # centroid x̄
    loc = [local(frame, sub(x[i], xbar)) for i in range(4)]  # x̂I = ê1·(xI − x̄), ŷI, ẑI
    xh, yh, zh = ([p[k] for p in loc] for k in range(3))
    # shell.md#area-and-b: 2A = x̂31 ŷ42 − x̂42 ŷ31; B1 = [ŷ24, ŷ31, ŷ42, ŷ13]/2A; B2 = [x̂42, x̂13, x̂24, x̂31]/2A
    two_a = (xh[2] - xh[0]) * (yh[3] - yh[1]) - (xh[3] - xh[1]) * (yh[2] - yh[0])
    b1 = [(yh[1] - yh[3]) / two_a, (yh[2] - yh[0]) / two_a, (yh[3] - yh[1]) / two_a, (yh[0] - yh[2]) / two_a]
    b2 = [(xh[3] - xh[1]) / two_a, (xh[0] - xh[2]) / two_a, (xh[1] - xh[3]) / two_a, (xh[2] - xh[0]) / two_a]
    hx, hy = dot4(H, xh), dot4(H, yh)
    tau = [H[i] - hx * b1[i] - hy * b2[i] for i in range(4)]  # τI = hI − (hJ x̂J) B1I − (hJ ŷJ) B2I
    return NS(frame=frame, xbar=xbar, xh=xh, yh=yh, zh=zh,
              zw=dot4(H, zh) / 4,  # ẑI = zw hI, so zw = hI ẑI / 4
              s3=n3, area=two_a / 2, b1=b1, b2=b2, tau=tau, bb=dot4(b1, b1) + dot4(b2, b2))


def rates(g, v, w):
    """shell.md#velocity-strains and the hourglass rates of shell.md#hourglass-control (BLT
    eqs. 4.6 and B.11), with the frame, B, τ and zw of g; v and w global."""
    vh = [local(g.frame, v[i]) for i in range(4)]  # v̂I = Eᵀ vI
    th = [local(g.frame, w[i]) for i in range(4)]  # θ̂I = Eᵀ ωI
    vx, vy, vz = ([p[k] for p in vh] for k in range(3))
    tx, ty = [p[0] for p in th], [p[1] for p in th]
    stx, sty = tx[0] + tx[1] + tx[2] + tx[3], ty[0] + ty[1] + ty[2] + ty[3]
    dm = [dot4(g.b1, vx), dot4(g.b2, vy), dot4(g.b2, vx) + dot4(g.b1, vy)]  # Dᵐ
    kd = [dot4(g.b1, ty), -dot4(g.b2, tx), dot4(g.b2, ty) - dot4(g.b1, tx)]  # κ̇
    g31 = dot4(g.b1, vz) + sty / 4  # γ̇31 = B1I v̂zI + (1/4) ΣI θ̂yI
    g23 = dot4(g.b2, vz) - stx / 4  # γ̇23 = B2I v̂zI − (1/4) ΣI θ̂xI
    unc = [dot4(g.tau, vx), dot4(g.tau, vy)]  # τI v̂αI, without the warping terms
    q = [unc[0] - g.zw * sty, unc[1] + g.zw * stx,  # q̇ᴹx = τI v̂xI − zw ΣI θ̂yI, q̇ᴹy = τI v̂yI + zw ΣI θ̂xI
         dot4(g.tau, tx), dot4(g.tau, ty), dot4(g.tau, vz)]  # q̇ᴮα = τI θ̂αI, q̇ᵂ = τI v̂zI
    return NS(vh=vh, th=th, dm=dm, kd=kd, g31=g31, g23=g23, unc=unc, q=q)


def material(ar, e, nu):
    """Plane-stress Hooke with engineering shear (material.md#elasticity), C33 = G."""
    e, nu = ar.num(e), ar.num(nu)
    fac = e / (1 - nu * nu)
    return NS(E=e, nu=nu, G=e / (2 * (1 + nu)), c11=fac, c12=fac * nu, c33=fac * (1 - nu) / 2)


def elastic_step(mat, sig, deps):
    """material.md#return-mapping steps 1 and 2 for a step that stays elastic:
    σ = σn + C Δε and Δε33 = −(ν/E)(Δσ11 + Δσ22)."""
    ds = [mat.c11 * deps[0] + mat.c12 * deps[1], mat.c12 * deps[0] + mat.c11 * deps[1], mat.c33 * deps[2]]
    return [sig[0] + ds[0], sig[1] + ds[1], sig[2] + ds[2]], -(mat.nu / mat.E) * (ds[0] + ds[1])


def resultants(t, zeta, wts, sig, s31, s23):
    """shell.md#through-thickness-integration: f̂ = (t/2) Σ wk σk, m̂ = −(t²/4) Σ wk ζk σk,
    f̂31 = t σ31, f̂23 = t σ23, with the thickness t."""
    n = len(zeta)
    f = [t / 2 * sum(wts[k] * sig[k][c] for k in range(n)) for c in range(3)]
    m = [-(t * t) / 4 * sum(wts[k] * zeta[k] * sig[k][c] for k in range(n)) for c in range(3)]
    return NS(f=f, m=m, f31=t * s31, f23=t * s23)


def element_forces(g, res, kappa):
    """shell.md#nodal-forces, in the element frame of g (the configuration x_{n+1})."""
    fl, ml = [], []
    for i in range(4):
        b1, b2 = g.b1[i], g.b2[i]
        fl.append([g.area * (b1 * res.f[0] + b2 * res.f[2]),  # f̂xI = A (B1I f̂11 + B2I f̂12)
                   g.area * (b2 * res.f[1] + b1 * res.f[2]),  # f̂yI = A (B2I f̂22 + B1I f̂12)
                   g.area * kappa * (b1 * res.f31 + b2 * res.f23)])  # f̂zI = A κ (B1I f̂31 + B2I f̂23)
        ml.append([g.area * (b2 * res.m[1] + b1 * res.m[2] - kappa * res.f23 / 4),  # m̂xI
                   -g.area * (b1 * res.m[0] + b2 * res.m[2] - kappa * res.f31 / 4),  # m̂yI
                   0 * g.area])  # m̂zI = 0
    return fl, ml


def hourglass_forces(g, q):
    """shell.md#hourglass-control, forces with τ and zw of g and q = (Qᴹx, Qᴹy, Qᴮx, Qᴮy, Qᵂ):
    f̂ += τI (Qᴹx, Qᴹy, Qᵂ), m̂xI += τI Qᴮx + zw Qᴹy, m̂yI += τI Qᴮy − zw Qᴹx."""
    fl = [[g.tau[i] * q[0], g.tau[i] * q[1], g.tau[i] * q[4]] for i in range(4)]
    ml = [[g.tau[i] * q[2] + g.zw * q[1], g.tau[i] * q[3] - g.zw * q[0], 0 * g.zw] for i in range(4)]
    return fl, ml


def hg_constants(area, bb, t, mat, prm, kappa):
    """shell.md#hourglass-control (BLT eqs. 4.7 and 4.8), the factors of Δt q̇:
    CM = rm E t A BB/8, CB = rb E t³ A BB/192, CW = rw κ G t³ BB/12."""
    return (prm.rm * mat.E * t * area * bb / 8,
            prm.rb * mat.E * t ** 3 * area * bb / 192,
            prm.rw * kappa * mat.G * t ** 3 * bb / 12)


def time_step(x, g, mat, rho, ar):
    """shell.md#time-step: Δte = Ls/c, Ls = A/max LI with the 3-D edge lengths of x,
    c = √(E/(ρ (1 − ν²)))."""
    lengths = [ar.sqrt(dot(e, e)) for e in edges(x)]
    lmax = max(lengths)
    c = ar.sqrt(mat.E / (rho * (1 - mat.nu * mat.nu)))
    return NS(lengths=lengths, lmax=lmax, ls=g.area / lmax, c=c, dte=g.area / lmax / c)


def params(ar, rm, rb, rw):
    return NS(rm=ar.num(rm), rb=ar.num(rb), rw=ar.num(rw))


def make_state(ar, t, zeta, sig_poly, s31, s23, q):
    """Element state; the in-plane stress at each point from polynomials in ζ (MPa)."""
    sig = [[ar.num(p[0]) + ar.num(p[1]) * z + ar.num(p[2]) * z * z for p in sig_poly] for z in zeta]
    return NS(t=ar.num(t), sig=sig, s31=ar.num(s31), s23=ar.num(s23), q=[ar.num(c) for c in q])


def element_step(ar, xn, xn1, v, w, dt, st, mat, prm, rho, rule):
    """One element through step 5 of explicit.md#central-differences, as shell.md specifies it:
    the rates at x_{n+1/2}, the layer update with ẑk from t_n, the thickness, the resultants
    with t_{n+1}, the hourglass resultants from the midpoint geometry and t_n, the forces at
    x_{n+1} and Δte at x_{n+1}. Every argument in the numbers of `ar`; v and w global."""
    kappa = ar.num(KAPPA)
    zeta, wts = rule
    xm = [[(xn[i][k] + xn1[i][k]) / 2 for k in range(3)] for i in range(4)]  # x_{n+1/2}
    gm = geometry(xm, ar)
    r = rates(gm, v, w)
    tn = st.t
    deps, sig, de33 = [], [], []
    for k in range(len(zeta)):
        zk = zeta[k] * tn / 2  # ẑk = ζk tn/2 (shell.md#through-thickness-integration)
        d = [dt * (r.dm[c] + zk * r.kd[c]) for c in range(3)]  # Δεk = Δt (Dᵐ + ẑk κ̇)
        s, d33 = elastic_step(mat, st.sig[k], d)
        deps.append(d)
        sig.append(s)
        de33.append(d33)
    de33m = sum(wts[k] * de33[k] for k in range(len(zeta))) / 2  # Δε33 = ½ Σk wk Δε33,k
    t1 = tn * ar.exp(de33m)  # tn+1 = tn exp(Δε33)
    s31 = st.s31 + mat.G * dt * r.g31  # σ31 += G Δt γ̇31
    s23 = st.s23 + mat.G * dt * r.g23  # σ23 += G Δt γ̇23
    res = resultants(t1, zeta, wts, sig, s31, s23)  # with t = tn+1
    consts = hg_constants(gm.area, gm.bb, tn, mat, prm, kappa)  # midpoint A, BB and t = tn
    per_mode = (consts[0], consts[0], consts[1], consts[1], consts[2])
    q1 = [st.q[i] + dt * per_mode[i] * r.q[i] for i in range(5)]  # Q += Δt C q̇
    dehg = dt * sum((st.q[i] + q1[i]) / 2 * r.q[i] for i in range(5))  # ΔEhg = Δt Σ Q̄ q̇
    g1 = geometry(xn1, ar)  # forces at xn+1
    fe, me = element_forces(g1, res, kappa)
    fh, mh = hourglass_forces(g1, q1)
    ft = [add(fe[i], fh[i]) for i in range(4)]
    mt = [add(me[i], mh[i]) for i in range(4)]
    fg = [to_global(g1.frame, ft[i]) for i in range(4)]  # fI = E f̂I
    mg = [to_global(g1.frame, mt[i]) for i in range(4)]  # mI = E m̂I
    ts = time_step(xn1, g1, mat, rho, ar)
    new = NS(t=t1, sig=sig, s31=s31, s23=s23, q=q1)
    return NS(xm=xm, gm=gm, r=r, zeta=zeta, wts=wts, deps=deps, sig=sig, de33=de33, de33m=de33m,
              t1=t1, s31=s31, s23=s23, res=res, consts=consts, q1=q1, dehg=dehg, g1=g1,
              fe=fe, me=me, fh=fh, mh=mh, ft=ft, mt=mt, fg=fg, mg=mg, ts=ts, state=new)


def internal_power(g, v, w, res, q, kappa):
    """The right-hand side of the internal-power identity of shell.md#nodal-forces and
    #hourglass-control: A [f̂·Dᵐ − m̂·κ̇ + κ (f̂31 γ̇31 + f̂23 γ̇23)] + Q·q̇, rates at g."""
    r = rates(g, v, w)
    p = g.area * (dot(res.f, r.dm) - dot(res.m, r.kd) + kappa * (res.f31 * r.g31 + res.f23 * r.g23))
    return p + sum(q[i] * r.q[i] for i in range(5))


# ---------------------------------------------------------------- second ways

def iso_gradients(xh, yh):
    """∂NI/∂x̂ and ∂NI/∂ŷ of the bilinear shape functions at the centre through the Jacobian of
    the isoparametric map, which shell.md#area-and-b says B1 and B2 are, and the area
    4 det J(0, 0) (det J is linear in ξ and η)."""
    xi, eta = (-1, 1, 1, -1), (-1, -1, 1, 1)
    a = sum(xi[i] * xh[i] for i in range(4)) / 4  # ∂x̂/∂ξ
    b = sum(eta[i] * xh[i] for i in range(4)) / 4  # ∂x̂/∂η
    c = sum(xi[i] * yh[i] for i in range(4)) / 4  # ∂ŷ/∂ξ
    d = sum(eta[i] * yh[i] for i in range(4)) / 4  # ∂ŷ/∂η
    det = a * d - b * c
    gx = [(d * xi[i] - c * eta[i]) / 4 / det for i in range(4)]  # J⁻ᵀ ∇ξ NI, first row
    gy = [(-b * xi[i] + a * eta[i]) / 4 / det for i in range(4)]
    return gx, gy, 4 * det


def tau_null(xh, yh):
    """τ as the vector orthogonal to (1, 1, 1, 1), x̂ and ŷ (a 4-D cross product), scaled so
    that τ·h = 4 = h·h (Flanagan and Belytschko 1981: τ is h minus its linear part)."""
    rows = ([1, 1, 1, 1], xh, yh)
    n = []
    for i in range(4):
        m = [[rows[r][j] for j in range(4) if j != i] for r in range(3)]
        n.append((-1) ** i * det3(m))
    s = dot4(n, H)
    return [4 * c / s for c in n]


def corner_jacobians(x, e3):
    """shell.md#element-validity: JI = ((x_{I+1} − xI) × (x_{I−1} − xI)) · ê3."""
    return [dot(cross(sub(x[(i + 1) % 4], x[i]), sub(x[(i - 1) % 4], x[i])), e3) for i in range(4)]


def affine_fit(x, u):
    """The affine field u(x) = u0 + G (x − x̄) through the values uI at the four nodes xI (global
    components, 50 digits), from the 4×4 systems [1, (xI − x̄)ᵀ] (u0k, Gk1, Gk2, Gk3)ᵀ = uIk,
    k = 1..3; G[k][l] = ∂uk/∂xl. The systems are regular when the nodes are not coplanar, that is
    when zw ≠ 0: on a warped element any four nodal values have exactly one affine interpolant."""
    xb = [(x[0][k] + x[1][k] + x[2][k] + x[3][k]) / 4 for k in range(3)]
    a = mp.matrix([[1] + sub(p, xb) for p in x])
    u0, grad = [], []
    for k in range(3):
        sol = mp.lu_solve(a, mp.matrix([u[i][k] for i in range(4)]))
        u0.append(sol[0])
        grad.append([sol[1], sol[2], sol[3]])
    return u0, grad


def gradient_rates(g, v0, gv, w0, gw):
    """The rates of shell.md#velocity-strains and #hourglass-control in closed form for the affine
    fields v = v0 + Gv (x − x̄) and ω = w0 + Gw (x − x̄) on the configuration g: from the exact
    gradients in the element frame, L̂ = Eᵀ Gv E and K̂ = Eᵀ Gw E (L̂[i][j] = ∂v̂i/∂x̂j, since
    xI − x̄ = E r̂I), and the centroid values Eᵀ v0 and Eᵀ w0 = (1/4) ΣI θ̂I. It rests on the
    properties shell.md states: ΣI BaI = 0, B1I x̂I = B2I ŷI = 1, B1I ŷI = B2I x̂I = 0, and with
    ẑI = zw hI (#corotational-frame) BaI ẑI = zw BaI hI = 0 (#area-and-b), so B1 and B2 take
    ∂/∂x̂ and ∂/∂ŷ exactly; ΣI τI = τI x̂I = τI ŷI = 0 and τI ẑI = zw τI hI = 4 zw
    (#hourglass-control, with BaI hI = 0 and hI hI = 4), so τ takes 4 zw ∂/∂ẑ."""
    lv = [[dot(g.frame[i], matvec(gv, g.frame[j])) for j in range(3)] for i in range(3)]  # L̂ = Eᵀ Gv E
    lw = [[dot(g.frame[i], matvec(gw, g.frame[j])) for j in range(3)] for i in range(3)]  # K̂ = Eᵀ Gw E
    tc = local(g.frame, w0)  # θ̂ at the centroid
    z4 = 4 * g.zw
    return NS(
        dm=[lv[0][0], lv[1][1], lv[0][1] + lv[1][0]],  # Dᵐ = (∂v̂x/∂x̂, ∂v̂y/∂ŷ, ∂v̂x/∂ŷ + ∂v̂y/∂x̂)
        kd=[lw[1][0], -lw[0][1], lw[1][1] - lw[0][0]],  # κ̇ = (∂θ̂y/∂x̂, −∂θ̂x/∂ŷ, ∂θ̂y/∂ŷ − ∂θ̂x/∂x̂)
        g31=lv[2][0] + tc[1], g23=lv[2][1] - tc[0],  # γ̇31 = ∂v̂z/∂x̂ + θ̂y, γ̇23 = ∂v̂z/∂ŷ − θ̂x
        # q̇ᴹ: 4 zw times the departure from the fibre kinematics of shell.md#velocity-strains,
        # ∂v̂x/∂ẑ = θ̂y and ∂v̂y/∂ẑ = −θ̂x; then q̇ᴮα = 4 zw ∂θ̂α/∂ẑ and q̇ᵂ = 4 zw ∂v̂z/∂ẑ
        q=[z4 * (lv[0][2] - tc[1]), z4 * (lv[1][2] + tc[0]), z4 * lw[0][2], z4 * lw[1][2], z4 * lv[2][2]],
        unc=[z4 * lv[0][2], z4 * lv[1][2]],  # without the warping terms: τI v̂αI = 4 zw ∂v̂α/∂ẑ
        lv=lv, tc=tc)


def rate_groups(r):
    return {"D^m": r.dm, "kappa_dot": r.kd, "gamma_dot": [r.g31, r.g23], "q_dot M": r.q[:2],
            "q_dot B": r.q[2:4], "q_dot W": r.q[4:], "q_dot M without (B.11)": r.unc}


def cayley(w):
    """R = (I − W/2)⁻¹ (I + W/2) (shell.md#which-configuration) in closed form,
    R = I + 4/(4 + |w|²) (W + W²/2): Rodrigues' formula with tan(θ/2) = |w|/2."""
    sw = skew(w)
    sw2 = matmul(sw, sw)
    c = 4 / (4 + dot(w, w))
    return [[(1 if i == j else 0) + c * (sw[i][j] + sw2[i][j] / 2) for j in range(3)] for i in range(3)]


def rotation_mp():
    """R of shell.md#reference-values: 0.7 rad about u = (1, 2, 3)/√14 by Rodrigues' formula,
    R = I + sin θ K + (1 − cos θ) K², K the skew matrix of u."""
    n = mp.sqrt(14)
    u = [mpf(c) / n for c in ROT_AXIS]
    k = skew(u)
    k2 = matmul(k, k)
    th = mpf(ROT_ANGLE)
    s, c = mp.sin(th), 1 - mp.cos(th)
    return [[(1 if i == j else 0) + s * k[i][j] + c * k2[i][j] for j in range(3)] for i in range(3)], k


# ---------------------------------------------------------------- Gauss-Legendre rules

def legendre(n, x):
    """P_n(x) and P_{n−1}(x) by Bonnet's recurrence (k + 1) P_{k+1} = (2k + 1) x P_k − k P_{k−1}
    (Press et al. 2007, §4.6, as gauleg uses it)."""
    p0, p1 = 1, x
    for k in range(1, n):
        p0, p1 = p1, ((2 * k + 1) * x * p1 - k * p0) / (k + 1)
    return p1, p0


def gauss_newton(n, cos, pi, tol):
    """Points (ascending) and weights by Newton's method on P_n from cos(π(i − 1/4)/(n + 1/2))
    (shell.md#through-thickness-integration; Press et al. 2007, §4.6), with
    P_n′ = n (x P_n − P_{n−1})/(x² − 1) and wk = 2/((1 − ζk²) P_n′(ζk)²)."""
    pts, wts = [], []
    for i in range(1, n + 1):
        x = cos(pi * (4 * i - 1) / (4 * n + 2))
        for _ in range(100):
            p, pm = legendre(n, x)
            dx = p / (n * (x * p - pm) / (x * x - 1))
            x = x - dx
            if abs(dx) <= tol:
                break
        else:
            raise RuntimeError(f"Newton did not converge for n = {n}")
        p, pm = legendre(n, x)
        dp = n * (x * p - pm) / (x * x - 1)
        pts.append(x)
        wts.append(2 / ((1 - x * x) * dp * dp))
    order = sorted(range(n), key=lambda k: pts[k])
    return [pts[k] for k in order], [wts[k] for k in order]


_RULES = {}


def rule(n, ar):
    """The NIP-point rule in the numbers of `ar` (50 digits, or f64 Newton as an implementation
    would compute it)."""
    key = (n, ar.name)
    if key not in _RULES:
        if ar is MP:  # for odd n, 0 is an exact root of P_n; Newton leaves about 1e-100
            z, w = gauss_newton(n, mp.cos, mp.pi, mpf("1e-45"))
            _RULES[key] = ([mpf(0) if abs(c) < mpf("1e-45") else c for c in z], w)
        elif ar is F64:
            _RULES[key] = gauss_newton(n, math.cos, math.pi, 1e-15)
        else:
            raise ValueError("no exact Gauss rule")
    return _RULES[key]


# ---------------------------------------------------------------- 1. reference element

def section_reference():
    print("\n1. Reference element (AC #1): shell.md#reference-values, exact rational arithmetic")
    x = [[Fraction(c) for c in p] for p in REF_NODES]
    g = geometry(x, QQ)
    print("  Nodes (mm): x1 = (0, 0, 0), x2 = (2, 0, 0.1), x3 = (2.2, 1.5, 0), x4 = (-0.1, 1.2, 0.1)")
    print(f"  e1 = {fracs(g.frame[0])}, e2 = {fracs(g.frame[1])}, e3 = {fracs(g.frame[2])} (exact)")
    print(f"  centroid = {vec(g.xbar)} mm")
    print(f"  x_hat = {vec(g.xh)} mm")
    print(f"  y_hat = {vec(g.yh)} mm")
    print(f"  z_hat = {vec(g.zh)} mm, so zw = {num(g.zw)} mm")
    print(f"  A = {num(g.area)} mm^2 (2A = |s3| = {num(g.s3)} mm^2)")
    print(f"  B1 = {vec(g.b1)} 1/mm = {fracs(g.b1)}")
    print(f"  B2 = {vec(g.b2)} 1/mm = {fracs(g.b2)}")
    print(f"  tau = {vec(g.tau)} = {fracs(g.tau)}")
    print(f"  BB = sum(B1^2 + B2^2) = {num(g.bb)} 1/mm^2 = {g.bb}")
    props = [sum(g.b1), sum(g.b2), dot4(g.b1, g.xh) - 1, dot4(g.b1, g.yh), dot4(g.b2, g.xh),
             dot4(g.b2, g.yh) - 1, dot4(g.b1, H), dot4(g.b2, H), dot4(g.tau, g.xh), dot4(g.tau, g.yh), sum(g.tau)]
    check(all(p == 0 for p in props), "AC #1: sum B = 0, B.x_hat, B.y_hat, B.h and tau's orthogonality hold exactly")
    check(all(g.zh[i] == g.zw * H[i] for i in range(4)), "AC #1: z_hat = zw h exactly")
    print("  check: sum_I B_aI = 0, B1.x_hat = 1, B1.y_hat = 0, B2.x_hat = 0, B2.y_hat = 1, B_a.h = 0,")
    print("         tau.x_hat = tau.y_hat = sum tau = 0 and z_hat = zw h: all exact")

    gx, gy, area_iso = iso_gradients(g.xh, g.yh)
    shoelace = sum(g.xh[i] * g.yh[(i + 1) % 4] - g.xh[(i + 1) % 4] * g.yh[i] for i in range(4)) / 2
    check(gx == g.b1 and gy == g.b2, "B1, B2 = the isoparametric derivatives at the centre, exactly")
    check(area_iso == g.area and shoelace == g.area, "A = 4 det J(0, 0) = the shoelace area, exactly")
    check(tau_null(g.xh, g.yh) == g.tau, "tau = the null vector of (1, x_hat, y_hat) scaled to tau.h = 4, exactly")
    print("  second way: B1, B2 equal J^-T grad N at the centre of the isoparametric map; A equals 4 det J(0, 0)")
    print("         and the shoelace area; tau equals the null vector of (1, x_hat, y_hat) scaled to tau.h = 4;")
    print("         all exact")

    l2 = [dot(e, e) for e in edges(x)]
    lengths = [mp.sqrt(M(q)) for q in l2]
    lmax = max(lengths)
    ls = M(g.area) / lmax
    lp = [mp.sqrt(M((g.xh[(i + 1) % 4] - g.xh[i]) ** 2 + (g.yh[(i + 1) % 4] - g.yh[i]) ** 2)) for i in range(4)]
    ls_proj = M(g.area) / max(lp)
    print(f"  3-D edge lengths L = sqrt{fracs(l2)} = {vec(lengths)} mm")
    print(f"  max L = {num(lmax)} mm, Ls = A/max L = {num(ls)} mm")
    print(f"  (edges projected onto the element plane: Ls = {num(ls_proj)} mm; shell.md: {SHELL_LS_PROJECTED})")
    check(abs(ls_proj - mpf(SHELL_LS_PROJECTED)) < mpf("5e-6"), "shell.md's projected Ls 1.24812 to its 6 digits")

    mat = material(QQ, E_REF, NU_REF)
    prm = params(QQ, R_REF, R_REF, R_REF)
    consts = {}
    for t in (Fraction(1), Fraction(4, 5)):
        consts[t] = hg_constants(g.area, g.bb, t, mat, prm, KAPPA)
        cm, cb, cw = consts[t]
        print(f"  t = {num(t, 3)} mm: CM = {num(cm)} N/mm, CB = {num(cb)} N mm, CW = {num(cw)} N/mm (exact rationals)")
    print(f"  (E = {E_REF} MPa, nu = 0.28, G = {num(mat.G)} MPa, kappa = 5/6, rm = rb = rw = 0.05)")

    mine = {"x_hat": g.xh, "y_hat": g.yh, "z_hat": g.zh, "A": [g.area], "B1": g.b1, "B2": g.b2,
            "tau": g.tau, "BB": [g.bb], "max L, Ls": [lmax, ls],
            "CM, CB, CW at t = 1": consts[Fraction(1)], "CM, CB, CW at t = 0.8": consts[Fraction(4, 5)]}
    worst = mpf(0)
    for key, printed in SHELL_TABLE.items():
        d = max(rel(a, mpf(b)) for a, b in zip(mine[key], printed))
        check(d <= PRINTED, f"shell.md's {key} within 1e-14")
        worst = max(worst, d)
    print(f"  shell.md's table agrees within {num(worst, 2)} relative (its values have 15 digits)")
    return g, lengths, ls


# ---------------------------------------------------------------- 2. rotated copy

def geo_groups(x, g, ar):
    lengths = [ar.sqrt(dot(e, e)) for e in edges(x)]
    return {"frame": g.frame[0] + g.frame[1] + g.frame[2], "x_hat": g.xh, "y_hat": g.yh, "z_hat": g.zh,
            "A": [g.area], "B1": g.b1, "B2": g.b2, "tau": g.tau, "Ls": [g.area / max(lengths)]}


def section_rotated(g_ref, ls_ref):
    print("\n2. Rotated copy (AC #2): x' = R x + (10, -5, 3), R = 0.7 rad about (1, 2, 3)/sqrt(14); 50 digits")
    rot, k = rotation_mp()
    rexp = mp.expm(mp.matrix(k) * mpf(ROT_ANGLE))
    check(max(abs(rot[i][j] - rexp[i, j]) for i in range(3) for j in range(3)) <= AGREE,
          "R by Rodrigues' formula = R by the matrix exponential")
    rtr = matmul(transpose(rot), rot)
    check(max(abs(rtr[i][j] - (1 if i == j else 0)) for i in range(3) for j in range(3)) <= AGREE
          and abs(det3(rot) - 1) <= AGREE, "R is a rotation")
    x = [[M(Fraction(c)) for c in p] for p in REF_NODES]
    shift = [M(c) for c in ROT_SHIFT]
    xr = [add(matvec(rot, p), shift) for p in x]
    gr = geometry(xr, MP)
    cols = [[rot[i][j] for i in range(3)] for j in range(3)]  # R E with E = I: the columns of R
    check(max(abs(gr.frame[j][i] - cols[j][i]) for i in range(3) for j in range(3)) <= AGREE,
          "AC #2: the frame from the rotated nodes = R E")
    for i in range(4):
        print(f"  x'{i + 1} = {vec(xr[i])} mm")
    for j in range(3):
        print(f"  e{j + 1}' = {vec(gr.frame[j])}")
    print("  second way: R by the matrix exponential of 0.7 K agrees with Rodrigues' formula within 1e-40, and")
    print("         the frame from the rotated nodes' diagonals equals R E within 1e-40")
    worst = max(rel(gr.frame[j][i], mpf(ROT_TABLE[j][i])) for i in range(3) for j in range(3))
    check(worst <= PRINTED, "shell.md's e1', e2', e3' within 1e-14")
    print(f"  shell.md's e1', e2', e3' agree within {num(worst, 2)} relative")

    exact = {"frame": cols[0] + cols[1] + cols[2], "x_hat": g_ref.xh, "y_hat": g_ref.yh, "z_hat": g_ref.zh,
             "A": [g_ref.area], "B1": g_ref.b1, "B2": g_ref.b2, "tau": g_ref.tau, "Ls": [ls_ref]}
    mine = geo_groups(xr, gr, MP)
    inv = max(rel(a, b) for key in exact for a, b in zip(mine[key], exact[key]))
    check(inv <= AGREE, "AC #2: x_hat, y_hat, z_hat, A, B, tau and Ls of the rotated copy = the unrotated values")
    print(f"  x_hat, y_hat, z_hat, A, B1, B2, tau and Ls equal the unrotated element's within {num(inv, 2)} relative")

    # How far f64 moves them: (a) correctly rounded inputs, f64 arithmetic; (b) the same inputs,
    # exact arithmetic (the rounding of the inputs alone); (c) R and R x + d computed in f64.
    xa = [[to_f64(c) for c in p] for p in xr]
    n14 = math.sqrt(14.0)
    uf = [1 / n14, 2 / n14, 3 / n14]
    kf = skew(uf)
    kf2 = matmul(kf, kf)
    sf, cf = math.sin(0.7), 1 - math.cos(0.7)
    rf = [[(1.0 if i == j else 0.0) + sf * kf[i][j] + cf * kf2[i][j] for j in range(3)] for i in range(3)]
    xc = [add(matvec(rf, [float(Fraction(c)) for c in p]), [10.0, -5.0, 3.0]) for p in REF_NODES]
    runs = {"(a) f64": geo_groups(xa, geometry(xa, F64), F64),
            "(b) inputs only": geo_groups([[M(c) for c in p] for p in xa], geometry([[M(c) for c in p] for p in xa], MP), MP),
            "(c) R in f64": geo_groups(xc, geometry(xc, F64), F64)}
    print("  f64: largest relative deviation from the exact values, per quantity:")
    print("    (a) nodes rounded to f64, f64 arithmetic; (b) the same nodes, exact arithmetic; (c) R and Rx + d in f64")
    print("    quantity   " + "".join(f"{name:>18}" for name in runs))
    worst_all = mpf(0)
    for key in exact:
        devs = [max(rel(a, b) for a, b in zip(run[key], exact[key])) for run in runs.values()]
        worst_all = max(worst_all, max(devs))
        print(f"    {key:<10} " + "".join(f"{float(d):>18.2e}" for d in devs))
    check(worst_all <= mpf("1e-13"), "AC #2's 1e-13 holds for f64 inputs and f64 arithmetic")
    print(f"  AC #2's 1e-13: the largest is {float(worst_all):.2e}, in z_hat = +-0.05 mm, which comes from coordinates")
    print(f"  near 10 mm; the tolerance leaves a factor of {float(mpf('1e-13') / worst_all):.0f}")
    return rot, xr


# ---------------------------------------------------------------- 3. rigid motion

def section_rigid(g_ref):
    print("\n3. Rigid motion of the reference element (AC #3): omega_hat dt = (0.003, 0.01, 0.02),")
    print("   v0 dt = (0.5, -0.2, 0.1); exact rational arithmetic; the reference element is the midpoint configuration")
    x = [[Fraction(c) for c in p] for p in REF_NODES]
    om = [Fraction(3, 1000), Fraction(1, 100), Fraction(1, 50)]
    v0 = [Fraction(1, 2), Fraction(-1, 5), Fraction(1, 10)]
    du = [add(v0, cross(om, sub(x[i], g_ref.xbar))) for i in range(4)]  # Δu = v0Δt + ωΔt × (x − x̄)
    r = rates(g_ref, du, [om] * 4)  # with Δt = 1 the rates are the increments
    closed = [4 * g_ref.zw * om[1], -4 * g_ref.zw * om[0]]  # 4 zw (ω̂y, −ω̂x) Δt (shell.md#hourglass-control)
    print(f"  without the warping terms: tau.v_hat dt = {fracs(r.unc)} = ({num(r.unc[0])}, {num(r.unc[1])})")
    print(f"  closed form 4 zw (omega_y, -omega_x) dt = {fracs(closed)}")
    check(r.unc == closed == [Fraction(-1, 500), Fraction(3, 5000)], "AC #3: uncorrected rates = (-0.002, 0.0006) exactly")
    zero = r.q + r.dm + r.kd + [r.g31, r.g23]
    check(all(c == 0 for c in zero), "AC #3: with the warping terms every hourglass rate and strain increment is 0")
    print("  with the warping terms: q_dot dt = 0, D^m dt = 0, kappa_dot dt = 0, gamma_dot dt = 0, all exact")

    xf = [[float(c) for c in p] for p in x]
    gf = geometry(xf, F64)
    duf = [add([0.5, -0.2, 0.1], cross([0.003, 0.01, 0.02], sub(xf[i], gf.xbar))) for i in range(4)]
    rf = rates(gf, duf, [[0.003, 0.01, 0.02]] * 4)
    d_unc = max(abs(M(rf.unc[0]) + mpf("0.002")), abs(M(rf.unc[1]) - mpf("0.0006")))
    d_zero = maxabs(rf.q + rf.dm + rf.kd + [rf.g31, rf.g23])
    check(d_unc <= mpf("1e-15") and d_zero <= mpf("1e-14"), "AC #3's tolerances hold in f64")
    print(f"  f64: uncorrected rates within {float(d_unc):.1e} of (-0.002, 0.0006) (AC: 1e-15), the rest within")
    print(f"       {float(d_zero):.1e} of 0 (AC: 1e-14)")

    # With x_n = the reference element and x_{n+1} = x_n + du, the midpoint is not the reference
    # element and du is not a rigid motion of it: the test must not set the step up that way.
    xm = [[M(x[i][k]) + M(du[i][k]) / 2 for k in range(3)] for i in range(4)]
    rn = rates(geometry(xm, MP), [[M(c) for c in p] for p in du], [[M(c) for c in om]] * 4)
    print("  note: if x_n is the reference element and x_{n+1} = x_n + du instead, the midpoint is not the")
    print(f"       reference element: the uncorrected rates move by {float(max(abs(rn.unc[0] + mpf('0.002')), abs(rn.unc[1] - mpf('0.0006')))):.1e}"
          f" and the strain increments reach {float(maxabs(rn.dm + rn.kd)):.1e},")
    print("       because du is rigid about x, not about x + du/2. A test that wants the values above takes")
    print("       x_n = x - du/2 and x_{n+1} = x + du/2 (the Cayley construction), or calls the rates at x")


# ---------------------------------------------------------------- 4. Cayley rotations

def section_cayley():
    print("\n4. Rigid rotations by the Cayley transform (AC #4), on the reference element, dt = 1 s")
    x = [[Fraction(c) for c in p] for p in REF_NODES]
    shift = [Fraction(1, 2), Fraction(-1, 5), Fraction(1, 10)]
    for w in ([Fraction(3, 10), Fraction(-1, 5), Fraction(1, 2)], [Fraction(3, 1000), Fraction(1, 100), Fraction(1, 50)]):
        rot = cayley(w)
        sw = skew(w)  # its diagonal holds the int 0, and 0 / 2 would be the float 0.0
        half = [[(1 if i == j else 0) - Fraction(1, 2) * sw[i][j] for j in range(3)] for i in range(3)]
        plus = [[(1 if i == j else 0) + Fraction(1, 2) * sw[i][j] for j in range(3)] for i in range(3)]
        check(matmul(half, rot) == plus and matmul(transpose(rot), rot) == eye(),
              "the closed-form Cayley R satisfies (I - W/2) R = I + W/2 and R^T R = I exactly")
        xn1 = [add(matvec(rot, p), shift) for p in x]  # x_{n+1} = R x_n + d
        v = [sub(xn1[i], x[i]) for i in range(4)]  # v = (x_{n+1} − x_n)/Δt
        xm = [[M(x[i][k] + xn1[i][k]) / 2 for k in range(3)] for i in range(4)]
        r = rates(geometry(xm, MP), [[M(c) for c in p] for p in v], [[M(c) for c in w]] * 4)
        worst = maxabs(r.dm + r.kd + [r.g31, r.g23] + r.q)
        check(worst <= AGREE, "AC #4: Cayley rotation, every strain increment and hourglass rate 0 (50 digits)")
        xf = [[float(c) for c in p] for p in x]
        xf1 = [[float(c) for c in p] for p in xn1]
        vf = [sub(xf1[i], xf[i]) for i in range(4)]
        xmf = [[(xf[i][k] + xf1[i][k]) / 2 for k in range(3)] for i in range(4)]
        rf = rates(geometry(xmf, F64), vf, [[float(c) for c in w]] * 4)
        worst_f = maxabs(rf.dm + rf.kd + [rf.g31, rf.g23])
        check(worst_f <= mpf("1e-14"), "AC #4: Cayley rotation, strain increments within 1e-14 in f64")
        theta = 2 * mp.atan(mp.sqrt(M(dot(w, w))) / 2)
        print(f"  w = {fracs(w)}, a rotation by {num(theta, 12)} rad: x_(n+1) = R x_n + (0.5, -0.2, 0.1),")
        print("    v = (x_(n+1) - x_n)/dt and omega = w/dt; strain increments and hourglass rates"
              f" {float(worst):.1e} (50 digits);")
        print(f"    in f64, strain increments <= {float(worst_f):.1e} (AC: 1e-14)")

    dth = 2 * mp.pi / 1000
    c = 2 * mp.tan(dth / 2)  # |w| for which one Cayley step turns by 2π/1000
    n14 = mp.sqrt(14)
    wfull = [c * k / n14 for k in ROT_AXIS]
    rot = cayley(wfull)
    acc = eye()
    for _ in range(1000):
        acc = matmul(rot, acc)
    dev = max(abs(acc[i][j] - (1 if i == j else 0)) for i in range(3) for j in range(3))
    check(dev <= AGREE, "1000 Cayley steps with |w| = 2 tan(pi/1000) make one full turn")
    print(f"  Full turn in 1000 steps: |w| = 2 tan(pi/1000) = {num(c)} per step (dt = 1); R^1000 = I within {float(dev):.0e}")

    # Rates taken at x_{n+1} instead of the midpoint, rotation about the normal e3 = (0, 0, 1)
    rot = cayley([0, 0, c])
    xm0 = [[M(q) for q in p] for p in x]
    xn1 = [matvec(rot, p) for p in xm0]
    v = [sub(xn1[i], xm0[i]) for i in range(4)]  # v = (x_{n+1} − x_n)/Δt
    # (I − W/2) R = I + W/2 gives (R − I) x_n = W (x_n + x_{n+1})/2: these are shell.md's velocities
    # W x_{n+1/2}/Δt of #which-configuration
    d_vel = max(abs(c1 - c2) for i in range(4)
                for c1, c2 in zip(v[i], matvec(skew([0, 0, c]), [(xm0[i][k] + xn1[i][k]) / 2 for k in range(3)])))
    check(d_vel <= AGREE, "the Cayley step: x_(n+1) - x_n = W x_(n+1/2)")
    r_end = rates(geometry(xn1, MP), v, [[0, 0, c]] * 4)
    err = 1 - mp.cos(dth)  # the symmetric part of W (I + Rᵀ)/2 in the plane: tan(θ/2) sin θ = 1 − cos θ
    check(max(abs(r_end.dm[0] - err), abs(r_end.dm[1] - err), abs(r_end.dm[2])) <= AGREE,
          "rates at x_{n+1}: the strain error per step is 1 - cos(dtheta) in both normal components")
    print("  Rates taken at x_(n+1) instead, for one step of 2 pi/1000 about the normal, x_(n+1) = R x_n and")
    print(f"    v = (x_(n+1) - x_n)/dt, which equals W x_(n+1/2)/dt for the Cayley R (within {float(d_vel):.0e}):")
    print(f"    D^m dt = ({num(r_end.dm[0], 12)}, {num(r_end.dm[1], 12)}, {float(r_end.dm[2]):.0e}) per step"
          f" = 1 - cos(dtheta) = {num(err, 12)};")
    print(f"    dtheta^2/2 = {num(dth ** 2 / 2, 12)} (AC #4: about 2e-5)")

    # Plausibility: the prestressed element through the full turn in f64, elastic, NIP 5, with the
    # velocities of shell.md#which-configuration, vI = W xI,n+1/2 / Δt and ωI = w/Δt; then, for
    # comparison, with vI = (xI,n+1 − xI,n)/Δt, which carry the rounding of the f64 product R x_n
    # into the rates at every step
    wf = [to_f64(q) for q in wfull]
    rf = cayley(wf)
    wsk = skew(wf)
    mat = material(F64, E_REF, NU_REF)
    prm = params(F64, R_REF, R_REF, R_REF)
    rl = rule(5, F64)

    def full_turn(midpoint_velocities):
        xf = [[float(Fraction(q)) for q in p] for p in REF_NODES]
        x0 = [p[:] for p in xf]
        st = st0 = make_state(F64, 1, rl[0], SC_SIG, SC_S31, SC_S23, (0, 0, 0, 0, 0))
        for _ in range(1000):
            xn1 = [matvec(rf, p) for p in xf]  # x_{n+1} = R x_n in f64
            xm = [[(xf[i][k] + xn1[i][k]) / 2 for k in range(3)] for i in range(4)]
            if midpoint_velocities:
                v = [matvec(wsk, p) for p in xm]  # vI = W xI,n+1/2 / Δt (shell.md#which-configuration)
            else:
                v = [sub(xn1[i], xf[i]) for i in range(4)]  # vI = (xI,n+1 − xI,n)/Δt
            out = element_step(F64, xf, xn1, v, [wf] * 4, 1.0, st, mat, prm, to_f64(RHO), rl)
            st, xf = out.state, xn1
        drift_s = max(nrel(st.sig[k], st0.sig[k]) for k in range(5))
        drift_t = max(rel(st.t, st0.t), rel(st.s31, st0.s31), rel(st.s23, st0.s23))
        back = max(abs(xf[i][k] - x0[i][k]) for i in range(4) for k in range(3))
        return drift_s, drift_t, maxabs(st.q), back

    drift_s, drift_t, q_max, back = full_turn(True)
    check(drift_s <= mpf("1e-9") and drift_t <= mpf("1e-9"), "AC #4: 1000-step turn keeps stresses and thickness within 1e-9 (f64)")
    alt_s, alt_t, alt_q, _ = full_turn(False)
    check(alt_s > 10 * drift_s and alt_t > 10 * drift_t,
          "AC #4: position differences as velocities drift more than 10 times as much as W x_(n+1/2)")
    print("  Plausibility, f64: the reference element prestressed with section 11's stresses, NIP 5, through the")
    print("    full turn about (1, 2, 3)/sqrt(14) with x_(n+1) = R x_n, v_I = W x_I,n+1/2 / dt and omega_I = w/dt")
    print(f"    (shell.md, Which configuration): stresses drift {float(drift_s):.1e} normwise, t, sigma31, sigma23")
    print(f"    {float(drift_t):.1e}, |Q| <= {float(q_max):.1e}, and the nodes return within {back:.1e} mm (AC: 1e-9).")
    print("    With v_I = (x_I,n+1 - x_I,n)/dt instead, which carry the rounding of the f64 product R x_n into the")
    print(f"    rates at every step, the stresses drift {float(alt_s):.1e}, t, sigma31, sigma23 {float(alt_t):.1e}"
          f" and |Q| <= {float(alt_q):.1e},")
    print("    more than 10 times as much")


# ---------------------------------------------------------------- 5. identities

def section_identities(rot):
    print("\n5. Hourglass equilibrium and the power identities (AC #5, #6), exact rational arithmetic")
    x = [[Fraction(c) for c in p] for p in REF_NODES]
    g = geometry(x, QQ)
    rnd = random.Random(1)

    def rq():
        return Fraction(rnd.randint(-10**6, 10**6), 10**4)

    for _ in range(5):
        q = [rq() for _ in range(5)]
        fh, mh = hourglass_forces(g, q)
        net_f = [sum(fh[i][k] for i in range(4)) for k in range(3)]
        rr = [sub(x[i], g.xbar) for i in range(4)]  # the frame is the identity: r̂ = x − x̄
        net_m = [sum(cross(rr[i], fh[i])[k] + mh[i][k] for i in range(4)) for k in range(3)]
        net_m0 = [sum(cross(rr[i], fh[i])[k] + [g.tau[i] * q[2], g.tau[i] * q[3], 0][k] for i in range(4)) for k in range(3)]
        check(net_f == [0, 0, 0] and net_m == [0, 0, 0], "AC #5: hourglass forces: net force and moment exactly 0")
        check(net_m0 == [-4 * g.zw * q[1], 4 * g.zw * q[0], 0],
              "without the conjugate moments the net moment is (-4 zw QMy, 4 zw QMx, 0) (shell.md)")
        v = [[rq() for _ in range(3)] for _ in range(4)]
        w = [[rq() for _ in range(3)] for _ in range(4)]
        lhs = sum(dot(fh[i], v[i]) + dot(mh[i], w[i]) for i in range(4))
        check(lhs == dot4(q[:4], rates(g, v, w).q[:4]) + q[4] * rates(g, v, w).q[4],
              "AC #5: sum (f.v + m.theta) = Q.q_dot exactly")
        res = NS(f=[rq() for _ in range(3)], m=[rq() for _ in range(3)], f31=rq(), f23=rq())
        fe, me = element_forces(g, res, KAPPA)
        lhs = sum(dot(fe[i], v[i]) + dot(me[i], w[i]) for i in range(4))
        check(lhs == internal_power(g, v, w, res, [0] * 5, KAPPA), "AC #6: the internal-power identity exactly")
    print("  5 random sets of resultants Q and velocities (random.Random(1), rationals):")
    print("    hourglass forces: net force and net moment about the centroid exactly 0; without the moments")
    print("    zw QMy and -zw QMx the net moment is exactly (-4 zw QMy, 4 zw QMx, 0), as shell.md says;")
    print("    sum (f_hat.v_hat + m_hat.theta_hat) = Q.q_dot exactly")
    print("  5 random sets of resultants f_hat, m_hat, f31, f23 and velocities:")
    print("    sum (f_hat.v_hat + m_hat.theta_hat) = A [f_hat.D^m - m_hat.kappa_dot + kappa (f31 g31 + f23 g23)] exactly")

    xr = [add(matvec(rot, [M(Fraction(c)) for c in p]), [M(c) for c in ROT_SHIFT]) for p in REF_NODES]
    gr = geometry(xr, MP)
    worst = mpf(0)
    for _ in range(5):
        q = [M(rq()) for _ in range(5)]
        res = NS(f=[M(rq()) for _ in range(3)], m=[M(rq()) for _ in range(3)], f31=M(rq()), f23=M(rq()))
        v = [[M(rq()) for _ in range(3)] for _ in range(4)]
        w = [[M(rq()) for _ in range(3)] for _ in range(4)]
        fe, me = element_forces(gr, res, M(KAPPA))
        fh, mh = hourglass_forces(gr, q)
        lhs = sum(dot(to_global(gr.frame, add(fe[i], fh[i])), v[i]) + dot(to_global(gr.frame, add(me[i], mh[i])), w[i])
                  for i in range(4))
        worst = max(worst, rel(lhs, internal_power(gr, v, w, res, q, M(KAPPA))))
    check(worst <= AGREE, "AC #5, #6: both identities on the rotated copy, in global components (50 digits)")
    print(f"  The same on the rotated copy, forces and velocities in global axes: agree within {float(worst):.0e} relative")


# ---------------------------------------------------------------- 6. Gauss-Legendre

def section_gauss():
    print("\n6. Gauss-Legendre points and weights (AC #7): Newton's method on P_n to 50 digits")
    print("   n  |table - Newton| (zeta, w)   |numpy - Newton|   |f64 Newton - Newton|   |sum w_f64 - 2|")
    worst_f64 = 0.0
    for n in range(3, 10):
        z, w = rule(n, MP)
        tz, tw = GAUSS_TABLE[n]
        half = [k for k in range(n) if z[k] >= -mpf("1e-40")]
        dt_z = max(abs(z[k] - mpf(s)) for k, s in zip(half, tz))
        dt_w = max(abs(w[k] - mpf(s)) for k, s in zip(half, tw))
        check(dt_z <= GAUSS_PRINTED and dt_w <= GAUSS_PRINTED, f"shell.md's Gauss table, n = {n}, within 1e-21")
        sym = max(abs(z[k] + z[n - 1 - k]) + abs(w[k] - w[n - 1 - k]) for k in range(n))
        moments = max(abs(sum(w[k] * z[k] ** j for k in range(n)) - (mpf(2) / (j + 1) if j % 2 == 0 else 0))
                      for j in range(2 * n))
        check(sym <= AGREE and moments <= AGREE and abs(sum(w) - 2) <= AGREE,
              f"n = {n}: symmetric, sum w = 2, exact for degree 2n - 1")
        nz, nw = np.polynomial.legendre.leggauss(n)
        d_np = max(max(abs(M(float(nz[k])) - z[k]) for k in range(n)), max(abs(M(float(nw[k])) - w[k]) for k in range(n)))
        check(d_np <= mpf("1e-15"), f"numpy's leggauss, n = {n}, within 1e-15")
        fz, fw = rule(n, F64)
        d_f = max(max(abs(M(fz[k]) - z[k]) for k in range(n)), max(abs(M(fw[k]) - w[k]) for k in range(n)))
        s_f = abs(M(sum(fw)) - 2)
        check(d_f <= mpf("1e-15") and s_f <= mpf("1e-15"), f"AC #7 in f64, n = {n}: within 1e-15, sum w within 1e-15")
        worst_f64 = max(worst_f64, float(d_f))
        print(f"   {n}  {float(dt_z):9.1e} {float(dt_w):9.1e}   {float(d_np):16.1e}   {float(d_f):20.1e}   {float(s_f):14.1e}")
    print("  check: each rule is symmetric, sums to 2 and integrates zeta^j exactly for j <= 2n - 1 (50 digits);")
    print("         shell.md's 22-digit table, numpy's leggauss and Newton in f64 agree as listed")
    print(f"  AC #7's 1e-15: Newton in f64 lands within {worst_f64:.1e} of the exact points and weights")
    z5, w5 = rule(5, MP)
    print(f"  NIP 5 (used below): zeta = {vec(z5, 22)}")
    print(f"                      w    = {vec(w5, 22)}")


# ---------------------------------------------------------------- 7. patch tests

def patch_run(ar, load, s_scale, with_w=True, nip=5):
    """MacNeal and Harder's five-element patch, one step with Δt = 1 s from the unstressed
    state, t = 0.001, E = 1e6, ν = 0.25."""
    mat = material(ar, 10**6, Fraction(1, 4))
    prm = params(ar, R_REF, R_REF, R_REF)
    rl = rule(nip, ar)
    a = ar.num(s_scale) / 1000  # s·1e-3
    zero = ar.num(0)
    nodes = [[ar.num(Fraction(px)), ar.num(Fraction(py)), zero] for px, py in PATCH_XY]
    v, w = [], []
    for x, y, _ in nodes:
        if load == "membrane":  # u = s 1e-3 (x + y/2), v = s 1e-3 (y + x/2)
            v.append([a * (x + y / 2), a * (y + x / 2), zero])
            w.append([zero, zero, zero])
        else:  # w = s 1e-3 (x² + xy + y²)/2, θx = ∂w/∂y, θy = −∂w/∂x
            v.append([zero, zero, a * (x * x + x * y + y * y) / 2 if with_w else zero])
            w.append([a * (x / 2 + y), -a * (x + y / 2), zero])
    xn1 = [add(nodes[i], v[i]) for i in range(8)]  # Δt = 1
    out = []
    for el in PATCH_ELEMENTS:
        st = make_state(ar, Fraction(1, 1000), rl[0], ((0, 0, 0),) * 3, 0, 0, (0,) * 5)
        out.append(element_step(ar, [nodes[i] for i in el], [xn1[i] for i in el], [v[i] for i in el],
                                [w[i] for i in el], ar.num(1), st, mat, prm, ar.num(RHO), rl))
    return out


def patch_net_force(out):
    """The largest net force at an interior node, the largest element nodal force and the
    largest assembled nodal force (at the corners), all as Euclidean norms."""
    nodal = [[M(0)] * 3 for _ in range(8)]
    largest = mpf(0)
    for el, o in zip(PATCH_ELEMENTS, out):
        for j, node in enumerate(el):
            f = [M(c) for c in o.fg[j]]
            nodal[node] = add(nodal[node], f)
            largest = max(largest, mp.sqrt(dot(f, f)))
    net = max(mp.sqrt(dot(nodal[node], nodal[node])) for node in PATCH_INTERIOR)
    assembled = max(mp.sqrt(dot(nodal[node], nodal[node])) for node in range(4))
    return net, largest, assembled


def in_plane_global(frame, s):
    """The global xx, yy, xy components of the in-plane tensor (s11, s22, s12) of the frame."""
    e1, e2 = frame[0], frame[1]

    def comp(i, j):
        return s[0] * e1[i] * e1[j] + s[1] * e2[i] * e2[j] + s[2] * (e1[i] * e2[j] + e2[i] * e1[j])

    return [comp(0, 0), comp(1, 1), comp(0, 1)]


def section_patch():
    print("\n7. Patch tests (AC #8): MacNeal and Harder's distorted five-element patch, s = 1e-6, one step")
    print("   (elements (1,2,6,5), (2,3,7,6), (3,4,8,7), (4,1,5,8), (5,6,7,8) with nodes 1-4 at the corners")
    print("   (0,0), (0.24,0), (0.24,0.12), (0,0.12) and 5-8 interior; t = 0.001, E = 1e6, nu = 0.25)")
    s = Fraction(1, 10**6)
    nu = Fraction(1, 4)
    fac = Fraction(10**6) / (1 - nu * nu)
    sxx = fac * (1 + nu) * s / 1000  # plane stress: σxx = E/(1 − ν²) (εxx + ν εyy), εxx = εyy = s 1e-3
    sxy = Fraction(10**6) / (2 * (1 + nu)) * s / 1000  # σxy = G γxy, γxy = s 1e-3
    kap = -s / 1000  # κ̇ = (∂θy/∂x, −∂θx/∂y, ∂θy/∂y − ∂θx/∂x) = −s 1e-3 (1, 1, 1)
    t3 = Fraction(1, 1000) ** 3 / 12
    mxx = -t3 * fac * (1 + nu) * kap  # m̂ = −∫ ẑ σ dẑ = −(t³/12) C κ
    mxy = -t3 * Fraction(10**6) / (2 * (1 + nu)) * kap
    check(sxx == Fraction(4000, 3) * s and sxy == 400 * s, "AC #8: sigma_xx = (4000/3) s, sigma_xy = 400 s")
    check(mxx == Fraction(1, 9) * s / 10**6 and mxy == Fraction(1, 30) * s / 10**6, "AC #8: m_xx = (1/9)e-6 s, m_xy = (1/30)e-6 s")
    print(f"  Exact: sigma_xx = sigma_yy = (4000/3) s = {num(sxx)} MPa, sigma_xy = 400 s = {num(sxy)} MPa;")
    print(f"         m_xx = m_yy = (1/9)e-6 s = {num(mxx)} N mm/mm, m_xy = (1/30)e-6 s = {num(mxy)} N mm/mm")
    print("         (at s = 1 these are MacNeal and Harder's 1333, 400, 1.111e-7 and 0.3333e-7)")
    # The rates are taken at x_{n+1/2} = (I + H/2) x0, so the step's strain is the gradient of the
    # increment with respect to x_{n+1/2}: H (I + H/2)⁻¹ instead of H = ∂u/∂x0 (shell.md#which-configuration)
    a = M(s) / 1000
    hm = [[a, a / 2], [a / 2, a]]
    p = [[1 + hm[0][0] / 2, hm[0][1] / 2], [hm[1][0] / 2, 1 + hm[1][1] / 2]]
    det = p[0][0] * p[1][1] - p[0][1] * p[1][0]
    pinv = [[p[1][1] / det, -p[0][1] / det], [-p[1][0] / det, p[0][0] / det]]
    hp = [[hm[i][0] * pinv[0][j] + hm[i][1] * pinv[1][j] for j in range(2)] for i in range(2)]
    eps = [hp[0][0], hp[1][1], hp[0][1] + hp[1][0]]
    mat = material(MP, 10**6, Fraction(1, 4))
    sig_mid = [mat.c11 * eps[0] + mat.c12 * eps[1], mat.c12 * eps[0] + mat.c11 * eps[1], mat.c33 * eps[2]]
    for ar in (MP, F64):
        mem = patch_run(ar, "membrane", s)
        dev_s = max(rel(c, e) for o in mem for c, e in zip(in_plane_global(o.g1.frame, o.sig[0]), (sxx, sxx, sxy)))
        uniform = max(nrel(o.sig[k], o.sig[0]) for o in mem for k in range(len(o.sig)))
        net, largest, assembled = patch_net_force(mem)
        q_hg = max(maxabs(o.q1) for o in mem)
        bend = patch_run(ar, "bending", s)
        dev_m = max(rel(c, e) for o in bend for c, e in zip(in_plane_global(o.g1.frame, o.res.m), (mxx, mxx, mxy)))
        check(dev_s <= mpf("1e-6") and dev_m <= mpf("1e-6") and net / largest <= mpf("1e-9") and net / assembled <= mpf("1e-9"),
              f"AC #8 ({ar.name}): stresses and moments within 1e-6, interior forces below 1e-9")
        print(f"  {ar.name}: membrane stresses in global axes within {float(dev_s):.1e} relative of the exact values (all")
        print(f"    integration points equal within {float(uniform):.0e}); net force at the interior nodes {float(net / largest):.1e} of the")
        print(f"    largest element nodal force and {float(net / assembled):.1e} of the largest assembled one, at a corner (AC: 1e-9);")
        print(f"    hourglass resultants {float(q_hg):.0e}; bending moments in global axes within {float(dev_m):.1e} relative (AC: 1e-6)")
        if ar is MP:
            d_mid = max(nrel(in_plane_global(o.gm.frame, o.sig[0]), sig_mid) for o in mem)
            d_meas = max(rel(c, e) for c, e in zip(sig_mid, (sxx, sxx, sxy)))
            d_turn = max(nrel(in_plane_global(o.g1.frame, o.sig[0]), in_plane_global(o.gm.frame, o.sig[0])) for o in mem)
            net10, largest10, _ = patch_net_force(patch_run(MP, "membrane", 10 * s))
            check(d_mid <= AGREE, "AC #8: in the midpoint frame the stress is exactly C sym(H (I + H/2)^-1)")
            check(abs(net10 / largest10 / (net / largest) - 10) < mpf("1e-3"), "AC #8: the net interior force scales with s")
            print("    Where the deviations come from: in the midpoint frame the stress equals C sym(H (I + H/2)^-1)")
            print(f"    within {float(d_mid):.0e} in every element, which differs from C sym(H) by {float(d_meas):.1e} (the step's strain is")
            print(f"    taken at x_(n+1/2)); each element's frame then turns by its own angle to x_(n+1), {float(d_turn):.1e} in")
            print("    stress, and that is the net interior force. Both grow with s: at s = 1e-5 the net force is")
            print(f"    {float(net10 / largest10):.1e} of the largest element nodal force, past AC #8's 1e-9; s = 1e-6 leaves a factor of"
                  f" {float(mpf('1e-9') / (net / largest)):.1f}.")
    bend_rot = patch_run(MP, "bending", s, with_w=False)
    bend = patch_run(MP, "bending", s)
    same = max(nrel(a.res.m, b.res.m) for a, b in zip(bend, bend_rot))
    print(f"  The moments with the rotations only (no w) equal those with w within {float(same):.0e}: the test may")
    print("  prescribe either.")
    check(same <= mpf("1e-15"), "AC #8: the bending moments do not depend on whether w is prescribed")


# ---------------------------------------------------------------- 8. bending

def section_bending():
    print("\n8. Bending sign and integration (AC #9): kappa = (1e-3 1/mm, 0, 0) on a flat element, one step")
    print("   (the reference element flattened to z = 0, theta_I = (0, kappa x_I, 0), v = 0, t = 1 mm, E = 207000 MPa,")
    print("   nu = 0.28, elastic); closed form m11 = -E t^3 kappa / (12 (1 - nu^2)), m22 = nu m11")
    xs = [[Fraction(c) for c in p[:2]] + [Fraction(0)] for p in REF_NODES]
    kap = Fraction(1, 1000)
    m11 = -E_REF * kap / (12 * (1 - NU_REF ** 2))
    print(f"  closed form: m11 = {num(m11)} N mm/mm, m22 = {num(NU_REF * m11)} N mm/mm")
    worst_mp, worst_f = mpf(0), mpf(0)
    for n in range(3, 10):
        for ar in (MP, F64):
            mat = material(ar, E_REF, NU_REF)
            x = [[ar.num(c) for c in p] for p in xs]
            w = [[ar.num(0), ar.num(kap) * x[i][0], ar.num(0)] for i in range(4)]
            v = [[ar.num(0)] * 3 for _ in range(4)]
            st = make_state(ar, 1, rule(n, ar)[0], ((0, 0, 0),) * 3, 0, 0, (0,) * 5)
            o = element_step(ar, x, x, v, w, ar.num(1), st, mat, params(ar, R_REF, R_REF, R_REF), ar.num(RHO), rule(n, ar))
            d = max(rel(o.res.m[0], m11), rel(o.res.m[1], NU_REF * m11), abs(M(o.res.m[2])) / abs(M(m11)), rel(o.t1, 1))
            if ar is MP:
                worst_mp = max(worst_mp, d)
            else:
                worst_f = max(worst_f, d)
    check(worst_mp <= AGREE, "AC #9: m11, m22 = the closed form for NIP 3 to 9 (50 digits)")
    check(worst_f <= mpf("1e-12"), "AC #9: m11, m22 within 1e-12 for NIP 3 to 9 in f64")
    print(f"  NIP 3 to 9: the step gives the closed form within {float(worst_mp):.0e} (50 digits), m12 = 0 and t_(n+1) = t_n;")
    print(f"    in f64 with f64 Newton points within {float(worst_f):.1e} (AC: 1e-12). Sign: m11 < 0 for kappa > 0")


# ---------------------------------------------------------------- 9. mass and time step

def section_mass(g_ref, lengths):
    print("\n9. Mass, rotary inertia and time step (AC #11): rho = 7.85e-9 t/mm^3, t0 = 1 mm")
    t0 = Fraction(1)
    me = RHO * t0 * g_ref.area  # me = ρ t0 A0 (shell.md#mass-and-rotary-inertia)
    alpha = max(t0 ** 2 / 12, g_ref.area / 8)  # αe = max(t0²/12, A0/8)
    ie = alpha * me  # Ie = αe me
    mat = material(MP, E_REF, NU_REF)
    c = mp.sqrt(mat.E / (M(RHO) * (1 - mat.nu ** 2)))  # c = √(E/(ρ (1 − ν²))) (shell.md#time-step)
    c2 = mp.sqrt(2 * mat.G / (M(RHO) * (1 - mat.nu)))  # second way: E/(1 − ν²) = 2G/(1 − ν)
    ls = M(g_ref.area) / max(lengths)
    dte = ls / c
    check(rel(c, c2) <= AGREE, "c from E/(rho (1 - nu^2)) = c from 2G/(rho (1 - nu))")
    vals = {"me": me, "alpha": alpha, "Ie": ie, "c": c, "dte": dte}
    for key, printed in TASK_MASS.items():
        check(rel(vals[key], mpf(printed)) <= PRINTED, f"AC #11's {key} within 1e-14")
    check(me == Fraction("2.272575e-8") and alpha == Fraction("0.361875") and ie == Fraction("8.22388078125e-9"),
          "AC #11: me, alpha_e and Ie exactly")
    print(f"  me = rho t0 A0 = {num(me)} t (exact), per node {num(me / 4)} t")
    print(f"  alpha_e = max(t0^2/12, A0/8) = max({num(t0 ** 2 / 12, 10)}, {num(g_ref.area / 8)}) = {num(alpha)} mm^2 (exact)")
    print(f"  Ie = alpha_e me = {num(ie)} t mm^2 (exact), per node {num(ie / 4)} t mm^2")
    print(f"  c = {num(c, 20)} mm/s (second way: sqrt(2G/(rho (1 - nu))), within 1e-40)")
    print(f"  dt_e = Ls/c = {num(dte, 20)} s")
    print(f"  The task's me, alpha_e, Ie, c and dt_e agree within {float(max(rel(vals[k], mpf(v)) for k, v in TASK_MASS.items())):.1e} relative")
    bound = M(KAPPA) * (1 - mat.nu) * ls ** 2 / 8
    check(M(alpha) >= bound, "alpha_e >= kappa (1 - nu) Ls^2 / 8 (shell.md: the rotation mode stays below 2c/Ls)")
    print(f"  shell.md's bound alpha >= kappa (1 - nu) Ls^2/8 = {num(bound, 10)} mm^2 holds")

    print("  Square element of side a = 2.5 mm (exact; centred at the origin and at (a/2, a/2)):")
    a = Fraction(5, 2)
    matq = material(QQ, E_REF, NU_REF)
    prm = params(QQ, R_REF, R_REF, R_REF)
    k = Fraction(1, 100)
    for cx, cy in ((0, 0), (a / 2, a / 2)):
        xs = [[cx - a / 2, cy - a / 2, Fraction(0)], [cx + a / 2, cy - a / 2, Fraction(0)],
              [cx + a / 2, cy + a / 2, Fraction(0)], [cx - a / 2, cy + a / 2, Fraction(0)]]
        g = geometry(xs, QQ)
        ls_sq = g.area / max(_q_sqrt(dot(e, e)) for e in edges(xs))
        check(g.area * g.bb == 2 and g.tau == list(H) and ls_sq == a, "AC #11: square, A BB = 2, tau = h, Ls = a")
        for t in (Fraction(1), Fraction(4, 5)):
            cm, cb, cw = hg_constants(g.area, g.bb, t, matq, prm, KAPPA)
            check(cm == R_REF * E_REF * t / 4 and cb == R_REF * E_REF * t ** 3 / 96
                  and cw == R_REF * KAPPA * matq.G * t ** 3 / (6 * a * a), "AC #11: square, CM, CB, CW closed forms")
        v = [[0, 0, k * p[0] * p[1]] for p in xs]  # w = k x y as a velocity
        w = [[k * p[0], -k * p[1], 0] for p in xs]  # θx = ∂w/∂y = k x, θy = −∂w/∂x = −k y
        r = rates(g, v, w)
        check(r.q[4] == k * a * a and r.kd == [0, 0, -2 * k] and r.g31 == 0 and r.g23 == 0,
              "AC #11: twist w = k x y on the square: q_W = k a^2, kappa_dot = (0, 0, -2k), no transverse shear")
        # shell.md#hourglass-control: the w-mode's stiffness against the bending stiffness in twist,
        # CW q̇ᵂ² / (A (t³/12) G κ̇12²) at t = 1 mm, is rw κ/2 whatever a
        share = hg_constants(g.area, g.bb, 1, matq, prm, KAPPA)[2] * r.q[4] ** 2 / (g.area * matq.c33 * r.kd[2] ** 2 / 12)
        check(share == R_REF * KAPPA / 2, "shell.md: the w-mode adds rw kappa/2 to the twist stiffness")
    print(f"    A BB = 2, tau = h, Ls = a, and for t = 1 and 0.8 mm CM = rm E t/4, CB = rb E t^3/96 and")
    print("    CW = rw kappa G t^3/(6 a^2) exactly; e.g. at t = 1 mm: "
          f"CM = {num(R_REF * E_REF / 4)} N/mm, CB = {num(R_REF * E_REF / 96)} N mm, CW = {num(R_REF * KAPPA * matq.G / (6 * a * a))} N/mm")
    print(f"    twist w = k x y, k = 0.01 1/(mm s), with theta = (k x, -k y): q_W = k a^2 = {num(k * a * a)} mm/s exactly,")
    print("    kappa_dot = (0, 0, -2k) and gamma_dot = 0 at the centre; the w-mode's share of the twist stiffness,")
    print(f"    CW q_W^2 / (A (t^3/12) G kappa12^2), is rw kappa/2 = {num(R_REF * KAPPA / 2, 6)} exactly (shell.md: 2.1 %)")
    print(f"    dt_e = a/c = {num(M(a) / c, 20)} s")


# ---------------------------------------------------------------- 10. validity

def section_validity(g_ref):
    print("\n10. Element validity (AC #12): corner Jacobians J_I = ((x_(I+1) - x_I) x (x_(I-1) - x_I)) . e3, exact")
    x = [[Fraction(c) for c in p] for p in REF_NODES]
    jac = corner_jacobians(x, g_ref.frame[2])
    check(jac == [Fraction(12, 5), 3, Fraction(339, 100), Fraction(279, 100)] and sum(jac) == 4 * g_ref.area,
          "AC #12: reference element J = (2.4, 3, 3.39, 2.79), sum = 4A")
    print(f"  reference element: J = {vec(jac, 6)} mm^2, all > 0; sum = 4A = {num(4 * g_ref.area, 6)} (the check)")
    sq = [[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0]]
    for label, x3 in (("inverted (x3 moved to (-0.5, -0.5, 0))", [Fraction(-1, 2), Fraction(-1, 2), 0]),
                      ("non-convex (x3 moved to (0.4, 0.4, 0))", [Fraction(2, 5), Fraction(2, 5), 0])):
        xs = [[Fraction(c) for c in p] for p in sq]
        xs[2] = [Fraction(c) for c in x3]
        g = geometry(xs, QQ)
        jac = corner_jacobians(xs, g.frame[2])
        check(min(jac) <= 0 and g.area > 0 and sum(jac) == 4 * g.area, f"AC #12: the {label} unit square fails")
        print(f"  unit square, {label}: A = {num(g.area, 4)} > 0, e3 = {fracs(g.frame[2])}, J = {vec(jac, 4)}: fails")


# ---------------------------------------------------------------- 11. the full step

def scenario_inputs(rot):
    x = [[M(Fraction(c)) for c in p] for p in REF_NODES]
    xr = [add(matvec(rot, p), [M(c) for c in ROT_SHIFT]) for p in x]
    xn = [[to_f64(c) for c in p] for p in xr]
    xn1 = [[xn[i][k] + SC_DT * SC_V[i][k] for k in range(3)] for i in range(4)]  # f64, as a test computes it
    return xr, xn, xn1


def scenario_run(ar, xn, xn1, v, w, nip=SC_NIP):
    mat = material(ar, E_REF, NU_REF)
    prm = params(ar, *SC_R)
    rl = rule(nip, ar)
    st = make_state(ar, Fraction(SC_T), rl[0], SC_SIG, SC_S31, SC_S23, SC_Q)

    def conv(p):
        return [ar.num(c) for c in p]

    return element_step(ar, [conv(p) for p in xn], [conv(p) for p in xn1], [conv(p) for p in v],
                        [conv(p) for p in w], ar.num(SC_DT), st, mat, prm, ar.num(RHO), rl)


def scenario_groups(o):
    g = {"D^m": o.r.dm, "kappa_dot": o.r.kd, "gamma_dot": [o.r.g31, o.r.g23], "q_dot": o.r.q}
    for k, s in enumerate(o.sig):
        g[f"sigma, point {k + 1}"] = s
    g["d_eps33_k"] = o.de33
    g["t_(n+1)"] = [o.t1]
    g["sigma31, sigma23"] = [o.s31, o.s23]
    g["f_hat"] = o.res.f
    g["m_hat"] = o.res.m
    g["f31, f23"] = [o.res.f31, o.res.f23]
    g["CM, CB, CW"] = list(o.consts)
    g["Q_(n+1)"] = o.q1
    g["dE_hg"] = [o.dehg]
    for i in range(4):
        g[f"f_hat stress, node {i + 1}"] = o.fe[i]
        g[f"m_hat stress, node {i + 1}"] = o.me[i][:2]
        g[f"f_hat hourglass, node {i + 1}"] = o.fh[i]
        g[f"m_hat hourglass, node {i + 1}"] = o.mh[i][:2]
        g[f"f global, node {i + 1}"] = o.fg[i]
        g[f"m global, node {i + 1}"] = o.mg[i]
    g["dt_e"] = [o.ts.dte]
    return g


def compare(ref, other):
    """The largest normwise and componentwise relative deviations over the groups, with names."""
    nw, cw = (mpf(0), ""), (mpf(0), "")
    for key in ref:
        d = nrel(other[key], ref[key])
        if d > nw[0]:
            nw = (d, key)
        for a, b in zip(other[key], ref[key]):
            d = rel(a, b)
            if d > cw[0]:
                cw = (d, key)
    return nw, cw


def print_scenario(o, xn, xn1):
    gm, r, g1 = o.gm, o.r, o.g1
    dt = M(SC_DT)
    print("  Inputs (global axes; units mm, s, MPa):")
    for i in range(4):
        print(f"    x_n,{i + 1} = ({', '.join(repr(c) for c in xn[i])})")
    for i in range(4):
        print(f"    x_(n+1),{i + 1} = ({', '.join(repr(c) for c in xn1[i])})   [= x_n + dt v in f64]")
    print(f"    v (mm/s) = {', '.join(str(p) for p in SC_V)}")
    print(f"    omega (rad/s) = {', '.join(str(p) for p in SC_W)}")
    print(f"    dt = {SC_DT!r} s; t_n = {SC_T} mm; NIP = {SC_NIP}; E = 207000 MPa, nu = 0.28, elastic (flat table 1e6 MPa);")
    print("    rho = 7.85e-9 t/mm^3; rm, rb, rw = 0.05, 0.04, 0.03; kappa = 5/6")
    print("    sigma_n at each point = (120 + 60 zeta, -40 + 35 zeta, 25 - 30 zeta + 20 zeta^2) MPa, eps_p = 0;")
    print(f"    sigma31_n = {SC_S31} MPa, sigma23_n = {SC_S23} MPa; Q_n = {SC_Q} (N, N, N mm, N mm, N)")
    print("  Midpoint configuration x_(n+1/2) = (x_n + x_(n+1))/2: frame, B, tau and zw for the rates; A, BB for C")
    for j in range(3):
        print(f"    e{j + 1} = {vec(gm.frame[j])}")
    print(f"    x_hat = {vec(gm.xh)} mm")
    print(f"    y_hat = {vec(gm.yh)} mm")
    print(f"    zw = {num(gm.zw)} mm, A = {num(gm.area)} mm^2, BB = {num(gm.bb)} 1/mm^2")
    print(f"    B1 = {vec(gm.b1)} 1/mm")
    print(f"    B2 = {vec(gm.b2)} 1/mm")
    print(f"    tau = {vec(gm.tau)}")
    for i in range(4):
        print(f"    node {i + 1}: v_hat = {vec(r.vh[i])} mm/s, theta_hat = {vec(r.th[i])} rad/s")
    print("  Rates at the centre (shell.md#velocity-strains, engineering shear in the third component):")
    print(f"    D^m        = {vec(r.dm)} 1/s")
    print(f"    kappa_dot  = {vec(r.kd)} 1/(mm s)")
    print(f"    gamma31_dot = {num(r.g31)} 1/s, gamma23_dot = {num(r.g23)} 1/s")
    print(f"    increments: dt D^m = {vec([dt * c for c in r.dm])}")
    print(f"                dt kappa_dot = {vec([dt * c for c in r.kd])} 1/mm")
    print(f"                dt gamma_dot = ({num(dt * r.g31)}, {num(dt * r.g23)})")
    print(f"  Hourglass rates (qMx, qMy, qW in mm/s; qBx, qBy in rad/s): qMx, qMy, qBx, qBy, qW =")
    print(f"    {vec(r.q)}")
    print(f"    without the (B.11) warping terms: tau.v_hat_x = {num(r.unc[0])}, tau.v_hat_y = {num(r.unc[1])}")
    print("  Integration points (zeta ascending, z_hat_k = zeta_k t_n/2): d_eps_k, sigma_(n+1),k (MPa), d_eps33_k")
    for k in range(len(o.sig)):
        print(f"    {k + 1}: zeta = {num(o.zeta[k])}, w = {num(o.wts[k])}")
        print(f"       d_eps = {vec(o.deps[k])}")
        print(f"       sigma = {vec(o.sig[k])}, d_eps33 = {num(o.de33[k])}")
    print(f"  d_eps33 = {num(o.de33m)}; t_(n+1) = {num(o.t1)} mm")
    print(f"  sigma31 = {num(o.s31)} MPa, sigma23 = {num(o.s23)} MPa (n+1)")
    print("  Resultants at n+1 (with t_(n+1)):")
    print(f"    f_hat = {vec(o.res.f)} N/mm")
    print(f"    m_hat = {vec(o.res.m)} N mm/mm")
    print(f"    f31 = {num(o.res.f31)} N/mm, f23 = {num(o.res.f23)} N/mm")
    print(f"  Hourglass constants (midpoint A, BB; t_n): CM = {num(o.consts[0])} N/mm, CB = {num(o.consts[1])} N mm,")
    print(f"    CW = {num(o.consts[2])} N/mm")
    print(f"  Q_(n+1) = {vec(o.q1)}")
    print(f"  dE_hg = dt sum Q_bar q_dot = {num(o.dehg)} N mm")
    print("  Configuration x_(n+1): frame, A, B, tau and zw for the forces")
    for j in range(3):
        print(f"    e{j + 1} = {vec(g1.frame[j])}")
    print(f"    zw = {num(g1.zw)} mm, A = {num(g1.area)} mm^2")
    print(f"    B1 = {vec(g1.b1)} 1/mm")
    print(f"    B2 = {vec(g1.b2)} 1/mm")
    print(f"    tau = {vec(g1.tau)}")
    print("  Nodal forces in the element frame at x_(n+1) (N; moments N mm; m_hat_z = 0):")
    for i in range(4):
        print(f"    node {i + 1}: stress f_hat = {vec(o.fe[i])}, m_hat = {vec(o.me[i][:2])}")
        print(f"            hourglass f_hat = {vec(o.fh[i])}, m_hat = {vec(o.mh[i][:2])}")
    print("  Nodal forces in global axes, stress + hourglass (f_I = E f_hat_I, m_I = E m_hat_I; internal forces):")
    for i in range(4):
        print(f"    node {i + 1}: f = {vec(o.fg[i])} N")
        print(f"            m = {vec(o.mg[i])} N mm")
    print(f"  Time step at x_(n+1): L = {vec(o.ts.lengths)} mm, Ls = {num(o.ts.ls)} mm,")
    print(f"    dt_e = {num(o.ts.dte)} s")


def section_scenario(rot):
    print("\n11. One full step of a rotated, warped element (AC #13): the rotated copy of section 2 as x_n")
    xr, xn, xn1 = scenario_inputs(rot)
    ref = scenario_run(MP, xn, xn1, SC_V, SC_W)
    print_scenario(ref, xn, xn1)
    kappa = M(KAPPA)

    print("  Checks (the second ways):")
    fvp = [[None] * 3 for _ in range(4)]
    mvp = [[None] * 3 for _ in range(4)]
    zero = [[mpf(0)] * 3 for _ in range(4)]
    for i in range(4):
        for j in range(3):
            unit = [[mpf(0)] * 3 for _ in range(4)]
            unit[i][j] = mpf(1)
            fvp[i][j] = internal_power(ref.g1, unit, zero, ref.res, ref.q1, kappa)
            mvp[i][j] = internal_power(ref.g1, zero, unit, ref.res, ref.q1, kappa)
    sf = max(maxabs(p) for p in ref.fg)
    sm = max(maxabs(p) for p in ref.mg)
    d_vp = max(max(abs(fvp[i][j] - ref.fg[i][j]) / sf, abs(mvp[i][j] - ref.mg[i][j]) / sm) for i in range(4) for j in range(3))
    check(d_vp <= AGREE, "AC #13: the nodal forces = the derivatives of the internal power (virtual power)")
    print(f"    virtual power: P(unit velocity of node I in direction j) at x_(n+1) gives every f_I and m_I within {float(d_vp):.0e}")

    rnd = random.Random(105)
    worst = mpf(0)
    for _ in range(5):
        v = [[mpf(rnd.uniform(-100, 100)) for _ in range(3)] for _ in range(4)]
        w = [[mpf(rnd.uniform(-100, 100)) for _ in range(3)] for _ in range(4)]
        lhs = sum(dot(ref.ft[i], local(ref.g1.frame, v[i])) + dot(ref.mt[i], local(ref.g1.frame, w[i])) for i in range(4))
        worst = max(worst, rel(lhs, internal_power(ref.g1, v, w, ref.res, ref.q1, kappa)))
    check(worst <= AGREE, "AC #13: the internal-power identity for random velocities")
    print(f"    internal power, 5 random velocity sets: sum (f_hat.v_hat + m_hat.theta_hat) = A [...] + Q.q_dot within {float(worst):.0e}")

    xb = [M(c) for c in ref.g1.xbar]
    x1 = [[M(c) for c in p] for p in xn1]
    net_f = [sum(ref.fg[i][k] for i in range(4)) for k in range(3)]
    net_m = [sum(cross(sub(x1[i], xb), ref.fg[i])[k] + ref.mg[i][k] for i in range(4)) for k in range(3)]
    rr = [[ref.g1.xh[i], ref.g1.yh[i], ref.g1.zh[i]] for i in range(4)]
    hg_f = [sum(ref.fh[i][k] for i in range(4)) for k in range(3)]
    hg_m = [sum(cross(rr[i], ref.fh[i])[k] + ref.mh[i][k] for i in range(4)) for k in range(3)]
    d_eq = max(maxabs(net_f) / sf, maxabs(net_m) / (sf + sm), maxabs(hg_f) / sf, maxabs(hg_m) / (sf + sm))
    check(d_eq <= AGREE, "AC #13: the nodal forces, and the hourglass forces alone, are in equilibrium")
    print(f"    equilibrium about the centroid at x_(n+1), all forces and the hourglass forces alone: {float(d_eq):.0e}")

    mat = material(MP, E_REF, NU_REF)
    dt, tn = M(SC_DT), M(Fraction(SC_T))

    def cmul(e):
        return [mat.c11 * e[0] + mat.c12 * e[1], mat.c12 * e[0] + mat.c11 * e[1], mat.c33 * e[2]]

    cd, ck = cmul([dt * c for c in ref.r.dm]), cmul([dt * c for c in ref.r.kd])
    # σ(ζ) = σn(ζ) + C Δt Dᵐ + ζ (tn/2) C Δt κ̇, integrated exactly over ζ ∈ (−1, 1)
    f_ex = [ref.t1 / 2 * (2 * p[0] + mpf(2) * p[2] / 3 + 2 * cd[c]) for c, p in enumerate(SC_SIG)]
    m_ex = [-(ref.t1 ** 2) / 4 * (mpf(2) * p[1] / 3 + mpf(2) / 3 * tn / 2 * ck[c]) for c, p in enumerate(SC_SIG)]
    de33_ex = -(mat.nu / (1 - mat.nu)) * dt * (ref.r.dm[0] + ref.r.dm[1])
    d_int = max(max(rel(a, b) for a, b in zip(ref.res.f + ref.res.m, f_ex + m_ex)), rel(ref.de33m, de33_ex))
    check(d_int <= AGREE, "AC #13: resultants and d_eps33 = exact integrals of the polynomial stress profile")
    print(f"    resultants = exact integrals of the stress profile (degree 2 in zeta), and d_eps33 = -nu/(1 - nu) dt")
    print(f"      (D11 + D22) (the Gauss mean of a linear function): within {float(d_int):.0e}")

    gx, gy, _ = iso_gradients(ref.gm.xh, ref.gm.yh)
    galt = NS(**{**vars(ref.gm), "b1": gx, "b2": gy, "tau": tau_null(ref.gm.xh, ref.gm.yh)})
    ralt = rates(galt, [[M(c) for c in p] for p in SC_V], [[M(c) for c in p] for p in SC_W])
    d_rates = max(rel(a, b) for a, b in zip(ralt.dm + ralt.kd + [ralt.g31, ralt.g23] + ralt.q,
                                              ref.r.dm + ref.r.kd + [ref.r.g31, ref.r.g23] + ref.r.q))
    check(d_rates <= AGREE, "AC #13: the rates with B from the isoparametric Jacobian and tau from the null vector")
    print(f"    rates with B from the isoparametric Jacobian and tau as the null vector of (1, x_hat, y_hat): {float(d_rates):.0e}")

    # The exact gradients on the warped midpoint configuration: random affine fields with general
    # (not skew) gradients, then the scenario's own v and ω through their affine interpolants
    gm, xm = ref.gm, ref.xm
    d_zh = max(abs(gm.zh[i] - gm.zw * H[i]) for i in range(4)) / abs(gm.zw)
    check(d_zh <= AGREE, "the warped midpoint configuration has z_hat = zw h (shell.md#corotational-frame)")
    rnd = random.Random(2)

    def rvec():
        return [mpf(rnd.uniform(-100, 100)) for _ in range(3)]

    d_aff, d_fit = mpf(0), mpf(0)
    for _ in range(5):
        v0, w0, gv, gw = rvec(), rvec(), [rvec() for _ in range(3)], [rvec() for _ in range(3)]
        v = [add(v0, matvec(gv, sub(p, gm.xbar))) for p in xm]  # vI = v0 + Gv (xI − x̄)
        w = [add(w0, matvec(gw, sub(p, gm.xbar))) for p in xm]  # ωI = w0 + Gw (xI − x̄)
        exact, got = rate_groups(gradient_rates(gm, v0, gv, w0, gw)), rate_groups(rates(gm, v, w))
        d_aff = max(d_aff, max(nrel(got[key], exact[key]) for key in exact))
        fv0, fgv = affine_fit(xm, v)
        d_fit = max(d_fit, nrel(fv0 + fgv[0] + fgv[1] + fgv[2], v0 + gv[0] + gv[1] + gv[2]))
    check(d_aff <= AGREE, "AC #13: the rates of random affine fields = their exact gradients on the warped midpoint")
    check(d_fit <= AGREE, "the affine fit recovers a known affine field")
    fv0, fgv = affine_fit(xm, [[M(c) for c in p] for p in SC_V])
    fw0, fgw = affine_fit(xm, [[M(c) for c in p] for p in SC_W])
    ex = gradient_rates(gm, fv0, fgv, fw0, fgw)
    exact, got = rate_groups(ex), rate_groups(ref.r)
    d_sc = max(nrel(got[key], exact[key]) for key in exact)
    check(d_sc <= AGREE, "AC #13: the scenario's rates = the exact gradients of the affine interpolants of v, omega")
    print(f"    exact gradients on the warped midpoint configuration, where z_hat = zw h within {float(d_zh):.0e} relative:")
    print("      B1 and B2 take d/dx_hat and d/dy_hat of any affine field and tau takes 4 zw d/dz_hat, so the rates")
    print("      follow in closed form from the gradients in the element frame, L_hat = E^T G E (D^m = (L_hat11,")
    print("      L_hat22, L_hat12 + L_hat21), the hourglass rates 4 zw d/dz_hat, and so on):")
    print("      5 random affine fields v = v0 + Gv (x - xbar), omega = w0 + Gw (x - xbar), Gv and Gw general:"
          f" {float(d_aff):.0e}")
    print("      the scenario's own v and omega: the four midpoint nodes are not coplanar (zw != 0), so each has")
    print("        exactly one affine interpolant; its gradients give D^m, kappa_dot, gamma_dot and the five")
    print(f"        hourglass rates within {float(d_sc):.0e}")
    dvx, dvy = ex.lv[0][2], ex.lv[1][2]
    print("      there qM = 4 zw (dvx/dz_hat - theta_y, dvy/dz_hat + theta_x)")
    print(f"        = 4 zw ({num(dvx, 12)} - ({num(ex.tc[1], 12)}), {num(dvy, 12)} + ({num(ex.tc[0], 12)})) 1/s:")
    print("        the (B.11) terms measure the departure from the fibre kinematics v_x = v_x^m + z_hat theta_y,")
    print("        v_y = v_y^m - z_hat theta_x (shell.md#velocity-strains), which confirms their sign")

    per_mode = (ref.consts[0], ref.consts[0], ref.consts[1], ref.consts[1], ref.consts[2])
    de_alt = sum((ref.q1[i] ** 2 - M(SC_Q[i]) ** 2) / (2 * per_mode[i]) for i in range(5))
    check(rel(ref.dehg, de_alt) <= AGREE, "AC #13: dE_hg = the change of Q^2/(2C)")
    print(f"    dE_hg = sum (Q_(n+1)^2 - Q_n^2)/(2C), the energy of the hourglass springs: {float(rel(ref.dehg, de_alt)):.0e}")

    o7 = scenario_run(MP, xn, xn1, SC_V, SC_W, nip=7)
    d7 = max(nrel(a, b) for a, b in zip([o7.res.f, o7.res.m, [o7.t1]] + o7.fg + o7.mg,
                                         [ref.res.f, ref.res.m, [ref.t1]] + ref.fg + ref.mg))
    check(d7 <= AGREE, "AC #13: NIP 7 gives the same resultants, thickness and forces")
    print(f"    NIP 7 gives the same thickness, resultants and nodal forces within {float(d7):.0e} (the profile is a")
    print("      polynomial, so any NIP >= 2 integrates it exactly; only the per-point values differ)")

    rt = transpose(rot)
    dtm = M(SC_DT)
    xr1 = [add(xr[i], scale(dtm, [M(c) for c in SC_V[i]])) for i in range(4)]
    v0 = [matvec(rt, [M(c) for c in p]) for p in SC_V]
    w0 = [matvec(rt, [M(c) for c in p]) for p in SC_W]
    x0 = [[M(Fraction(c)) for c in p] for p in REF_NODES]
    x01 = [add(x0[i], scale(dtm, v0[i])) for i in range(4)]
    o_rot = scenario_run(MP, xr, xr1, SC_V, SC_W)
    o_0 = scenario_run(MP, x0, x01, v0, w0)
    g_rot, g_0 = scenario_groups(o_rot), scenario_groups(o_0)
    d_obj = max(nrel(g_rot[key], g_0[key]) for key in g_rot if "global" not in key)
    d_glob = max(nrel(o_rot.fg[i], matvec(rot, o_0.fg[i])) + nrel(o_rot.mg[i], matvec(rot, o_0.mg[i])) for i in range(4))
    check(d_obj <= AGREE and d_glob <= AGREE, "AC #13: objectivity, the rotated step = the unrotated step rotated by R")
    print(f"    objectivity: with the exact rotated nodes, every local value equals that of the unrotated element with")
    print(f"      R^T v, R^T omega within {float(d_obj):.0e}, and the global forces are R times its forces within {float(d_glob):.0e}")
    d_round, _ = compare(scenario_groups(ref), g_rot)
    print(f"      (rounding x_n to f64 moves the values by at most {float(d_round[0]):.1e} normwise, in {d_round[1]})")

    print("  Agreement to expect from an f64 implementation (relative; normwise per vector / per component):")
    o64 = scenario_run(F64, xn, xn1, SC_V, SC_W)
    (n64, k64), (c64, kc64) = compare(scenario_groups(ref), scenario_groups(o64))
    check(n64 <= mpf("1e-12"), "AC #13: an f64 run agrees within 1e-12 normwise")
    print(f"    an f64 run of the same formulas (f64 Newton points): {float(n64):.1e} normwise ({k64}),")
    print(f"      {float(c64):.1e} per component ({kc64})")
    rnd = random.Random(7)
    worst_n, worst_c = (mpf(0), ""), (mpf(0), "")
    for _ in range(20):
        def jig(c):
            return M(c) * (1 + (2 * mpf(rnd.random()) - 1) * mpf(2) ** -52)

        xp = [[jig(c) for c in p] for p in xn]
        xp1 = [[jig(c) for c in p] for p in xn1]
        (dn, kn), (dc, kc) = compare(scenario_groups(ref), scenario_groups(scenario_run(MP, xp, xp1, SC_V, SC_W)))
        worst_n = max(worst_n, (dn, kn))
        worst_c = max(worst_c, (dc, kc))
    check(worst_n[0] <= mpf("1e-12"), "AC #13: 1-ulp changes of the nodes move the values less than 1e-12 normwise")
    print(f"    changing every coordinate of x_n and x_(n+1) by up to 1 ulp (20 trials, exact arithmetic):")
    print(f"      {float(worst_n[0]):.1e} normwise ({worst_n[1]}), {float(worst_c[0]):.1e} per component ({worst_c[1]})")
    small = []
    for key, vals in scenario_groups(ref).items():
        big = maxabs(vals)
        for c in vals:
            if c != 0 and abs(M(c)) < mpf("1e-3") * big:
                small.append(key)
    print(f"    components below 1e-3 of their vector: {', '.join(sorted(set(small))) or 'none'}")


def main():
    print("FS-105 reference values (verifier), from docs/theory/shell.md; mpmath with", mp.mp.dps, "digits")
    g_ref, lengths, ls_ref = section_reference()
    rot, _ = section_rotated(g_ref, ls_ref)
    section_rigid(g_ref)
    section_cayley()
    section_identities(rot)
    section_gauss()
    section_patch()
    section_bending()
    section_mass(g_ref, lengths)
    section_validity(g_ref)
    section_scenario(rot)
    print(f"\nAll {len(CHECKED)} checks hold.")


if __name__ == "__main__":
    main()
