"""FS-106 reference values (verifier): the explicit time loop v0.

Task: FS-106, "Explicit v0: the time loop with prescribed tools, contact, energies and output".
Computed from the task and the theory chapters only; the implementation under crates/, the
task's branch and its pull request were not read.

Theory:
- docs/theory/explicit.md, every section from "Equations of motion" to "Pitfalls": the start and
  steps 1 to 11 of "Central differences", "Stability", "Tool motion" (the stroke with half-cosine
  ramps and the case tr = 0), "Contact in M1" (the gap with t0/2; k = 0.1 m/Δt² with the step
  that follows), "Energies" (the trapezoidal work terms, Ec = Wtool - Wc, Ebal and the balance
  error) and "Reference values".
- docs/theory/shell.md, "Mass and rotary inertia" and "Time step"; for the plate of AC #4 and the
  single element of AC #6, the element linearised about a flat, stress-free state: "Area and B",
  "Velocity strains", "Through-thickness integration", "Nodal forces" and "Hourglass control".
- docs/theory/material.md, "Elasticity" (C and the elastic thickness strain) and steps 1 to 5 of
  "Return mapping" for an equibiaxial stress (AC #6's large-amplitude model).
- docs/theory/mesh.md, "Circle": the O-grid of AC #7's dome blank.
- ADR-0004 (tools only translate), ADR-0005 (mm, t, s, N, MPa; engineering shear strain),
  ADR-0007 (central differences with a lumped mass), ADR-0008 (penalty contact; M1's
  simplifications).
- SPEC.md, "Defaults": rm = rb = rw = 0.05 where a criterion does not set them.
Units: mm, t, s, N, MPa; energies in N mm, angular frequencies in rad/s.

Papers:
- Belytschko, T., Liu, W.K., Moran, B. & Elkhodary, K. (2014), Nonlinear Finite Elements for
  Continua and Structures, 2nd ed., chapter 6: central differences with a variable step, the
  stability limit ωΔt <= 2 and the discrete energy balance, as explicit.md cites them.
- Belytschko, T., Lin, J.I. & Tsay, C.-S. (1984), CMAME 42:225-251: the BT element as shell.md
  writes it (AC #4's plate, AC #6's element).
- Leissa, A.W. (1969), Vibration of Plates, NASA SP-160, chapter 4: the fundamental frequency
  parameter of the clamped square thin plate, ω a² √(ρt/D) ≈ 35.99. Recomputed here by a Ritz
  method; a plausibility check of the task's "ω ≈ 5.6e5 rad/s", not a tolerance.

Sections and the acceptance criteria they serve:
 1. AC #1: the stroke at the table's six times, to 50 digits, checked by quadrature of s' and by
    numerical differentiation of s, against explicit.md's table; the joins from both pieces; the
    cases tr = 0 and S = V tr; then f64 evaluations and f64 inputs that trip a naive stroke.
 2. AC #2: one degree of freedom through steps 2, 4, 8 and 9. Constant step: exact rational
    arithmetic against T_100(0.995) and cos(100 θ). ωΔt = 2.0364675298172568: exact rationals
    against the closed form A λ1^n + B λ2^n and the root of λ² - (2 - ω²Δt²) λ + 1. Variable
    steps: 50 digits, against the other form v_{n+1/2} = v_{n-1/2} + ((Δt_{n-1/2} +
    Δt_{n+1/2})/2) a_n. Each also in f64.
 3. AC #3: the penalty bounce through the loop in exact rational arithmetic, against the closed
    form of the discrete contact phase (cos θ = 1 - kΔt²/(2m) = 0.95) and the momentum identity
    Wtool = m V v_final; then in f64; the stroke length the test needs.
 4. AC #4: the clamped 8 x 8 plate: masses, Ekin(0) (against its closed form), c, Δte and Δt;
    the BT element linearised (bending, transverse shear, hourglass), its stiffness from the
    strain energy checked against shell.md's nodal-force formulas; the plate's frequencies
    (against a Ritz solution of the thin plate); 5000 steps of the loop on the linear model:
    the largest energy deviation and balance error, against the exact step identity
    Ekin + Wint - Ekin(0) = (Δt²/8) fᵀM⁻¹f and the modal bounds; then, for the orchestrator's
    decision only, other starts and factors. The amplitude, w ≈ v/ω1 ≈ 2e-4 mm, makes the
    geometrically nonlinear terms of order (w/t)² ≈ 4e-8 relative, so the linear model stands
    for the run.
 5. AC #6: the free square's dilatation mode: ωΔt at the factors 0.79 and 0.9 (checked by the
    eigenvalues of the element's linear membrane and bending stiffness), the growth factor and
    the bounded amplitude; then large amplitudes through the loop with the membrane part of the
    element in general form and the return mapping (inplane_element_run), checked for the pure
    dilatation against a reduced one-variable model (dilatation_run).
 6. AC #7: the dome blank's O-grid counts and its 90° rotation map (mesh.md); the share of Wtool
    that the bounce of AC #3 leaves in Ec.

check() lines verify this script's values a second way and must all pass; compare() lines set
the task's values and claims against them, and the differences are listed at the end as
findings for the orchestrator. The script exits with 1 only if a check fails.

Run: python tools/refcalc/fs_106_explicit_loop.py (needs numpy and mpmath; about a minute).
"""

import math
import sys
from fractions import Fraction as Fr

import mpmath as mp
import numpy as np

mp.mp.dps = 50
FAILED = []
FINDINGS = []


# --------------------------------------------------------------------------------------------
# Helpers
# --------------------------------------------------------------------------------------------


def check(ok, what):
    """A second way to compute one of this script's own values: must hold."""
    print(f"    check {'ok' if ok else 'FAILED'}: {what}")
    if not ok:
        FAILED.append(what)


def compare(ok, what):
    """A value or claim of the task against this script's value: a difference is a finding
    for the orchestrator, not a failure of the script."""
    print(f"    task {'agrees' if ok else 'DIFFERS'}: {what}")
    if not ok:
        FINDINGS.append(what)


def M(x):
    """A Fraction, int, float, decimal string or mpf as an mpf (floats exactly)."""
    if isinstance(x, Fr):
        return mp.mpf(x.numerator) / x.denominator
    return mp.mpf(x)


def num(x, digits=17):
    if isinstance(x, (Fr, mp.mpf)):
        return mp.nstr(M(x), digits)
    return f"{x:.{digits}g}"


def err(value, ref):
    """Relative error, or the absolute error where the reference is zero."""
    value, ref = M(value), M(ref)
    return abs(value - ref) / abs(ref) if ref != 0 else abs(value - ref)


def within_printed(value, printed):
    """True if value rounds to the printed decimal: exactly for an integer, else within half a
    unit of its last printed digit."""
    if "." not in printed:
        return abs(M(value) - M(printed)) < mp.mpf(10) ** -40
    decimals = len(printed.split(".")[1])
    return abs(M(value) - M(printed)) <= mp.mpf(5) * mp.mpf(10) ** -(decimals + 1)


def section(title):
    print()
    print("=" * 100)
    print(title)
    print("=" * 100)


def show(name, value, unit="", digits=17):
    print(f"  {name} = {num(value, digits)}{(' ' + unit) if unit else ''}")


def round_half_away(x):
    """mesh.md: round half away from zero, as Rust's f64::round."""
    return int(math.floor(abs(x) + 0.5)) * (1 if x >= 0 else -1)


# --------------------------------------------------------------------------------------------
# 1. AC #1: the stroke (explicit.md#tool-motion)
# --------------------------------------------------------------------------------------------


def stroke_mp(S, V, tr, t):
    """explicit.md#tool-motion to 50 digits: returns (s, s')."""
    S, V, tr, t = M(S), M(V), M(tr), M(t)
    if tr == 0:  # explicit.md, "The case tr = 0": s = V t up to T = S/V, then S
        T = S / V
        return (V * t, V) if t < T else (S, mp.mpf(0))
    T = S / V + tr  # explicit.md: T = S/V + tr, which needs S >= V tr
    if t <= tr:  # 0 <= t <= tr: s = (V/2)(t - (tr/π) sin(π t/tr)), s' = V (1 - cos(π t/tr))/2
        return (V / 2 * (t - tr / mp.pi * mp.sin(mp.pi * t / tr)),
                V * (1 - mp.cos(mp.pi * t / tr)) / 2)
    if t <= T - tr:  # tr <= t <= T - tr: s = V (t - tr/2)
        return V * (t - tr / 2), V
    if t <= T:  # T - tr <= t <= T: s = S - (V/2)(τ - (tr/π) sin(π τ/tr)), τ = T - t
        tau = T - t
        return (S - V / 2 * (tau - tr / mp.pi * mp.sin(mp.pi * tau / tr)),
                V * (1 - mp.cos(mp.pi * tau / tr)) / 2)
    return S, mp.mpf(0)  # t >= T: s = S


def stroke_f64(S, V, tr, t):
    """The same formulas in f64, with t >= T answered first so that s(T) = S and s'(T) = 0
    exactly (the task's note of 2026-12-24)."""
    T = S / V + tr
    if t >= T:
        return S, 0.0
    if tr == 0.0:
        return V * t, V
    if t <= tr:
        return (V / 2 * (t - tr / math.pi * math.sin(math.pi * t / tr)),
                V * (1 - math.cos(math.pi * t / tr)) / 2)
    if t <= T - tr:
        return V * (t - tr / 2), V
    tau = T - t
    return (S - V / 2 * (tau - tr / math.pi * math.sin(math.pi * tau / tr)),
            V * (1 - math.cos(math.pi * tau / tr)) / 2)


def stroke_pieces(S, V, tr, sin, pi):
    """The three formulas of explicit.md#tool-motion as separate functions (for the joins)."""
    T = S / V + tr

    def ramp1(t):
        return V / 2 * (t - tr / pi * sin(pi * t / tr))

    def middle(t):
        return V * (t - tr / 2)

    def ramp2(t):
        return S - V / 2 * ((T - t) - tr / pi * sin(pi * (T - t) / tr))

    return T, ramp1, middle, ramp2


def stroke_quad(S, V, tr, t):
    """s(t) as the integral of s' from 0 (the second way of explicit.md#reference-values)."""
    S, V, tr, t = M(S), M(V), M(tr), M(t)
    T = S / V + tr
    pts = sorted({p for p in (mp.mpf(0), tr, T - tr, T) if p < t} | {mp.mpf(0)})
    return mp.quad(lambda u: stroke_mp(S, V, tr, u)[1], pts + [t])


