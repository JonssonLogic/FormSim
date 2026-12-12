# Planning research report: Material models, stress integration and formability (FLD)

> Written by a research subagent during the FormSim planning session (December 2026).
> Published by FS-003 with light edits: recommendations to compare against other simulation
> codes and course-specific details were removed. The report names commercial codes only for
> what their public documentation says. The plan's decisions are in SPEC.md, ARCHITECTURE.md
> and `docs/decisions/`; where they differ from this report, they win.
>
> "The course steel" is BH250 (E = 207000 MPa, ν = 0.28, R00 = 1.12, R45 = 0.88,
> R90 = 1.34), one of the course materials that FormSim's material library will publish.
> "The BH250 curve" is its tabulated hardening curve, from 286.57 MPa at εp = 0 to
> 545.21 MPa at εp = 0.5.

# Material modelling, stress integration and formability for the sheet-forming code: research report

Each claim is tagged by where it comes from:
- **[S]**: checked in a source during this session.
- **[C]**: computed by me with inline Python from the formulas given here, so it can be reproduced.
- **[J]**: my own judgement.

Notation: stresses are written as (σx, σy, τ) in the material axes, with x along the rolling direction (RD). Shear strain is engineering shear strain γ.

**Two gaps to know about first.** Commercial post-processors do not all document their FLC or zone logic publicly; sections 4 and 5 rebuild it from public documentation (LS-PrePost, Altair) and the literature. I also could not open the LS-DYNA keyword manual for MAT_036. Altair's theory page gives the same formulas.

---

## 1. Yield functions

**Recommendation [J]**
- **Phase 1:** Hill48 and Yld89. Yld89 matches *MAT_036. Yld89 with M=2 reproduces the r-calibrated Hill48 exactly [C], which gives a free cross-check.
- **Phase 2:** Yld2000-2d, mainly for aluminium. It needs biaxial data (σb, rb).
- **Skip or later:** BBC2005 (Banabic et al., IJP 21, 2005) needs the same 8 data as Yld2000-2d. Vegter (Vegter & van den Boogaard, IJP 22, 2006) needs plane-strain, shear and biaxial test points.

**Hill48**, normalised so that σ0 = 1 [S, Altair LAW78]:
- σ̄² = σx² − 2H·σxσy + (F+H)·σy² + 2N·τ²
- From r-values: G = 1/(1+r0), H = r0/(1+r0), F = H/r90, N = (F+G)(1+2r45)/2
- From yield stresses (I derived this): H = (1 + σ90⁻² − σb⁻²)/2, G = 1 − H, F = σ90⁻² − H, N = 2σ45⁻² − (F+G)/2
- Course steel [C]: 2H = 1.056604, F+H = 0.922557, 2N = 2.390031. This gives σ45/σ0 = 1.10838, σ90/σ0 = 1.04113, σb/σ0 = 1.07461.