def ac1_stroke():
    section("1. AC #1: the stroke with half-cosine ramps (explicit.md#tool-motion)")
    Sm, Vm, trm = M("30"), M("2000"), M("0.005")
    T = Sm / Vm + trm
    print("  Inputs: S = 30 mm, V = 2000 mm/s, tr = 5 ms (0.005 s).")
    show("T = S/V + tr", T, "s", 20)
    table = [("tr/3", trm / 3, "0.288344428112187", "500"),
             ("tr", trm, "5", "2000"),
             ("T/2", T / 2, "15", "2000"),
             ("T - tr", T - trm, "25", "2000"),
             ("T - tr/3", T - trm / 3, "29.7116555718878", "500"),
             ("T + tr", T + trm, "30", "0")]
    Sf, Vf, trf = 30.0, 2000.0, 0.005
    Tf = Sf / Vf + trf
    t_f64 = {"tr/3": trf / 3, "tr": trf, "T/2": Tf / 2, "T - tr": Tf - trf,
             "T - tr/3": Tf - trf / 3, "T + tr": Tf + trf}
    worst_f64 = 0
    for name, t, printed_s, printed_v in table:
        s, sd = stroke_mp(Sm, Vm, trm, t)
        print(f"  t = {name} = {num(t, 20)} s:")
        show("    s(t)", s, "mm", 20)
        show("    s'(t)", sd, "mm/s", 20)
        sq = stroke_quad(Sm, Vm, trm, t)
        sdn = mp.diff(lambda u: stroke_mp(Sm, Vm, trm, u)[0], t)
        check(abs(sq - s) <= mp.mpf(10) ** -40 * max(1, abs(s)),
              f"s({name}) equals the quadrature of s' from 0 (difference {num(sq - s, 3)} mm)")
        check(abs(sdn - sd) <= mp.mpf(10) ** -20 * max(1, abs(sd)),
              f"s'({name}) equals the numerical derivative of s (difference {num(sdn - sd, 3)})")
        compare(within_printed(s, printed_s) and within_printed(sd, printed_v),
              f"s and s' round to explicit.md's table ({printed_s} mm, {printed_v} mm/s)")
        sf, sdf = stroke_f64(Sf, Vf, trf, t_f64[name])
        e_s, e_v = err(sf, s), err(sdf, sd)
        worst_f64 = max(worst_f64, e_s, e_v)
        print(f"    f64 at the f64 time {t_f64[name]!r} s: s = {sf!r} mm, s' = {sdf!r} mm/s "
              f"(error {num(e_s, 3)}, {num(e_v, 3)}{' mm/s absolute' if sd == 0 else ''})")
    check(worst_f64 < 1e-14, f"a direct f64 evaluation meets AC #1's 1e-12 by far "
                             f"(largest error {num(worst_f64, 3)})")

    print("  The joins, from both adjoining formulas (explicit.md: s(tr) = V tr/2, "
          "s(T - tr) = S - V tr/2):")
    _, r1, mid, r2 = stroke_pieces(Sm, Vm, trm, mp.sin, mp.pi)
    joins_mp = [r1(trm), mid(trm), mid(T - trm), r2(T - trm)]
    check(all(abs(v - w) < mp.mpf(10) ** -45 for v, w in
              zip(joins_mp, [Vm * trm / 2] * 2 + [Sm - Vm * trm / 2] * 2)),
          "to 50 digits, both pieces give 5 mm at tr and 25 mm at T - tr")
    _, r1f, midf, r2f = stroke_pieces(Sf, Vf, trf, math.sin, math.pi)
    vals = [("first ramp at tr", r1f(trf), 5.0), ("constant speed at tr", midf(trf), 5.0),
            ("constant speed at T - tr", midf(Tf - trf), 25.0),
            ("second ramp at T - tr", r2f(Tf - trf), 25.0)]
    for name, v, ref in vals:
        print(f"    f64, {name}: {v!r} mm (error {num(err(v, ref), 3)})")
    check(all(err(v, ref) <= 1e-15 for _, v, ref in vals),
          "in f64 each piece meets AC #1's 1e-15 relative at the joins")

    print("  tr = 0 (S 30 mm, V 2000 mm/s): T = S/V = 0.015 s; s = V t, then S; s' = V before T,"
          " 0 from T.")
    T0 = Sm / Vm
    cases = [("s(0)", stroke_mp(Sm, Vm, 0, 0)[0], stroke_f64(Sf, Vf, 0.0, 0.0)[0], "0"),
             ("s(T/2)", stroke_mp(Sm, Vm, 0, T0 / 2)[0],
              stroke_f64(Sf, Vf, 0.0, (Sf / Vf) / 2)[0], "15"),
             ("s'(0)", stroke_mp(Sm, Vm, 0, 0)[1], stroke_f64(Sf, Vf, 0.0, 0.0)[1], "2000"),
             ("s'(T/2)", stroke_mp(Sm, Vm, 0, T0 / 2)[1],
              stroke_f64(Sf, Vf, 0.0, (Sf / Vf) / 2)[1], "2000"),
             ("s(T)", stroke_mp(Sm, Vm, 0, T0)[0], stroke_f64(Sf, Vf, 0.0, Sf / Vf)[0], "30"),
             ("s'(T)", stroke_mp(Sm, Vm, 0, T0)[1], stroke_f64(Sf, Vf, 0.0, Sf / Vf)[1], "0"),
             ("s'(T + 1 ms)", stroke_mp(Sm, Vm, 0, T0 + M("0.001"))[1],
              stroke_f64(Sf, Vf, 0.0, Sf / Vf + 0.001)[1], "0")]
    for name, v, vf, ref in cases:
        print(f"    {name} = {num(v, 20)} (f64: {vf!r}, error {num(err(vf, M(ref)), 3)})")
        compare(abs(v - M(ref)) < mp.mpf(10) ** -45 and not math.isnan(vf) and err(vf, M(ref)) <= 1e-15,
              f"{name} = {ref}, in f64 within 1e-15 and not NaN")
    tiny = mp.mpf(10) ** -30
    lim = stroke_mp(Sm, Vm, tiny, T0 / 2)[0]
    check(abs(lim - 15) < mp.mpf(10) ** -25,
          f"the ramp formulas with tr = 1e-30 s give s(T/2) = {num(lim, 30)}: the limit tr -> 0 "
          "is the formula for tr = 0")

    print("  S = V tr (S 10 mm, V 2000 mm/s, tr 5 ms): T = 0.01 s = 2 tr, no constant-speed phase.")
    S2, V2, tr2 = M("10"), M("2000"), M("0.005")
    T2 = S2 / V2 + tr2
    _, r1, mid, r2 = stroke_pieces(S2, V2, tr2, mp.sin, mp.pi)
    show("    s(tr)", stroke_mp(S2, V2, tr2, tr2)[0], "mm", 20)
    show("    s(T)", stroke_mp(S2, V2, tr2, T2)[0], "mm", 20)
    check(abs(r1(tr2) - 5) < mp.mpf(10) ** -45 and abs(r2(tr2) - 5) < mp.mpf(10) ** -45,
          "both ramps meet at t = tr = T - tr with s = 5 mm")
    check(abs(stroke_mp(S2, V2, tr2, tr2)[1] - 2000) < mp.mpf(10) ** -45,
          "s'(tr) = V there: the ramps join with the full speed")
    sf1, sf2 = stroke_f64(10.0, 2000.0, 0.005, 0.005), stroke_f64(10.0, 2000.0, 0.005,
                                                                    10.0 / 2000.0 + 0.005)
    print(f"    f64: s(tr) = {sf1[0]!r} mm, s(T) = {sf2[0]!r} mm, s'(T) = {sf2[1]!r} mm/s")
    compare(err(sf1[0], 5) <= 1e-15 and sf2[0] == 10.0 and sf2[1] == 0.0,
          "in f64 s(tr) = 5 within 1e-15, s(T) = 10 and s'(T) = 0 exactly")
    print("    S < V tr, e.g. S 9.99 mm with V 2000 mm/s and tr 5 ms, has T - tr < tr: the ramps "
          "overlap, so explicit.md's condition S >= V tr rejects it.")

    print("  f64 inputs that trip a naive stroke (the task's note of 2026-12-24):")
    speeds = [500.0 * i for i in range(1, 11)]
    over = [(S, V, V * (S / V) - S) for V in speeds for S in [float(i) for i in range(1, 101)]
            if V * (S / V) != S]
    print(f"    tr = 0: for S = 1..100 mm (integers) and V = 500..5000 mm/s (steps of 500), "
          f"V*(S/V) != S in {len(over)} of {100 * len(speeds)} pairs; the first ten:")
    for S, V, d in over[:10]:
        print(f"      S = {S:g} mm, V = {V:g} mm/s: V*(S/V) - S = {d!r} mm")
    compare(1500.0 * (7.0 / 1500.0) - 7.0 == 8.881784197001252e-16,
          "S = 7 mm, V = 1500 mm/s: V*(S/V) is 8.9e-16 mm over S (the task's example)")
    wrong_rejects = []
    for V in speeds:
        for k in range(1, 41):
            tr_dec = Fr(k, 4000)  # 0.25 ms steps up to 10 ms
            S_dec = V * tr_dec  # S = V tr exactly in decimal
            S_f, tr_f = float(S_dec), float(tr_dec)
            if S_f < V * tr_f:
                wrong_rejects.append((float(S_dec), V, float(tr_dec), V * tr_f - S_f,
                                      S_f / V < tr_f))
    print(f"    S = V tr exactly in decimal (V = 500..5000 mm/s, tr = 0.25..10 ms in 0.25 ms "
          f"steps): the test S < V*tr is true in f64, and would reject a valid stroke, in "
          f"{len(wrong_rejects)} of {40 * len(speeds)} cases"
          f"{'; the first five:' if wrong_rejects else '.'}")
    for S, V, tr, d, alt in wrong_rejects[:5]:
        print(f"      S = {S!r} mm, V = {V:g} mm/s, tr = {tr!r} s: V*tr - S = {d!r} mm; "
              f"S/V < tr is {alt}")
    check(not any(alt for *_, alt in wrong_rejects),
          "the test S/V < tr rejects none of them (S/V and tr round the same real number)")


# --------------------------------------------------------------------------------------------
# 2. AC #2: one degree of freedom through steps 2, 4, 8 and 9
# --------------------------------------------------------------------------------------------


def loop_1dof(x0, v0, w2, dts):
    """explicit.md#central-differences, steps 2, 4, 8 and 9, for x'' = -w2 x (unit mass), with
    the step Δt_{n+1/2} = dts[n]; returns x_0 .. x_N. Works on Fractions, mpf and floats."""
    x, v = x0, v0
    a = -w2 * x  # start, step 4: a0
    xs = [x]
    for dt in dts:
        vh = v + dt / 2 * a  # step 2: v_{n+1/2} = v_n + (Δt_{n+1/2}/2) a_n
        x = x + dt * vh  # step 4: x_{n+1} = x_n + Δt_{n+1/2} v_{n+1/2}
        a = -w2 * x  # step 8: a_{n+1}
        v = vh + dt / 2 * a  # step 9: v_{n+1} = v_{n+1/2} + (Δt_{n+1/2}/2) a_{n+1}
        xs.append(x)
    return xs


def loop_1dof_alt(x0, v0, w2, dts):
    """The other form of explicit.md: v_{n+1/2} = v_{n-1/2} + ((Δt_{n-1/2} + Δt_{n+1/2})/2) a_n,
    started with v_{1/2} = v0 + (Δt_{1/2}/2) a0; no whole-step velocities."""
    a = -w2 * x0
    vh = v0 + dts[0] / 2 * a
    x = x0 + dts[0] * vh
    xs = [x0, x]
    for n in range(1, len(dts)):
        a = -w2 * x
        vh = vh + (dts[n - 1] + dts[n]) / 2 * a
        x = x + dts[n] * vh
        xs.append(x)
    return xs


def larger_root(hh):
    """|λ| of the larger root of λ² - (2 - ω²Δt²) λ + 1 = 0 for ω²Δt² = hh > 4 (both roots are
    negative; explicit.md#reference-values)."""
    b = 2 - hh
    return (-b + mp.sqrt(b * b - 4)) / 2


def ac2_one_dof():
    section("2. AC #2: x'' = -ω² x through steps 2, 4, 8 and 9 (explicit.md#reference-values)")
    print("  Inputs: ω = 1000 rad/s, x0 = 1 mm, v0 = 0.")

    print("  (a) Constant step Δt = 1e-4 s (ωΔt = 0.1), 100 steps:")
    xs = loop_1dof(Fr(1), Fr(0), Fr(10 ** 6), [Fr(1, 10 ** 4)] * 100)
    x100 = xs[100]
    show("    x100 (exact rational arithmetic)", x100, "mm", 25)
    cheb = mp.chebyt(100, mp.mpf("0.995"))
    cosine = mp.cos(100 * mp.acos(mp.mpf("0.995")))
    check(abs(M(x100) - cheb) < mp.mpf(10) ** -45,
          "x100 = T_100(cos θ), the Chebyshev polynomial, with cos θ = 1 - (ωΔt)²/2 = 0.995")
    check(abs(M(x100) - cosine) < mp.mpf(10) ** -45, "x100 = cos(100 θ)")
    compare(within_printed(x100, "-0.836794927110388"),
          "x100 rounds to the task's -0.836794927110388 mm")
    xf = loop_1dof(1.0, 0.0, 1e6, [1e-4] * 100)[100]
    print(f"    f64 loop: x100 = {xf!r} mm (error {num(err(xf, x100), 3)})")
    check(err(xf, x100) < 1e-13, "the f64 loop meets the 1e-12 tolerance with a wide margin")
    show("    for comparison, the exact motion cos(ω t) at t = 0.01 s", mp.cos(10), "mm", 20)

    print("  (b) ωΔt = 0.9·2√1.28 (a free square at the factor 0.9), 41 steps:")
    h_exact = M("1.8") * mp.sqrt(M("1.28"))
    show("    0.9·2√1.28", h_exact, "", 25)
    compare(float(h_exact) == 2.0364675298172568,
          "its nearest f64 is the task's 2.0364675298172568")
    h = Fr("2.0364675298172568")
    xs = loop_1dof(Fr(1), Fr(0), Fr(10 ** 6), [h / 1000] * 41)
    ratio = abs(xs[41] / xs[40])
    lam = larger_root(M(h) ** 2)
    lam_exact = larger_root(M("4.1472"))
    show("    |x41/x40| (exact rationals, Δt = 2.0364675298172568e-3 s)", ratio, "", 25)
    show("    larger root |λ| for ω²Δt² = 2.0364675298172568²", lam, "", 25)
    show("    larger root |λ| for ω²Δt² = 4.1472 exactly", lam_exact, "", 25)
    print(f"    |x41/x40| - |λ| = {num(M(ratio) - lam, 5)} (relative {num(err(ratio, lam), 3)})")
    hh = M(h) ** 2
    b = 2 - hh
    l1, l2 = (b - mp.sqrt(b * b - 4)) / 2, (b + mp.sqrt(b * b - 4)) / 2
    x1 = 1 - hh / 2  # x1 from the start: x0 + Δt (v0 + (Δt/2) a0)
    A = (x1 - l2) / (l1 - l2)
    Bc = 1 - A

    def closed(n):
        return A * l1 ** n + Bc * l2 ** n

    check(err(xs[40], closed(40)) < mp.mpf(10) ** -40 and err(xs[41], closed(41)) < mp.mpf(10) ** -40,
          "the loop's x40 and x41 equal the closed form A λ1^n + B λ2^n")
    print(f"    the ratio approaches the root as (B/A) λ^(-2n): at n = 40 it is "
          f"{num(err(ratio, lam), 6)} relative ({num(abs(M(ratio) - lam), 4)} absolute) below it")
    compare(err(ratio, lam) < M("3.05e-14"),
            "\"by step 40 the ratio is within 3e-14 of the root\": 3.0e-14 relative, to the two "
            "digits the task prints")
    compare(within_printed(lam_exact, "1.46426220702802"),
            "1.46426220702802 is the root for ω²Δt² = 4.1472 rounded to 15 digits (the root for "
            "the f64 ωΔt rounds to 1.46426220702801; they differ by "
            f"{num(err(lam, lam_exact), 2)})")
    compare(err(ratio, M("1.46426220702802")) < 1e-12,
            f"|x41/x40| = 1.46426220702802 within 1e-12 relative (it is {num(err(ratio, M('1.46426220702802')), 3)})")
    compare(within_printed(lam, "1.464262") and within_printed(M(h), "2.036468"),
            "explicit.md's 1.464262 and 2.036468 are this pair rounded")
    xf = loop_1dof(1.0, 0.0, 1000.0 ** 2, [2.0364675298172568e-3] * 41)
    rf = abs(xf[41] / xf[40])
    print(f"    f64 loop: |x41/x40| = {rf!r} (error {num(err(rf, lam), 3)} against the root, "
          f"{num(err(rf, ratio), 3)} against the exact ratio)")
    check(err(rf, ratio) < 1e-14, "the f64 loop gives the exact ratio to round-off")

    print("  (c) Variable steps Δt_k = 1e-4 (0.8 + 0.2 frac(0.6180339887498949 k)) s, k = 0..199, "
          "Δt_k the step from t_k to t_{k+1}:")
    phi = M("0.6180339887498949")
    dts_mp = [M("1e-4") * (M("0.8") + M("0.2") * mp.frac(phi * k)) for k in range(200)]
    dts_f = [1e-4 * (0.8 + 0.2 * math.modf(0.6180339887498949 * k)[0]) for k in range(200)]
    x200 = loop_1dof(mp.mpf(1), mp.mpf(0), mp.mpf(10) ** 6, dts_mp)[200]
    x200_alt = loop_1dof_alt(mp.mpf(1), mp.mpf(0), mp.mpf(10) ** 6, dts_mp)[200]
    x200_fdt = loop_1dof(mp.mpf(1), mp.mpf(0), mp.mpf(10) ** 6, [M(d) for d in dts_f])[200]
    show("    x200 (50 digits, the decimal steps)", x200, "mm", 25)
    show("    t200 = sum of the steps", mp.fsum(dts_mp), "s", 25)
    check(abs(x200_alt - x200) < mp.mpf(10) ** -40,
          "the other form, v_{n+1/2} = v_{n-1/2} + ((Δt_{n-1/2} + Δt_{n+1/2})/2) a_n, gives the "
          "same x200")
    show("    x200 (50 digits, the steps as computed in f64)", x200_fdt, "mm", 25)
    x200_fdt_alt = loop_1dof_alt(mp.mpf(1), mp.mpf(0), mp.mpf(10) ** 6, [M(d) for d in dts_f])[200]
    check(abs(x200_fdt_alt - x200_fdt) < mp.mpf(10) ** -40, "the other form agrees with it too")
    print(f"    the two differ by {num(err(x200_fdt, x200), 3)}: φ k and its fraction carry f64 "
          "rounding of up to 1e-14 in each step")
    xf = loop_1dof(1.0, 0.0, 1e6, dts_f)[200]
    print(f"    f64 loop with the f64 steps: x200 = {xf!r} mm (error {num(err(xf, x200_fdt), 3)})")
    check(err(xf, x200_fdt) < 1e-14, "the f64 loop gives the same to round-off")
    compare(within_printed(x200_fdt, "0.663096476596069")
            and err(x200, M("0.663096476596069")) < 1e-12,
            "x200 = 0.663096476596069 mm within 1e-12: the task's value is x200 with the steps "
            "computed in f64 (the decimal steps give 0.663096476596067)")
    shifted = loop_1dof(mp.mpf(1), mp.mpf(0), mp.mpf(10) ** 6,
                        [M("1e-4") * (M("0.8") + M("0.2") * mp.frac(phi * k))
                         for k in range(1, 201)])[200]
    print(f"    for contrast, the steps k = 1..200 instead give x200 = {num(shifted, 15)} mm: "
          "the first step must be Δt_0 = 0.8e-4 s")


# --------------------------------------------------------------------------------------------
# 3. AC #3: the penalty bounce (explicit.md#reference-values, "Penalty contact")
# --------------------------------------------------------------------------------------------