**Yld89 as in *MAT_036** [S: Altair's theory page uses the same formulas as LS-DYNA]
- Φ = a|K1+K2|^M + a|K1−K2|^M + c|2K2|^M = 2σ̄^M
- K1 = (σx + hσy)/2
- K2 = √[((σx − hσy)/2)² + p²τ²]
- a = 2 − 2√[R00/(1+R00) · R90/(1+R90)]
- c = 2 − a
- h = √[R00/(1+R00) · (1+R90)/R90]
- **p** is the root of g(p) = 2M·σY^M / [(∂Φ/∂σx + ∂Φ/∂σy)·σ45] − 1 − R45 = 0.
  - Evaluate the derivatives at the 45° uniaxial yield state, σx = σy = τ = σ45/2.
  - Get σ45 from Φ = 2σY^M with σY = 1.
  - r45(p) increases monotonically with p [C], so bisection on p ∈ [0.5, 5] is safe.
- Exponent: M = 6 for bcc, 8 for fcc [S].

Yld89 gradient:
- Let s± = sign(K1 ± K2).
- ∂Φ/∂K1 = Ma·(s₊|K1+K2|^(M−1) + s₋|K1−K2|^(M−1))
- ∂Φ/∂K2 = Ma·(s₊|K1+K2|^(M−1) − s₋|K1−K2|^(M−1)) + 2Mc·|2K2|^(M−1)
- ∂K1/∂σ = (½, h/2, 0)
- ∂K2/∂σ = ((σx−hσy)/(4K2), −h(σx−hσy)/(4K2), p²τ/K2)
- Flow direction: n = ∂σ̄/∂σ = (∂Φ/∂σ) / (2M·σ̄^(M−1))

Yld89 test values for the course steel (R00 = 1.12, R45 = 0.88, R90 = 1.34) [C]:
- Constants: a = 0.899942, c = 1.100058, h = 0.960498, p = 0.904851 for M = 6 (p = 0.919304 for M = 8).
- Directional values, M = 6:

| θ (°) | 0 | 15 | 30 | 45 | 60 | 75 | 90 |
|---|---|---|---|---|---|---|---|
| σθ/σ0 | 1 | 1.01676 | 1.05505 | 1.08350 | 1.07854 | 1.05396 | 1.04113 |
| rθ | 1.12 | 1.05289 | 0.92399 | 0.88 | 1.00459 | 1.22572 | 1.34 |

- Equibiaxial: σb/σ0 = 1.03718, rb = dεy/dεx = 0.78520.
- Plane strain (εy = 0): σy/σx = 0.53101, σx/σ0 = 1.13592.
- Pure shear: τ/σ0 = 0.60790.
- At σ = (300, 100, 50) MPa: σ̄ = 278.2611 MPa, n = (0.900810, −0.127219, 0.414801).

**Yld2000-2d** [S: Barlat et al., IJP 19:1297, 2003; Altair LAW87]
- X′ = L′σ and X″ = L″σ, with
  - L′ = ⅓ [[2α1, −α1, 0], [−α2, 2α2, 0], [0, 0, 3α7]]
  - L″ = ⅑ [[−2α3+2α4+8α5−2α6, α3−4α4−4α5+4α6, 0], [4α3−4α4−4α5+α6, −2α3+8α4+2α5−2α6, 0], [0, 0, 9α8]]
- φ = |X′1−X′2|^a + |2X″2+X″1|^a + |2X″1+X″2|^a = 2σ̄^a
- Smooth forms:
  - X′1 − X′2 = √((X′xx − X′yy)² + 4X′xy²)
  - 2X″1+X″2 and 2X″2+X″1 = 1.5(X″xx + **X″yy**) ± 0.5√((X″xx − X″yy)² + 4X″xy²)
  - Altair's page prints "X″xx − X″yy" in the 1.5 term. That is wrong; it must be a sum [C].
- Calibration: 8 equations from σ0, σ45, σ90, σb, r0, r45, r90, rb. α1–α6 come from the data with τ = 0 (0°, 90°, biaxial). Then α7 and α8 come from the 45° data. Use Newton's method starting from all α = 1 [J].
- Test, AA2090-T3 with a = 8 and α = (0.4865, 1.3783, 0.7536, 1.0246, 1.0363, 0.9036, 1.2321, 1.4858) [C]:
  - Computed: σ45/σ0 = 0.8111, σ90/σ0 = 0.9100, σb/σ0 = 1.0350, r0 = 0.211, r45 = 1.580, r90 = 0.692, rb = 0.670.
  - These match the published input data [S]: 0.811, 0.910, 1.035, 0.21, 1.58, 0.69, 0.67.
  - At σ = (300, 100, 50) MPa: σ̄ = 307.5876 MPa, n = (0.914776, −0.015569, 0.694237).

**Pitfalls**
- Integrate with the first-degree form σ̄(σ), not with Φ.
- Unit test: n·σ = σ̄. Also n at (1, 0, 0) must equal (1, −r0/(1+r0), 0) = (1, −0.528302, 0).
- Guard K2 → 0. ∂K2/∂σ becomes 0/0 there, but the term vanishes.
- Scale stresses by σy before raising to the power M.
- *MAT_036 can give non-convex yield loci for some r-value sets; this is why DYNAmore introduced *MAT_036E [S].
- The r-values and yield stresses at intermediate angles are outputs of the model, not inputs.

## 2. Hardening laws

Formulas:
- **Swift:** σ = K(ε0 + εp)^n
- **Voce:** σ = σ0 + Q(1 − e^(−βεp))
- **Hockett–Sherby:** σ = σs − (σs − σ0)·exp(−N·εp^p)
- **Swift–Voce:** σ = α·Swift + (1−α)·Voce [S, Altair LAW87]
- **Tabulated:** piecewise linear in εp.

Course check [C]:
- K = 609, ε0 = 0.0101, n = 0.167 gives 282.71 MPa at εp = 0 (BH250 curve: 286.57) and 544.25 MPa at εp = 0.5 (BH250 curve: 545.21).
- An exact fit through both curve points with ε0 fixed gives n = 0.16399, K = 608.84.
- So use the BH250 curve directly. It ends at εp = 0.5, so the extrapolation rule must be stated explicitly. My default would be to continue with the Swift fit, with linear extension of the last segment as an option [J].

Kinematic hardening:
- **Armstrong–Frederick / Chaboche:** dαᵢ = ⅔Cᵢ·dεp − γᵢ·αᵢ·dε̄p (Chaboche, IJP 2, 1986).
- **Yoshida–Uemori** (IJP 18:661, 2002) [S: model structure confirmed in Altair LAW78]:
  - Yield surface: f = φ(σ−α) − Y. Bounding surface: F = φ(σ−β) − (B+R). Back stress: α = β + α*.
  - α̇* = C[(a/Y)(σ−α) − √(a/ᾱ*)·α*]·ε̄̇p, with a = B + R − Y
  - β̇ = m(⅔b·ε̇p − β·ε̄̇p)
  - Ṙ = m(Rsat − R)·ε̄̇p, active only outside the work-hardening stagnation surface (controlled by h).
  - Seven parameters: Y, B, C, b, m, Rsat, h.
- **Modulus degradation** (Yoshida, Uemori & Fujiwara, IJP 18:633, 2002) [S, same form in Altair LAW78]: E = E0 − (E0 − Ea)[1 − exp(−ξ·ε̄p)].
- LS-DYNA counterparts: *MAT_125, *MAT_KINEMATIC_HARDENING_BARLAT89 and *MAT_242 [S].

**Recommendation [J]**
- **Phase 1:** isotropic hardening only.
- **Phase 2:** add E(ε̄p) — it is a small change in a hypoelastic code and pays off strongly in springback — plus one-term Chaboche mixed hardening.
- **Phase 3:** Yoshida–Uemori. It needs tension–compression test data, which the course does not have.

## 3. Stress integration for plane-stress shells

**Recommendation [J]:** a hypoelastic–plastic formulation in the corotational lamina frame, which is what LS-DYNA uses [S]. Do the return mapping directly in plane stress, using closest-point projection (CPPM) with a line search and a consistent tangent for the implicit springback stage.

**Plane-stress enforcement**
- For yield functions defined in 3-D, LS-DYNA uses secant iteration on the thickness strain increment Δε33 until |Δε33ⁱ − Δε33ⁱ⁻¹| / |Δε33| < 1e-4 [S].
- Hill48, Yld89 and Yld2000-2d are already written in (σx, σy, τ). So use the reduced plane-stress stiffness Cps directly; no thickness iteration is needed. This follows the idea in Simo & Taylor (IJNME 22:649, 1986) [J].

**Algorithm per integration point**
1. Elastic predictor:
   - Cps = E/(1−ν²)·[[1, ν, 0], [ν, 1, 0], [0, 0, (1−ν)/2]]
   - σtr = σn + Cps·Δε
2. Elastic check: if σ̄(σtr) ≤ σy(ε̄n): the step is elastic. Set Δε33 = −ν/(1−ν)·(Δε11 + Δε22).
3. Plastic correction. Unknowns are σ and Δλ, with Δλ = Δε̄p.
   - Residuals: R = Cps⁻¹(σ − σtr) + Δλ·n(σ) and f = σ̄(σ) − σy(ε̄n + Δλ).
   - Newton step [S, Scherzinger 2016 Sandia slides; journal paper CMAME 317:526, 2017]:
     - L = (Cps⁻¹ + Δλ·∂n/∂σ)⁻¹
     - dΔλ = (f − n·L·R) / (n·L·n + H), where H = dσy/dε̄p
     - dσ = −L·(R + dΔλ·n)
   - Line search [S, same slides; Pérez-Foguet & Armero, IJNME 53, 2002]:
     - Merit function ψ = ½[(f/2μ)² + R·R].
     - Take the full step α = 1 if ψ(1) < ψ(0); otherwise α = ψ(0)/(ψ(0) + ψ(1)). Clip α to [0.1, 1].
   - Convergence [J]: |f|/σy < 1e-10 and ‖R‖∞ < 1e-10, within 30 iterations. If that fails, split Δε into 2, 4, … 64 substeps.
4. Thickness strain and update:
   - Δε33 = −ν/(1−ν)·(Δε11ᵉ + Δε22ᵉ) − (Δε11ᵖ + Δε22ᵖ)
   - t ← t·exp(mean Δε33). LS-DYNA only updates thickness when ISTUPD is set [S].
5. Consistent tangent: C_alg = L − (L·n)(L·n)ᵀ / (n·L·n + H).

For ∂n/∂σ, use the analytic form or hyper-dual numbers (for example the `num-dual` Rust crate) [J].

**One-step reference values [C]**
- Input: E = 207000 MPa, ν = 0.28, σy = 286.57 + 500·ε̄p, virgin material, Δε = (0.004, −0.001, γ = 0.003).
- Trial stress: σtr = (835.5469, 26.9531, 242.5781) MPa.
- Yld89 (M=6): σ = (283.5022, 55.0488, 78.7489) MPa, Δλ = 0.00304698, Δε33 = −0.00228037.
- Hill48: σ = (291.2395, 69.9659, 79.7244) MPa, Δλ = 0.00304512, Δε33 = −0.00223222. An independent scalar solve of Simo–Taylor type gives the same Hill48 result.

**Kinematics [J]**
- For AOPT=2, project vector a onto the shell plane at t = 0.
- Then rotate the material axes with the in-plane polar rotation (Green–Naghdi). Do not tie them to an element edge, or results depend on node numbering (compare LS-DYNA's INN flag).
- The Jaumann rate gives spurious oscillations in shear with kinematic hardening (Dienes 1979).
- In the implicit springback stage, use the Hughes–Winget midpoint rotation (1980) for incremental objectivity.
- A hyperelastic formulation in log strain (Miehe et al. 2002) is cleaner, but it is not needed while elastic strains stay below about 0.5%.

## 4. Forming limit curves and formability zones

**Keeler–Brazier**
- FLD0 [%] = (23.3 + 14.13·t)·n/0.21, with t in mm. FLD0 is the engineering major strain at ε2 = 0 [S]. The NADDRG version is valid for t < 3.175 mm [S].
- Left branch (true strain, constant thickness): ε1 = ε1₀ − ε2 [S: US 9,073,112 B2; AHSS Insights].
- Right branch, three published variants:
  - (A) e1 = FLD0 + 0.6·e2, which in true strain is ε1 = ln(0.6·(e^ε2 − 1) + e^ε1₀) [S: same two sources].
  - (B) 1 + e1 = (1 + FLD0)(1 + e2)^0.5 [S: Metals 12:54, 2022].
  - NADDRG: two straight lines at about 45° (left) and 20° (right) [S].
- Which variant FormSim uses is a decision for the formability theory chapter [J].
- Test values for n = 0.167 [C]:

| t (mm) | FLD0 (%) | ε1₀ (true) |
|---|---|---|
| 0.8 | 27.518 | 0.24309 |
| 1.0 | 29.766 | 0.26056 |
| 1.5 | 35.384 | 0.30295 |

**Marciniak–Kuczynski (M-K)** (IJMS 9:609, 1967; left side per Hutchinson & Neale 1978)
- Setup: a homogeneous zone a and a groove zone b, with imperfection f0 = t_b0/t_a0.
- Strain path in zone a: dε2a = ρ·dε1a.
- Groove rotation: tan ψ = tan ψ0 · exp(ε1a − ε2a).
- Compatibility: equal strain increments along the groove.
- Equilibrium: equal normal force and shear force per unit length across the groove.
- Necking when dε̄b/dε̄a > 10 [S]. Take the minimum over ψ0.

Exact M-K check [C]: plane strain, ψ = 0, power-law hardening σ̄ = K·ε̄ⁿ, any yield function. The limit satisfies (ε1*)ⁿ·e^(−ε1*) = f0·nⁿ·e^(−n). For n = 0.167:

| f0 | 0.98 | 0.99 | 0.995 |
|---|---|---|---|
| ε1* | 0.09773 | 0.11556 | 0.12935 |

**Expect Keeler and M-K to differ strongly [J].** Rate-independent M-K gives an FLC0 below n (0.167) for every f0 < 1, while Keeler gives 0.26 for this steel.

**Experimental FLC:** ISO 12004-2:2021 uses Nakajima or Marciniak tests on sheet 0.3–4 mm thick. Limit strains come from the position-dependent (cross-section) method with an inverse-parabola fit [S].

**Zone lines**

Use ε3 = ln(t/t0) (≈ −(ε1+ε2)) and thinning T = 1 − t/t0.
- Iso-thinning line: ε1 = −ln(1−T) − ε2. For T = 0.3 the intercept is 0.35667; for T = 0.02 it is 0.020203.
- Zero thickness change (pure shear): ε1 = −ε2.
- Allowable thickening 0.01: ε1 = −0.009950 − ε2.
- **The line ε1 = −(ε2 + ε2/R), sometimes labelled the compression line, is uniaxial tension (σ2 = 0), not compression.**
  - Derivation: in uniaxial tension, R = ε2/ε3; with volume constancy this gives the formula.
  - Slope −2 for R = 1; slope −1.948 for r̄ = 1.055.
- The uniaxial compression line (σ1 = 0) is ε1 = −R·ε2/(1+R). For R = 1 this is 26.57° from the minor-strain axis, which is Altair's default [S].

What the sources say about the regions:
- Wrinkling tendency lies between uniaxial tension and pure shear; wrinkling is severe between pure shear and uniaxial compression [S, ScienceDirect Topics excerpt from search; I could not open the page].
- LS-PrePost defaults are allowable thinning 0.3, essential thinning 0.02, allowable thickening 0.01, R = 1.82 [S].

**Proposed rule set [J]** — apply the first rule that matches:
1. Crack: ε1 ≥ FLC(ε2).
2. Risk of crack: ε1 ≥ FLC(ε2) − 0.1 (absolute vertical shift).
3. Severe thinning: T ≥ 0.3.
4. Severe wrinkle: ε1 ≤ −R·ε2/(1+R).
5. Wrinkle: thickening > 0.01.
6. Wrinkle tendency: ε1 < −(1+R)·ε2/R.
7. Insufficient stretch: T < 0.02.
8. Otherwise: Safe.

## 5. Strain measures in post-processing

What LS-DYNA does [S, Ansys pages]:
- Strain tensors are written only with STRFLG=1.
- They are stored at the innermost and outermost integration points only. These are the true surfaces only with Lobatto integration.
- LS-PrePost rotates the tensor into the element system and computes the in-plane principal strains.
- The stored strains are "true" strains, integrated over time.

Interpretation [J]: "Max of In/Out" is the larger of the two layer values per element. Thinning is (t0 − t)/t0.

For our code [J]:
- Mid-surface log strains: ε1,2 = ½·ln of the eigenvalues of the in-plane C = FᵀF, and ε3 = ln(t/t0).
- Layer strains = membrane strain ± (t/2)·κ.
- Unit test: ε1 + ε2 + ε3 ≈ 0.
- FLD default: mid-surface strains, with max(in, out) as an option. The latter is conservative in bends.

## 6. Parameter identification for students

- Convert to true values: ε = ln(1+e), σ = s(1+e), valid up to uniform elongation Ag. Plastic strain: εp = ε − σ/E.
- n-value by log–log fit (ISO 10275). r-value as r = εw/εt with εt = −(εl + εw) (ISO 10113).
- Uniform elongation, Considère criterion [C]:
  - Hollomon: εu = n, so Ag ≈ 18.2% for n = 0.167.
  - Swift: εu = n − ε0 = 0.157, so Ag ≈ 17.0%.
- Swift and Voce: least-squares fit on (εp, σ) up to Ag. Choose by how you want to extrapolate: Swift keeps rising, Voce saturates.
- Normal and planar anisotropy for the course steel: r̄ = 1.055 and Δr = +0.35, which predicts 4 ears at 0°/90° [C/J].
- Anisotropy parameters: from r-values via section 1.

## 7. Verification tests

1. A stress-direction material-point driver (not a mesh) that reproduces every table in section 1 to 1e-5.
2. Special cases [C]:
   - Yld89 with M=2 equals Hill48 (σ45/σ0 = 1.10838).
   - Isotropic Yld89 or Yld2000 with exponent 6: τ/σ0 = 0.55836 (Hosford).
   - With exponent 2: τ/σ0 = 0.57735 (von Mises).
3. The one-step return values in section 3, plus convergence maps over random trial stresses.
4. Single-element tests:
   - RD tension must reproduce the BH250 curve.
   - Off-axis elements check the material-axis rotation.
   - Check the plane-stress thickness strain.
5. The FLC values in section 4.
6. Cup tests:
   - Analytic earing theory (Yoon, Dick & Barlat, IJP 27:1165, 2011).
   - AA5754-O cup drawing plus split-ring springback with published data (Coër et al., arXiv 1703.10126).
   - NUMISHEET 2011 Benchmark 1 (drawing and ironing).

## Material features by phase [J]

- **Phase 1:**
  - Plane-stress elasticity.
  - Tabulated, Swift, Voce and Hockett–Sherby isotropic hardening.
  - Von Mises, Hill48 (r- and stress-calibrated) and Yld89.
  - CPPM with line search and consistent tangent.
  - Thickness update and material-axis tracking.
  - Log-strain output.
  - Keeler FLC and formability zones.
- **Phase 2:**
  - Yld2000-2d.
  - E(ε̄p) modulus degradation.
  - Chaboche mixed hardening.
  - M-K FLC.
  - Cowper–Symonds strain-rate sensitivity.
- **Later:**
  - Yoshida–Uemori.
  - BBC2005 and Vegter.
  - Yld2004-18p, which is 3-D and needs Δε33 iteration.
  - Log-strain hyperelastic formulation.
  - Damage models and stress-based FLC.

**Sources:**
- [Altair Barlat theory](https://help.altair.com/hwsolvers/rad/topics/solvers/rad/theory_material_laws_elastic_plastic_anisotropic_shells_r.htm)
- [Altair LAW87 (Yld2000)](https://help.altair.com/hwsolvers/rad/topics/solvers/rad/mat_law87_barlat2000_starter_r.htm)
- [Altair LAW78 (Yoshida–Uemori)](https://help.altair.com/hwsolvers/rad/topics/solvers/rad/mat_law78_starter_r.htm)
- [Scherzinger slides](https://www.osti.gov/servlets/purl/1365323)
- [Sandia Barlat model](https://www.sandia.gov/files/sierra/SM_LAME_5_26/main/models/barlat.html)
- [LS-DYNA theory manual, MAT_3 section](https://lsdyna.ansys.com/wp-content/themes/lsdyna/dynamat/pdfs/mat_003_theory.pdf)
- [US 9073112 B2](https://patents.google.com/patent/US9073112B2/en)
- [AHSS Insights: FLC](https://ahssinsights.org/tag/forming-limit-curves/)
- [Dengiz & Şahin 2024](https://jresm.org/wp-content/uploads/resm2023.32ma0825rs.pdf)
- [MDPI Metals 2022](https://www.mdpi.com/2075-4701/12/1/54)
- [LS-PrePost configuration](https://lsdyna.ansys.com/configuration/)
- [LS-PrePost FLD](https://lsdyna.ansys.com/fld/)
- [Altair FLD plot](https://help.altair.com/hwdesktop/hwx/topics/panels/fld_panel_creating_forming_limit_diagram_plot_t.htm)
- [Ansys shell strain](https://lsdyna.ansys.com/shell-strain/)
- [ISO 12004-2 preview](https://cdn.standards.iteh.ai/samples/78138/b3982ba6171a4ffca2bd5995bfc5d865/ISO-12004-2-2021.pdf)
- [Coër et al.](https://arxiv.org/abs/1703.10126)