def bounce(m, dt, V, t0, S, nsteps, zero):
    """explicit.md's loop for one node (mass m) and one flat tool face that moves along +z with
    the stroke of tr = 0; the face's normal n and the axis a are +z, the node starts at rest
    with g = 0. Works on Fractions (zero = Fr(0)) and floats (zero = 0.0)."""
    k = (zero + 1) / 10 * m / dt ** 2  # explicit.md#contact-in-m1: k = 0.1 m/Δt², Δt constant
    T = S / V  # explicit.md#tool-motion, tr = 0

    def stroke(t):
        return V * t if t < T else S

    def contact(z, s):
        g = (z - s) - t0 / 2  # step 4 of "Contact in M1": g = (x - p)·n - t0/2, p on the face
        return (-k * g if g < 0 else zero), g  # step 5: fc = -k g n while g < 0

    t, z, v = zero, t0 / 2, zero
    s = stroke(t)
    f, g = contact(z, s)  # start, step 4: contact pass at x0
    a = f / m
    Wc, Wt = zero, zero
    rows = [(0, t, z, s, g, f, v, Wc, Wt)]
    for n in range(nsteps):
        t1 = t + dt  # step 1
        vh = v + dt / 2 * a  # step 2
        z1 = z + dt * vh  # step 4, and the tool moves to s(t_{n+1})
        s1 = stroke(t1)
        f1, g1 = contact(z1, s1)  # step 7
        a1 = f1 / m  # step 8
        v1 = vh + dt / 2 * a1  # step 9
        Wc += (f + f1) / 2 * (dt * vh)  # ΔWc = ½ (fc_n + fc_{n+1})·Δu, Δu = Δt v_{n+1/2}
        Wt += (f + f1) / 2 * (s1 - s)  # ΔWtool = ½ (F_n + F_{n+1})·a ΔsT
        t, z, v, a, f, s = t1, z1, v1, a1, f1, s1
        rows.append((n + 1, t, z, s, g1, f, v, Wc, Wt))
    Ek = m * v * v / 2  # Ekin at whole steps
    return dict(k=k, rows=rows, v=v, Wc=Wc, Wt=Wt, Ek=Ek, Ec=Wt - Wc, Ebal=Ek + (Wt - Wc) - Wt)


def ac3_bounce():
    section("3. AC #3: the penalty bounce (explicit.md#contact-in-m1 and #reference-values)")
    m, dt, V, t0, S = Fr(1, 10 ** 8), Fr(3, 10 ** 7), Fr(1000), Fr(1), Fr(1)
    print("  Inputs: m = 1e-8 t, Δt = 3e-7 s (constant), V = 1000 mm/s from the start (tr = 0), "
          "t0 = 1 mm, S = 1 mm (any S >= 0.003 mm gives the same), 30 steps.")
    r = bounce(m, dt, V, t0, S, 30, Fr(0))
    show("k = 0.1 m/Δt²", r["k"], "N/mm", 20)
    show("force at g = -0.001 mm", r["k"] * Fr(1, 1000), "N", 20)
    contact_steps = [row[0] for row in r["rows"] if row[4] < 0]
    print(f"  steps n with g_n < 0 (a contact force at x_n): {contact_steps}")
    print("  n, gap g_n (mm), force (N), v_n (mm/s):")
    for row in r["rows"][:12]:
        print(f"    {row[0]:2d}  {num(row[4], 17):>24}  {num(row[5], 17):>24}  {num(row[6], 17):>24}")
    ratio = r["v"] / V
    show("v_final / V", ratio, "", 25)
    show("Wtool", r["Wt"], "N mm", 25)
    show("Wc", r["Wc"], "N mm", 25)
    show("Ekin after the separation", r["Ek"], "N mm", 25)
    show("Ec = Wtool - Wc", r["Ec"], "N mm", 25)
    show("Ebal = Ekin + Ec - (Ekin(0) + Wtool)", r["Ebal"], "N mm", 25)
    show("Ec / Wtool", r["Ec"] / r["Wt"], "", 20)

    theta = mp.acos(1 - M(Fr(1, 10)) / 2)  # contact phase: g_{n+1} = (2 - kΔt²/m) g_n - g_{n-1}
    n_contact = int(mp.floor(mp.pi / theta))
    closed_ratio = 1 - mp.cos((n_contact + mp.mpf(1) / 2) * theta) / mp.cos(theta / 2)
    print(f"  Closed form: cos θ = 1 - kΔt²/(2m) = 0.95, θ = {num(theta, 20)}; g_n = -VΔt sin(nθ)/"
          f"sin θ while in contact, so the contact lasts floor(π/θ) = {n_contact} steps and "
          "v_final/V = 1 - cos((N + 1/2)θ)/cos(θ/2).")
    show("  v_final / V (closed form)", closed_ratio, "", 25)
    check(contact_steps == list(range(1, n_contact + 1)),
          "the loop has contact at exactly the steps n = 1..floor(π/θ) of the closed form")
    compare(n_contact == 9, "contact for 9 steps")
    check(all(abs(M(row[4]) + M(V * dt) * mp.sin(row[0] * theta) / mp.sin(theta)) < mp.mpf(10) ** -40
              for row in r["rows"][:11]),
          "the loop's gaps g_0..g_10 equal -VΔt sin(nθ)/sin θ")
    check(abs(M(ratio) - closed_ratio) < mp.mpf(10) ** -40,
          "the loop's v_final/V equals the closed form")
    check(r["Wt"] == m * V * r["v"], "Wtool = m V v_final exactly (impulse times the wall speed)")
    check(r["Ek"] == r["Wc"] and r["Ebal"] == 0, "after the separation Ekin = Wc and Ebal = 0, exactly")
    compare(within_printed(ratio, "2.0048668310") and within_printed(r["Wt"] * 1, "0.02004866831"),
          "v_final = 2.0048668310 V and Wtool = 0.02004866831 N mm, as the task prints them")
    compare(err(r["Ec"], M("-4.879e-5")) < 1e-3, "Ec = -4.879e-5 N mm within 1e-3 relative")
    print(f"  continuous limit (an elastic bounce off the moving wall): 2V and 2 m V² = "
          f"{num(2 * m * V * V, 6)} N mm")
    r2 = bounce(Fr(2, 10 ** 8), Fr(1, 10 ** 7), Fr(500), Fr(1), Fr(1), 30, Fr(0))
    check(r2["v"] / Fr(500) == ratio,
          "with m = 2e-8 t, Δt = 1e-7 s and V = 500 mm/s the ratio is the same, exactly: it "
          "depends on kΔt²/m = 0.1 alone")
    rows = r["rows"]
    t_sep = rows[10][1]
    print(f"  the tool must still move at V at t_10 = {num(t_sep, 6)} s, the first step after "
          f"the contact: S >= V t_10 = {num(V * t_sep, 6)} mm")
    rf = bounce(1e-8, 3e-7, 1000.0, 1.0, 1.0, 30, 0.0)
    print(f"  f64 loop: v_final/V = {rf['v'] / 1000.0!r}, Wtool = {rf['Wt']!r} N mm, "
          f"Wc = {rf['Wc']!r} N mm, Ekin = {rf['Ek']!r} N mm, Ec = {rf['Ec']!r} N mm")
    print(f"    errors: v_final {num(err(rf['v'], r['v']), 3)}, Wtool {num(err(rf['Wt'], r['Wt']), 3)}"
          f", Ec {num(err(rf['Ec'], r['Ec']), 3)}; Ekin against Wc {num(err(rf['Ek'], rf['Wc']), 3)}")
    check(err(rf["v"], r["v"]) < 1e-12 and err(rf["Wt"], r["Wt"]) < 1e-12
          and err(rf["Ek"], rf["Wc"]) < 1e-13,
          "in f64 the loop meets 1e-9 for v and Wtool, and Ekin = Wc within 1e-12, with margin")
    return r


# --------------------------------------------------------------------------------------------
# 4. AC #4: the clamped elastic plate (R-EXP-01)
# --------------------------------------------------------------------------------------------


def flat_quad(xy):
    """shell.md "Area and B" and the hourglass vector for a flat element in the XY plane whose
    side 1-2 runs along +X, so that its frame is the identity (shell.md "Corotational frame")."""
    xc = xy.mean(axis=0)
    xh, yh = xy[:, 0] - xc[0], xy[:, 1] - xc[1]
    two_a = (xh[2] - xh[0]) * (yh[3] - yh[1]) - (xh[3] - xh[1]) * (yh[2] - yh[0])  # 2A
    b1 = np.array([yh[1] - yh[3], yh[2] - yh[0], yh[3] - yh[1], yh[0] - yh[2]]) / two_a  # B1I
    b2 = np.array([xh[3] - xh[1], xh[0] - xh[2], xh[1] - xh[3], xh[2] - xh[0]]) / two_a  # B2I
    h = np.array([1.0, -1.0, 1.0, -1.0])
    tau = h - (h @ xh) * b1 - (h @ yh) * b2  # τI = hI - (hJ x̂J) B1I - (hJ ŷJ) B2I
    return two_a / 2, b1, b2, tau, np.sum(b1 ** 2 + b2 ** 2)  # A, B1, B2, τ, BB


def elastic_c(E, nu):
    """material.md "Elasticity": plane stress, engineering shear strain."""
    return E / (1 - nu ** 2) * np.array([[1, nu, 0], [nu, 1, 0], [0, 0, (1 - nu) / 2]])


class BendingElement:
    """The BT element of shell.md for small transverse motion of a flat element: DOFs (w, θx, θy)
    per node. Membrane and drilling DOFs decouple from these on a flat element (zw = 0)."""

    def __init__(self, xy, t, E, nu, kappa, rb, rw):
        A, b1, b2, tau, bb = flat_quad(xy)
        self.A, self.b1, self.b2, self.tau, self.t, self.kappa = A, b1, b2, tau, t, kappa
        self.C, self.G = elastic_c(E, nu), E / (2 * (1 + nu))
        self.CB = rb * E * t ** 3 * A * bb / 192  # Qᴮα += Δt · rb E t³ A BB/192 · q̇ᴮα
        self.CW = rw * kappa * self.G * t ** 3 * bb / 12  # Qᵂ += Δt · rw κ G t³ BB/12 · q̇ᵂ
        Bk, Bs = np.zeros((3, 12)), np.zeros((2, 12))
        Tw, Tx, Ty = np.zeros(12), np.zeros(12), np.zeros(12)
        for i in range(4):
            w, tx, ty = 3 * i, 3 * i + 1, 3 * i + 2
            Bk[0, ty] += b1[i]  # κ̇11 = B1I θ̂yI
            Bk[1, tx] -= b2[i]  # κ̇22 = -B2I θ̂xI
            Bk[2, ty] += b2[i]  # κ̇12 = B2I θ̂yI - B1I θ̂xI
            Bk[2, tx] -= b1[i]
            Bs[0, w] += b1[i]  # γ̇31 = B1I v̂zI + (1/4) Σ θ̂yI
            Bs[0, ty] += 0.25
            Bs[1, w] += b2[i]  # γ̇23 = B2I v̂zI - (1/4) Σ θ̂xI
            Bs[1, tx] -= 0.25
            Tw[w], Tx[tx], Ty[ty] = tau[i], tau[i], tau[i]  # q̇ᵂ = τI v̂zI, q̇ᴮα = τI θ̂αI
        self.Bk, self.Bs, self.Tw, self.Tx, self.Ty = Bk, Bs, Tw, Tx, Ty

    def stiffness(self):
        """From the strain energy that shell.md's internal power implies:
        U = A (t³/24) κᵀCκ + A κ t G (γ31² + γ23²)/2 + CB (qBx² + qBy²)/2 + CW qW²/2."""
        A, t = self.A, self.t
        return (A * t ** 3 / 12 * self.Bk.T @ self.C @ self.Bk
                + A * self.kappa * t * self.G * self.Bs.T @ self.Bs
                + self.CB * (np.outer(self.Tx, self.Tx) + np.outer(self.Ty, self.Ty))
                + self.CW * np.outer(self.Tw, self.Tw))

    def force(self, q, nip=3):
        """The force path of shell.md for the displacement q applied in one step from a zero
        state (Δt = 1, velocities q): layer update, resultants, nodal and hourglass forces."""
        kap, gam = self.Bk @ q, self.Bs @ q
        zeta, wts = np.polynomial.legendre.leggauss(nip)
        t, A, kappa = self.t, self.A, self.kappa
        m = np.zeros(3)
        for zk, wk in zip(zeta, wts):
            sig = self.C @ (zk * t / 2 * kap)  # Δε_k = Δt (Dᵐ + ẑk κ̇) with Dᵐ = 0, ẑk = ζk t/2
            m += -(t ** 2 / 4) * wk * zk * sig  # m̂αβ = -(t²/4) Σk wk ζk σαβ,k
        f31, f23 = t * self.G * gam[0], t * self.G * gam[1]  # f̂31 = t σ31, σ31 = G Δt γ̇31
        qw, qbx, qby = self.CW * (self.Tw @ q), self.CB * (self.Tx @ q), self.CB * (self.Ty @ q)
        f = np.zeros(12)
        for i in range(4):
            b1, b2, ti = self.b1[i], self.b2[i], self.tau[i]
            f[3 * i] = A * kappa * (b1 * f31 + b2 * f23) + ti * qw  # f̂zI (+ τI Qᵂ)
            f[3 * i + 1] = A * (b2 * m[1] + b1 * m[2] - kappa * f23 / 4) + ti * qbx  # m̂xI
            f[3 * i + 2] = -A * (b1 * m[0] + b2 * m[2] - kappa * f31 / 4) + ti * qby  # m̂yI
        return f


def clamped_plate_ritz(n=7):
    """The clamped square thin plate (side 1, D = 1, ρt = 1) by Ritz with the trial functions
    ξ²(1 - ξ)² P_i(2ξ - 1) in x and y: returns ω a² √(ρt/D) of the fundamental mode. With w
    clamped, the energy is D ∫∫ (w_xx² + w_yy² + 2 w_xy²), free of ν (Leissa 1969)."""
    P = np.polynomial.Polynomial
    xi = P([0.0, 1.0])
    base = xi ** 2 * (1 - xi) ** 2
    phis = [base * np.polynomial.legendre.Legendre.basis(i).convert(kind=P)(2 * xi - 1)
            for i in range(n)]

    def integral(p):
        q = p.integ()
        return q(1.0) - q(0.0)

    a0 = np.array([[integral(p * q) for q in phis] for p in phis])
    a1 = np.array([[integral(p.deriv() * q.deriv()) for q in phis] for p in phis])
    a2 = np.array([[integral(p.deriv(2) * q.deriv(2)) for q in phis] for p in phis])
    K = np.kron(a2, a0) + np.kron(a0, a2) + 2 * np.kron(a1, a1)
    Mm = np.kron(a0, a0)
    Li = np.linalg.inv(np.linalg.cholesky(Mm))
    return math.sqrt(np.linalg.eigvalsh(Li @ K @ Li.T)[0])


def plate_run(K, mvec, v0, dt, nsteps):
    """explicit.md's loop on the linear model M a = -K u, with the energies of "Energies":
    Ekin from whole-step velocities, Wint by the trapezoidal rule."""
    u = np.zeros_like(v0)
    v = v0.copy()
    fint = K @ u
    a = -fint / mvec
    ek0 = 0.5 * np.sum(mvec * v * v)
    wint = 0.0
    out = dict(max_dev=0.0, max_bal=0.0, max_ident=0.0, min_dev=0.0, ek_min=ek0,
               first_bal_1e3=None, steps_bal_1e3=0, max_bal_step=0)
    for n in range(nsteps):
        vh = v + dt / 2 * a  # step 2
        du = dt * vh
        u = u + du  # step 4
        fint1 = K @ u  # step 5
        a = -fint1 / mvec  # step 8
        v = vh + dt / 2 * a  # step 9
        wint += 0.5 * np.dot(fint + fint1, du)  # ΔWint = ½ (fint_n + fint_{n+1})·Δu
        fint = fint1
        ek = 0.5 * np.sum(mvec * v * v)
        ebal = ek + wint - ek0  # Ebal = Ekin + Eint + Ehg - Ekin(0), Eint + Ehg = Wint
        ident = dt * dt / 8 * np.sum(fint1 * fint1 / mvec)
        bal = abs(ebal) / max(ek, wint)  # the balance error (Wtool = 0)
        out["max_dev"] = max(out["max_dev"], ebal / ek0)
        out["min_dev"] = min(out["min_dev"], ebal / ek0)
        if bal > out["max_bal"]:
            out["max_bal"], out["max_bal_step"] = bal, n + 1
            out["at_max_bal"] = (ek / ek0, wint / ek0, ebal / ek0)
        if bal > 1e-3:
            out["steps_bal_1e3"] += 1
            out["first_bal_1e3"] = out["first_bal_1e3"] or n + 1
        out["max_ident"] = max(out["max_ident"], abs(ebal - ident) / ek0)
        out["ek_min"] = min(out["ek_min"], ek)
    out["ek0"] = ek0
    return out


def kirchhoff_rates(vz, dvdx, dvdy):
    """Angular velocities that make the transverse shear rates of a smooth field zero:
    γ̇31 = ∂v_z/∂x + ω_y = 0 and γ̇23 = ∂v_z/∂y - ω_x = 0 (shell.md, "Velocity strains")."""
    return dvdy, -dvdx


def ac4_plate():
    section("4. AC #4: the clamped elastic 8 x 8 plate (explicit.md#energies, R-EXP-01)")
    E, nu, rho, t0 = 207000.0, 0.28, 7.85e-9, 1.0
    kappa, rb, rw = 5.0 / 6.0, 0.05, 0.05
    W, nx = 10.0, 8
    print("  Inputs: 10 x 10 mm, 8 x 8 elements, t 1 mm, NIP 3, E 207000 MPa, ν 0.28, "
          "ρ 7.85e-9 t/mm³, κ 5/6, rb = rw = 0.05 (SPEC.md), boundary nodes clamped (six DOFs), "
          "v_z = 100 sin(πx/10) sin(πy/10) mm/s.")
    nodes = np.array([[W * (i / nx), W * (j / nx)] for j in range(nx + 1) for i in range(nx + 1)])
    elems = [[j * (nx + 1) + i, j * (nx + 1) + i + 1, (j + 1) * (nx + 1) + i + 1,
              (j + 1) * (nx + 1) + i] for j in range(nx) for i in range(nx)]
    nn = len(nodes)
    c = math.sqrt(E / (rho * (1 - nu ** 2)))  # shell.md#time-step
    K = np.zeros((3 * nn, 3 * nn))
    mvec = np.zeros(3 * nn)
    dte_min = math.inf
    worst_force = 0.0
    rng = np.random.default_rng(1)
    for e in elems:
        xy = nodes[e]
        el = BendingElement(xy, t0, E, nu, kappa, rb, rw)
        ke = el.stiffness()
        q = rng.standard_normal(12)
        worst_force = max(worst_force, np.max(np.abs(el.force(q) - ke @ q)) / np.max(np.abs(ke @ q)))
        dofs = [3 * n + c_ for n in e for c_ in range(3)]
        K[np.ix_(dofs, dofs)] += ke
        A0 = el.A
        me = rho * t0 * A0  # shell.md: me = ρ t0 A0, a quarter to each node
        alpha = max(t0 ** 2 / 12, A0 / 8)  # αe = max(t0²/12, A0/8)
        for n in e:
            mvec[3 * n] += me / 4
            mvec[3 * n + 1] += alpha * me / 4
            mvec[3 * n + 2] += alpha * me / 4
        lmax = max(np.linalg.norm(xy[(i + 1) % 4] - xy[i]) for i in range(4))
        dte_min = min(dte_min, (A0 / lmax) / c)  # Δte = Ls/c, Ls = A/max LI
    check(worst_force < 1e-13, f"shell.md's nodal-force formulas give K q (largest relative "
                               f"difference {worst_force:.2e}): the stiffness is consistent with "
                               "the internal power")
    check(np.allclose(K, K.T, rtol=0, atol=1e-12 * np.max(np.abs(K))), "K is symmetric")
    a_el = W / nx
    me = rho * t0 * a_el ** 2
    show("element mass me = ρ t0 A0", me, "t")
    show("interior nodal mass", me, "t")
    show("interior nodal rotary inertia (αe = A0/8 = 0.1953125 mm²)", me * a_el ** 2 / 8, "t mm²")
    show("wave speed c = √(E/(ρ(1 - ν²)))", c, "mm/s")
    show("Δte = Ls/c (Ls = 1.25 mm)", dte_min, "s")
    dt02, dt09 = 0.2 * dte_min, 0.9 * dte_min
    show("Δt at the factor 0.2", dt02, "s")
    show("Δt at the factor 0.9", dt09, "s")
    show("time of 5000 steps at 0.2", 5000 * dt02, "s")

    free_nodes = [j * (nx + 1) + i for j in range(1, nx) for i in range(1, nx)]
    free = [3 * n + c_ for n in free_nodes for c_ in range(3)]
    Kf, mf = K[np.ix_(free, free)], mvec[free]
    vz = np.array([100 * math.sin(math.pi * x / 10) * math.sin(math.pi * y / 10) for x, y in nodes])
    ek0_all = 0.5 * np.sum(mvec[0::3] * vz ** 2)
    v0 = np.zeros(len(free))
    v0[0::3] = vz[free_nodes]
    ek0 = 0.5 * np.sum(mf * v0 ** 2)
    show("Ekin(0) = ½ Σ m v² over all nodes", ek0_all, "N mm")
    show("Ekin(0) over the free nodes", ek0, "N mm")
    closed = 0.5 * rho * t0 * a_el ** 2 * 100 ** 2 * 4 ** 2  # Σ_{i=1..7} sin²(iπ/8) = 4
    check(abs(ek0 - closed) <= 1e-15 * closed and abs(ek0_all - closed) <= 1e-14 * closed,
          f"Ekin(0) = ½ me 100² (Σ_i sin²(iπ/8))² = {closed!r} N mm, which is also "
          "½ ρ t0 ∫∫ v_z² dA = ½ ρ t0 100² · 25 mm²")

    msq = 1 / np.sqrt(mf)
    w2, psi = np.linalg.eigh(msq[:, None] * Kf * msq[None, :])
    omega = np.sqrt(np.maximum(w2, 0))
    print("  Linear BT plate (bending, transverse shear, bending and w-mode hourglass; "
          f"{len(free)} free DOFs):")
    print(f"    lowest ω: {', '.join(f'{w:.10e}' for w in omega[:6])} rad/s")
    show("    ω1", omega[0], "rad/s")
    show("    ω_max", omega[-1], "rad/s")
    show("    ω_max Δt at 0.2", omega[-1] * dt02)
    show("    ω_max Δt at 0.9", omega[-1] * dt09)
    w2_gen = np.sort(np.linalg.eigvals(np.linalg.solve(np.diag(mf), Kf)).real)
    check(abs(math.sqrt(w2_gen[0]) - omega[0]) < 1e-9 * omega[0],
          "a general eigenvalue routine on M⁻¹K gives the same ω1")
    lam_thin = clamped_plate_ritz()
    D = E * t0 ** 3 / (12 * (1 - nu ** 2))
    w_thin = lam_thin * math.sqrt(D / (rho * t0)) / W ** 2
    print(f"    thin plate (Ritz, 49 terms): ω a² √(ρt/D) = {lam_thin:.10f} (Leissa: 35.99), so "
          f"ω1 = {w_thin:.10e} rad/s for a = 10 mm; the BT plate is {omega[0] / w_thin:.4f} of it")
    check(abs(lam_thin - 35.99) < 0.01, "the Ritz value reproduces Leissa's 35.99")
    check(0.85 < omega[0] / w_thin < 1.05,
          "the BT plate's ω1 is within the few per cent that transverse shear (a/t = 10) and the "
          "coarse mesh explain")
    print("    (with 16 x 16 and 32 x 32 elements the same model gives ω a² √(ρt/D) = 32.63 and "
          "32.65: the BT plate converges to about 0.907 of the thin plate, the effect of "
          "transverse shear at a/t = 10)")
    compare(abs(omega[0] - 5.6e5) < 0.05e6,
            f"\"ω ≈ 5.6e5 rad/s\" is the thin-plate value ({w_thin:.3e}); the 8 x 8 BT plate has "
            f"ω1 = {omega[0]:.4e} rad/s")

    v0m = psi.T @ (np.sqrt(mf) * v0)  # modal velocities, M-orthonormal modes
    frac = v0m ** 2 / np.sum(v0m ** 2)
    h02 = omega * dt02
    contrib = frac * (h02 ** 2 / 4) / (1 - h02 ** 2 / 4)
    print(f"    share of Ekin(0) in mode 1: {frac[0]:.10f}; in the other modes: {1 - frac[0]:.3e}")
    print("    the modes that bound the deviation most at the factor 0.2 (share_k (h²/4)/(1 - h²/4)):")
    for k in np.argsort(-contrib)[:4]:
        phi = psi[:, k] * msq
        rot = (np.sum(mf[1::3] * phi[1::3] ** 2) + np.sum(mf[2::3] * phi[2::3] ** 2)) / np.sum(mf * phi ** 2)
        print(f"      mode {k + 1}: ω = {omega[k]:.4e} rad/s, ωΔt = {h02[k]:.4f}, share of Ekin(0) "
              f"{frac[k]:.4e}, bound {contrib[k]:.4e}, rotary share of its kinetic energy {rot:.3f}")
    print("    The initial field moves w only: it is not a bending mode, whose rotations follow "
          "the slopes, so a few per cent of Ekin(0) go into the highest modes, the rotations "
          "against the transverse shear (ω ≈ 6e6 rad/s, (ωΔt)²/4 ≈ 0.024 at the factor 0.2).")
    for factor, dt in ((0.2, dt02), (0.9, dt09)):
        h = omega * dt
        one_mode = (h[0] ** 2 / 4) / (1 - h[0] ** 2 / 4)
        bound = np.sum(frac * (h ** 2 / 4) / (1 - h ** 2 / 4))
        res = plate_run(Kf, mf, v0, dt, 5000)
        print(f"  Factor {factor}: Δt = {dt:.10e} s, ω1Δt = {h[0]:.10f}:")
        print(f"    (ω1Δt)²/4 = {h[0] ** 2 / 4:.10e}; mode 1 alone peaks at "
              f"(h²/4)/(1 - h²/4) = {one_mode:.10e}")
        print(f"    bound Σ_k share_k (h_k²/4)/(1 - h_k²/4) = {bound:.10e}")
        print(f"    5000 steps: largest (Ekin + Eint + Ehg - Ekin(0))/Ekin(0) = "
              f"{res['max_dev']:.10e}, smallest = {res['min_dev']:.3e}")
        ekr, wr, dr = res["at_max_bal"]
        print(f"    5000 steps: largest balance error |Ebal|/max(Ekin, Eint + Ehg) = "
              f"{res['max_bal']:.10e} at step {res['max_bal_step']} (Ekin = {ekr:.4f} Ekin(0), "
              f"Eint + Ehg = {wr:.4f} Ekin(0))")
        print(f"    balance error above 1e-3: first at step {res['first_bal_1e3']}, in "
              f"{res['steps_bal_1e3']} of the 5000 steps")
        check(res["max_ident"] < 1e-12,
              "Ekin + Wint - Ekin(0) equals (Δt²/8) fᵀM⁻¹f at every step (the step identity of "
              f"steps 2 and 9 with the trapezoidal work; largest difference {res['max_ident']:.1e})")
        check(res["min_dev"] > -1e-12 and one_mode * frac[0] * 0.99 < res["max_dev"] <= bound * (1 + 1e-9),
              "the deviation is never negative and lies between mode 1's peak and the modal bound")
        if factor == 0.2:
            compare(res["max_dev"] < 1e-3,
                    f"Ekin + Eint + Ehg within 1e-3 relative of Ekin(0) over 5000 steps (largest "
                    f"{res['max_dev']:.3e})")
            compare(res["max_bal"] < 1e-3,
                    f"AC #4: balance error below 1e-3 at every step (largest {res['max_bal']:.3e}, "
                    f"above 1e-3 from step {res['first_bal_1e3']} on, in {res['steps_bal_1e3']} of "
                    "5000 steps)")
            compare(abs(h[0] ** 2 / 4 - 1.7e-4) < 0.05e-4,
                    f"\"(ωΔt)²/4 = 1.7e-4 at 0.2\": {h[0] ** 2 / 4:.3e} with the BT plate's ω1, and "
                    "the deviation is set by the highest modes, not by mode 1")
        else:
            compare(abs(h[0] ** 2 / 4 - 3.4e-3) < 0.1e-3,
                    f"\"(ωΔt)²/4 = 3.4e-3 at 0.9\": {h[0] ** 2 / 4:.3e} with the BT plate's ω1")

    print("  For the orchestrator's decision only (not AC #4 as written): the same 5000 steps with "
          "other starts or factors; largest deviation and largest balance error:")
    xs, ys = nodes[free_nodes, 0], nodes[free_nodes, 1]
    k_ = math.pi / 10
    sx, sy, cx, cy = np.sin(k_ * xs), np.sin(k_ * ys), np.cos(k_ * xs), np.cos(k_ * ys)
    shapes = {
        "sin sin, w only": (100 * sx * sy, None),
        "sin sin with Kirchhoff rotation rates": (100 * sx * sy,
                                                  kirchhoff_rates(None, 100 * k_ * cx * sy,
                                                                  100 * k_ * sx * cy)),
        "sin² sin², w only": (100 * sx ** 2 * sy ** 2, None),
        "sin² sin² with Kirchhoff rotation rates": (
            100 * sx ** 2 * sy ** 2,
            kirchhoff_rates(None, 100 * k_ * np.sin(2 * k_ * xs) * sy ** 2,
                            100 * k_ * sx ** 2 * np.sin(2 * k_ * ys))),
        "the discrete first mode": (None, None),
    }
    for factor in (0.2, 0.1):
        for name, (w, rates) in shapes.items():
            vv = np.zeros(len(free))
            if w is None:
                vv = msq * psi[:, 0]
                vv *= math.sqrt(ek0 / (0.5 * np.sum(mf * vv * vv)))
            else:
                vv[0::3] = w
                if rates is not None:
                    vv[1::3], vv[2::3] = rates
            res = plate_run(Kf, mf, vv, factor * dte_min, 5000)
            print(f"    factor {factor}, {name}: deviation {res['max_dev']:.3e}, balance error "
                  f"{res['max_bal']:.3e}")


# --------------------------------------------------------------------------------------------
# 5. AC #6: the free square's dilatation mode
# --------------------------------------------------------------------------------------------


def membrane_square(a, t, E, nu, rm):
    """The one-point membrane stiffness of shell.md for a square (u, v per node): A t BmᵀCBm and
    the membrane hourglass CM (τ τᵀ) in x and y, CM = rm E t A BB/8."""
    xy = np.array([[0, 0], [a, 0], [a, a], [0, a]], dtype=float)
    A, b1, b2, tau, bb = flat_quad(xy)
    Bm = np.zeros((3, 8))
    Bm[0, 0::2], Bm[1, 1::2] = b1, b2  # Dᵐ = (B1I v̂xI, B2I v̂yI, B2I v̂xI + B1I v̂yI)
    Bm[2, 0::2], Bm[2, 1::2] = b2, b1
    CM = rm * E * t * A * bb / 8
    tx, ty = np.zeros(8), np.zeros(8)
    tx[0::2], ty[1::2] = tau, tau
    return A * t * Bm.T @ elastic_c(E, nu) @ Bm + CM * (np.outer(tx, tx) + np.outer(ty, ty))


def dilatation_run(factor, rate, nsteps, a=1.0, t0=1.0, E=207000.0, nu=0.28, rho=7.85e-9,
                   sigy=1e6, trajectory=None):
    """A free square in pure dilatation, x_I = r x_I(0) about its centroid, through explicit.md's
    loop. For this motion shell.md reduces to: Δε11 = Δε22 = (r_{n+1} - r_n)/r_{n+1/2} (rates at
    the midpoint), Δσ11 = Δσ22 = E/(1 - ν) Δε until σ̄ = |σ| reaches σy, then the equibiaxial
    return of material.md (σ = ±σy, Δγ = (|σ*|/σy - 1)/c1, c1 = E/(3(1 - ν))); Δε33 =
    -(ν/E)(Δσ11 + Δσ22) - Δγ (σ11 + σ22)/3, t_{n+1} = t_n exp(Δε33); the nodal force
    A (B1I f̂11) with f̂11 = t σ gives r'' = -4 r t σ/(ρ t0 a²); Ls = a|r|. Returns the outcome;
    appends r_1, r_2, ... to the list trajectory if one is given."""
    c = math.sqrt(E / (rho * (1 - nu * nu)))
    c1 = E / (3 * (1 - nu))
    r, rd, sig, t, rdd = 1.0, rate, 0.0, t0, 0.0  # v_I = rate (x_I - x̄), stress-free
    dt = factor * a * abs(r) / c  # Δt_{1/2} = factor · min Δte(x0)
    dt1 = dt
    peak = 0.0
    yielded = None
    for n in range(nsteps):
        rdh = rd + dt / 2 * rdd  # step 2
        r1 = r + dt * rdh  # step 4
        rmid = (r + r1) / 2
        deps = (r1 - r) / rmid  # step 5: Δε = Δt D at x_{n+1/2}
        trial = sig + E / (1 - nu) * deps
        dgam = 0.0
        sig1 = trial
        if abs(trial) > sigy:  # material.md, steps 3 to 5, for σ11 = σ22
            dgam = (abs(trial) / sigy - 1) / c1
            sig1 = math.copysign(sigy, trial)
            yielded = yielded or n + 1
        de33 = -(nu / E) * 2 * (sig1 - sig) - dgam * 2 * sig1 / 3
        t1 = t * math.exp(de33)
        rdd1 = -4 * r1 * t1 * sig1 / (rho * t0 * a * a)  # step 8
        dt_next = factor * a * abs(r1) / c  # step 6
        if not math.isfinite(rdd1):
            return ("non-finite acceleration", n + 1, peak, yielded)
        if dt_next < 0.01 * dt1:
            return ("time step below 1 % of the first", n + 1, peak, yielded)
        rd1 = rdh + dt / 2 * rdd1  # step 9
        r, rd, rdd, sig, t, dt = r1, rd1, rdd1, sig1, t1, dt_next
        peak = max(peak, abs(r - 1))
        if trajectory is not None:
            trajectory.append(r)
    return ("no failure", nsteps, peak, yielded)


def plane_stress_return(sig_n, deps, E, nu, sigy):
    """material.md "Return mapping", steps 1 to 5, for von Mises with a flat table (σy constant,
    H = 0). F(Δγ) = 0 is solved by bisection to the last bit; the theory's safeguarded Newton
    finds the same root, which is unique."""
    trial = sig_n + elastic_c(E, nu) @ deps  # step 1: σ* = σn + C Δε
    if math.sqrt(trial[0] ** 2 - trial[0] * trial[1] + trial[1] ** 2 + 3 * trial[2] ** 2) <= sigy:
        return trial, 0.0, -(nu / E) * (trial[0] - sig_n[0] + trial[1] - sig_n[1])  # step 2
    r2 = math.sqrt(2.0)
    a1s, a2s, a3s = (trial[0] + trial[1]) / r2, (trial[1] - trial[0]) / r2, trial[2]  # step 3
    c1, c2 = E / (3 * (1 - nu)), E / (1 + nu)  # c1 = E/(3(1 - ν)), c2 = 2G

    def parts(dg):
        return a1s / (1 + c1 * dg), a2s / (1 + c2 * dg), a3s / (1 + c2 * dg)

    def F(dg):  # F = ξ/2 - σy²/3, ξ = a1²/3 + a2² + 2 a3²
        a1, a2, a3 = parts(dg)
        return (a1 * a1 / 3 + a2 * a2 + 2 * a3 * a3) / 2 - sigy ** 2 / 3

    lo, hi = 0.0, 1e-12
    while F(hi) > 0:
        lo, hi = hi, 2 * hi
    while True:
        mid = (lo + hi) / 2
        if mid in (lo, hi):
            break
        lo, hi = (mid, hi) if F(mid) > 0 else (lo, mid)
    a1, a2, a3 = parts(hi)
    sig = np.array([(a1 - a2) / r2, (a1 + a2) / r2, a3])  # step 4
    de33 = -(nu / E) * (sig[0] - sig_n[0] + sig[1] - sig_n[1]) - hi * (sig[0] + sig[1]) / 3  # 5
    return sig, hi, de33


def inplane_geometry(x):
    """shell.md "Corotational frame", "Area and B", the hourglass vector, "Time step" and
    "Element validity" for an element whose nodes x (4 x 2) lie in the XY plane."""
    r31, r42, r21 = x[2] - x[0], x[3] - x[1], x[1] - x[0]
    e3 = 1.0 if r31[0] * r42[1] - r31[1] * r42[0] > 0 else -1.0  # ê3 = s3/|s3|, s3 = r31 × r42
    e1 = r21 / math.hypot(r21[0], r21[1])  # s1 = r21 in the plane, ê1 = s1/|s1|
    e2 = e3 * np.array([-e1[1], e1[0]])  # ê2 = ê3 × ê1
    d = x - x.mean(axis=0)
    A, b1, b2, tau, bb = flat_quad(np.column_stack([d @ e1, d @ e2]))
    lmax = max(math.hypot(*(x[(i + 1) % 4] - x[i])) for i in range(4))
    jac = []
    for i in range(4):  # JI = ((x_{I+1} - xI) × (x_{I-1} - xI)) · ê3
        p, q = x[(i + 1) % 4] - x[i], x[(i - 1) % 4] - x[i]
        jac.append(e3 * (p[0] * q[1] - p[1] * q[0]))
    return dict(e1=e1, e2=e2, A=A, b1=b1, b2=b2, tau=tau, bb=bb, Ls=A / lmax, jac=jac)


def inplane_element_run(factor, rate, nsteps, perturb=0.0, corner=(0.0, 0.0), a=1.0, t0=1.0,
                        E=207000.0, nu=0.28, rho=7.85e-9, rm=0.05, sigy=1e6, seed=1):
    """One free square through explicit.md's loop with the membrane part of shell.md's element in
    general form: frame and B at x_{n+1/2} for the rates, the material update (σy = 1e6 MPa,
    flat), the membrane hourglass resultants, the forces with A, B and τ at x_{n+1}, the time
    step from the current geometry and the failure checks. The motion stays in the plane, so
    the bending, transverse shear and rotations stay zero. The start is v_I = rate (x_I - x̄),
    plus perturb · rate · a times seeded normal numbers. Returns (outcome, step, first step
    that yields, [(√A/a, σ11 - σ22) per step])."""
    c = math.sqrt(E / (rho * (1 - nu * nu)))
    x = np.array([[0, 0], [a, 0], [a, a], [0, a]], dtype=float) + np.array(corner, dtype=float)
    v = rate * (x - x.mean(axis=0))
    if perturb:
        v = v + perturb * rate * a * np.random.default_rng(seed).standard_normal((4, 2))
    m = rho * t0 * a * a / 4  # shell.md: me/4 per node
    sig, t, Q, acc = np.zeros(3), t0, np.zeros(2), np.zeros((4, 2))
    dt = factor * inplane_geometry(x)["Ls"] / c  # Δt_{1/2}
    dt1 = dt
    first_yield, hist = None, []
    with np.errstate(all="ignore"):
        for n in range(nsteps):
            vh = v + dt / 2 * acc  # step 2
            x1 = x + dt * vh  # step 4
            gm = inplane_geometry((x + x1) / 2)  # step 5: rates at x_{n+1/2}
            vx, vy = vh @ gm["e1"], vh @ gm["e2"]
            D = np.array([gm["b1"] @ vx, gm["b2"] @ vy, gm["b2"] @ vx + gm["b1"] @ vy])
            sig1, dg, de33 = plane_stress_return(sig, dt * D, E, nu, sigy)
            if dg > 0 and first_yield is None:
                first_yield = n + 1
            cm = rm * E * t * gm["A"] * gm["bb"] / 8  # Qᴹα += Δt · rm E t A BB/8 · q̇ᴹα, t = tn
            Q = Q + dt * cm * np.array([gm["tau"] @ vx, gm["tau"] @ vy])
            t1 = t * math.exp(de33)  # t_{n+1} = tn exp(Δε33)
            g1 = inplane_geometry(x1)  # forces at x_{n+1}, resultants with t_{n+1}
            f11, f22, f12 = t1 * sig1
            fx = g1["A"] * (g1["b1"] * f11 + g1["b2"] * f12) + g1["tau"] * Q[0]
            fy = g1["A"] * (g1["b2"] * f22 + g1["b1"] * f12) + g1["tau"] * Q[1]
            acc1 = -(np.outer(fx, g1["e1"]) + np.outer(fy, g1["e2"])) / m  # step 8
            dt_next = factor * g1["Ls"] / c  # step 6
            hist.append((math.sqrt(abs(g1["A"])) / a, sig1[0] - sig1[1]))
            if not np.all(np.isfinite(acc1)):
                return "non-finite acceleration", n + 1, first_yield, hist
            if min(g1["jac"]) <= 0:
                return "corner Jacobian <= 0", n + 1, first_yield, hist
            if dt_next < 0.01 * dt1:
                return "time step below 1 % of the first", n + 1, first_yield, hist
            v = vh + dt / 2 * acc1  # step 9
            x, acc, sig, t, dt = x1, acc1, sig1, t1, dt_next
    return "no failure", nsteps, first_yield, hist


def ac6_single_square():
    section("5. AC #6: a single free square in its dilatation mode (explicit.md#central-differences)")
    E, nu, rho = 207000.0, 0.28, 7.85e-9
    c = math.sqrt(E / (rho * (1 - nu ** 2)))
    w_ls_c = 2 * mp.sqrt(1 + M("0.28"))  # explicit.md: ω = 2√(1 + ν) c/Ls
    show("ω Ls/c = 2√(1 + ν)", w_ls_c, "", 20)
    Km = membrane_square(1.0, 1.0, E, nu, 0.05)
    m_node = rho * 1.0 * 1.0 / 4
    wm = np.sqrt(np.maximum(np.linalg.eigvalsh(Km / m_node), 0))
    check(abs(wm[-1] * 1.0 / c - float(w_ls_c)) < 1e-12,
          f"the highest eigenvalue of the square's membrane stiffness (rm = 0.05) gives ω Ls/c = "
          f"{wm[-1] / c:.15f}: the dilatation mode")
    print(f"    the other membrane modes, ω Ls/c: {', '.join(f'{w / c:.6f}' for w in wm[3:-1])}")
    for t in (1.0, 0.5, 0.1):
        el = BendingElement(np.array([[0, 0], [1, 0], [1, 1], [0, 1]], dtype=float), t, E, nu,
                            5 / 6, 0.05, 0.05)
        me = rho * t * 1.0
        alpha = max(t * t / 12, 1.0 / 8)
        mb = np.tile([me / 4, alpha * me / 4, alpha * me / 4], 4)
        s = 1 / np.sqrt(mb)
        wb = np.sqrt(np.maximum(np.linalg.eigvalsh(s[:, None] * el.stiffness() * s[None, :]), 0))
        print(f"    bending, transverse shear and rotation modes of a 1 mm square, t = {t:g} mm: "
              f"highest ω Ls/c = {wb[-1] / c:.10f}")
        check(wb[-1] / c < float(w_ls_c), f"t = {t:g} mm: below the dilatation mode")
    for factor in (0.79, 0.9):
        h = factor * w_ls_c
        print(f"  factor {factor}: ωΔt = {num(h, 17)}")
        if h < 2:
            theta = mp.acos(1 - h * h / 2)
            amp = h / mp.sin(theta)
            print(f"    |λ| = 1 (complex roots), θ = {num(theta, 15)} rad per step; the "
                  f"displacement amplitude is ωΔt/sin θ = {num(amp, 15)} times v0/ω")
            check(abs(amp - 1 / mp.sqrt(1 - h * h / 4)) < mp.mpf(10) ** -40,
                  "ωΔt/sin θ = 1/√(1 - (ωΔt)²/4)")
        else:
            lam = larger_root(h * h)
            print(f"    |λ| = {num(lam, 17)} per step")
            for rate in (1.0, 100.0, 1e4):
                dt = factor / c
                n_linear = math.log(1 / (rate * dt) * float(lam + 1 / lam)) / math.log(float(lam))
                print(f"    v_I = ε̇ (x_I - x̄) with ε̇ = {rate:g} 1/s (a = 1 mm): the linear growth "
                      f"reaches a strain of 1 after about {n_linear:.0f} steps")
    print("  Large amplitudes (a = t0 = 1 mm, σy = 1e6 MPa flat): the general in-plane element "
          "(inplane_element_run) and, for the pure dilatation, the reduced model (dilatation_run):")
    traj = []
    dilatation_run(0.9, 100.0, 200, trajectory=traj)
    outcome, _, _, hist = inplane_element_run(0.9, 100.0, 50)
    worst = max(abs(h[0] - r) for h, r in zip(hist, traj)) if outcome == "no failure" else math.inf
    check(worst < 1e-6, f"factor 0.9, ε̇ = 100 1/s: over the first 50 steps the general element's "
                        f"√A/a equals the reduced model's r (largest difference {worst:.1e})")
    print(f"    the reduced model grows by |λ| per step until |r - 1| ≈ 0.2, then settles into a "
          f"period-2 cycle: r = {traj[-2]:.6f}, {traj[-1]:.6f} at steps 199 and 200, with Δt "
          f"alternating between {traj[-1]:.4f} and {traj[-2]:.4f} times the first and σ̄ far below "
          "1e6 MPa; alone it would never stop")
    _, _, _, hist = inplane_element_run(0.9, 100.0, 70)
    grow = (abs(hist[64][1]) / abs(hist[50][1])) ** (1 / 14) if len(hist) >= 65 else math.nan
    print(f"    in the general element that cycle is unstable: σ11 - σ22, seeded by round-off, grows "
          f"by about {grow:.3f} per step (steps 51 to 65), the in-plane deviatoric mode, whose "
          f"ωΔt = {0.9 * float(wm[-2] / c):.4f} at 0.9 lies near π/2, the half of the cycle's "
          "frequency, and throws the element out of it")
    rows = []
    for factor, nsteps in ((0.79, 10000), (0.9, 200)):
        cases = [(rate, 0.0, (0.0, 0.0)) for rate in (1.0, 100.0, 1e4)]
        if factor == 0.9:
            cases += [(rate, p, (0.0, 0.0)) for rate in (1.0, 100.0, 1e4) for p in (1e-12, 1e-6)]
            cases += [(rate, 0.0, corner) for corner in ((-0.5, -0.5), (10.0, -5.0))
                      for rate in (1.0, 100.0, 1e4)]
        for rate, pert, corner in cases:
            outcome, n, yielded, hist = inplane_element_run(factor, rate, nsteps, pert, corner)
            peak = max(abs(h[0] - 1) for h in hist)
            where = {(0.0, 0.0): "corner at the origin", (-0.5, -0.5): "centred on the origin",
                     (10.0, -5.0): "corner at (10, -5)"}[corner]
            print(f"    factor {factor}, ε̇ = {rate:g} 1/s, perturbation {pert:g}, {where}: "
                  f"{outcome} at step {n}; yields {'at step ' + str(yielded) if yielded else 'never'}"
                  f"; largest |√A/a - 1| {peak:.4e}")
            rows.append((factor, rate, outcome, n, peak))
    amp = float(1 / mp.sqrt(1 - (M("0.79") * w_ls_c) ** 2 / 4) / (w_ls_c * c))
    compare(all(o == "no failure" and abs(p - amp * r) < 0.02 * amp * r
                for f, r, o, n, p in rows if f == 0.79),
            "AC #6: at 0.79 the square stays bounded over 10000 steps (its largest |√A/a - 1| is "
            "the discrete amplitude ωΔt/sin θ · ε̇/ω to 2 %)")
    worst_n = max(n for f, r, o, n, p in rows if f == 0.9)
    compare(all(o != "no failure" and n <= 200 for f, r, o, n, p in rows if f == 0.9),
            f"AC #6: at 0.9 the run stops with an error within 200 steps (here at the latest at "
            f"step {worst_n}, after the deviatoric mode has grown from round-off)")


# --------------------------------------------------------------------------------------------
# 6. AC #7: the dome blank and the bounce's share
# --------------------------------------------------------------------------------------------


def ogrid(R, h):
    """mesh.md "Circle": the O-grid's node positions, keyed by ('s', i, j) and ('r', m, p)."""
    s = R / 2
    N = max(2, round_half_away((2 * s + math.pi * R / 2) / (2 * h)))
    Mr = max(1, round_half_away((R - s) / h))
    pos = {}
    for j in range(N + 1):
        for i in range(N + 1):
            pos[("s", i, j)] = (-s + 2 * s * (i / N), -s + 2 * s * (j / N))

    def square_point(p):
        b, k = divmod(p, N)
        ij = [(N, k), (N - k, N), (0, N - k), (k, 0)][b]
        return pos[("s",) + ij]

    for m in range(1, Mr + 1):
        for p in range(4 * N):
            sp = square_point(p)
            phi = -math.pi / 4 + p * math.pi / (2 * N)
            cp = (R * math.cos(phi), R * math.sin(phi))
            w = m / Mr
            pos[("r", m, p)] = ((1 - w) * sp[0] + w * cp[0], (1 - w) * sp[1] + w * cp[1])
    return N, Mr, pos


def ac7_dome(bounce_result):
    section("6. AC #7: the dome blank (mesh.md#circle) and the share of Wtool left in Ec")
    R, h = 25.0, 5.0
    N, Mr, pos = ogrid(R, h)
    nodes, elems = (N + 1) ** 2 + 4 * N * Mr, N * N + 4 * N * Mr
    print(f"  R 25 mm, h 5 mm: N = {N}, M = {Mr} ((R - s)/h = 2.5 rounds half away from zero to 3)")
    print(f"  nodes = (N + 1)² + 4NM = {nodes}, elements = N² + 4NM = {elems}")
    distinct = len({(round(x, 9), round(y, 9)) for x, y in pos.values()})
    check(elems == 108 and nodes == 121 and distinct == nodes,
          "108 elements, as the task says; 121 nodes, all at distinct positions")

    def rot(key):
        if key[0] == "s":
            return ("s", N - key[2], key[1])  # (i, j) -> (N - j, i)
        return ("r", key[1], (key[2] + N) % (4 * N))  # (m, p) -> (m, p + N mod 4N)

    worst = max(math.hypot(-pos[k][1] - pos[rot(k)][0], pos[k][0] - pos[rot(k)][1]) for k in pos)
    check(worst < 1e-13, f"a 90° rotation about the centre maps square node (i, j) onto "
                         f"(N - j, i) and ring node (m, p) onto (m, p + N mod 4N) (largest "
                         f"mismatch {worst:.1e} mm)")
    share = bounce_result["Ec"] / bounce_result["Wt"]
    show("Ec/Wtool after AC #3's bounce", share, "", 15)
    compare(abs(M(share) * 100 + M("0.24")) < M("0.005"), "about -0.24 % of Wtool, as the task says")


def main():
    sys.stdout.reconfigure(encoding="utf-8")  # Greek letters on a Windows console or pipe
    ac1_stroke()
    ac2_one_dof()
    r = ac3_bounce()
    ac4_plate()
    ac6_single_square()
    ac7_dome(r)
    print()
    if FINDINGS:
        print(f"{len(FINDINGS)} finding(s) for the orchestrator (the task differs from this "
              "script):")
        for f in FINDINGS:
            print(f"  - {f}")
    if FAILED:
        print(f"{len(FAILED)} check(s) FAILED:")
        for f in FAILED:
            print(f"  - {f}")
        sys.exit(1)
    print("All checks passed.")


if __name__ == "__main__":
    main()
