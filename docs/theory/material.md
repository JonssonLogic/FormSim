# Material

Plane-stress elastoplasticity at one integration point: the elastic law, the yield function,
the hardening curve and the return mapping. The shell element ([shell.md](shell.md)) calls the
material once per integration point and time step.

| Sections | Complete for | Tasks |
|---|---|---|
| [Conventions](#conventions) to [Reference values](#reference-values) | M1 | FS-104 |
| Hill48, Yld89, the general return mapping (CPPM) with its consistent tangent, the other hardening laws and the extrapolation rule, material axes | M2, written before FS-201 starts | FS-201 to FS-207 |

## Conventions

- **Stress** σ = (σ11, σ22, σ12) in MPa, with tensor shear. **Strain increments**
  Δε = (Δε11, Δε22, Δγ12), with engineering shear γ12 = 2ε12 (ADR-0005).
- **Frame:** components are in the material frame. In M1 the material frame is the element
  frame of [shell.md](shell.md); for an isotropic material the choice does not change the
  result. FS-207 (M2) introduces material axes that differ from the element frame.
- **Plane stress:** σ33 = 0 in the material law. The transverse shear stresses σ23 and σ31 are
  elastic and belong to the element (shell.md); they do not enter the yield function.
- **State** at an integration point: σ and the equivalent plastic strain ε̄p ≥ 0, which never
  decreases. Nothing else in M1.
- **Hypoelastic update:** the element supplies the strain increment Δε of the step, and the
  material returns the new stress. Objectivity comes from the corotational element frame, not
  from the material.
- **Precision:** f64 throughout.

## Elasticity

Isotropic Hooke's law in plane stress, with engineering shear strain:

```text
Δσ = C Δε,    C = E/(1 − ν²) · | 1   ν   0        |
                               | ν   1   0        |
                               | 0   0   (1 − ν)/2 |
```

The shear entry is E/(2(1 + ν)) = G, because Δγ12 is the engineering shear strain. The elastic
thickness strain is Δε33ᵉ = −(ν/E)(Δσ11 + Δσ22).

## Von Mises yield function

```text
σ̄(σ) = √(σ11² − σ11 σ22 + σ22² + 3 σ12²)
f(σ, ε̄p) = σ̄(σ) − σy(ε̄p) ≤ 0
```

The return mapping uses the matrix form σ̄² = (3/2) σᵀPσ with

```text
P = (1/3) |  2  −1   0 |
          | −1   2   0 |
          |  0   0   6 |
```

**Flow rule** (associative): Δεᵖ = Δγ P σn+1, with Δγ ≥ 0. Its third component is the
engineering plastic shear strain, Δγ12ᵖ = 2Δγ σ12. Plastic flow keeps the volume:
Δε33ᵖ = −(Δε11ᵖ + Δε22ᵖ) = −Δγ (σ11 + σ22)/3.

**Equivalent plastic strain** from the plastic work, σ̄ Δε̄p = σ·Δεᵖ:

```text
Δε̄p = Δγ √(2ξ/3),    ξ = σᵀPσ = (2/3) σ̄²
```

## Hardening

Isotropic hardening σy(ε̄p), in two forms in M1:

- **Table** (ε̄pₖ, σyₖ), k = 0..K, K ≥ 1: ε̄p₀ = 0, ε̄pₖ strictly increasing, σyₖ > 0 and
  non-decreasing. Validation rejects a table that breaks these rules. Between points, linear
  interpolation; the slope H = dσy/dε̄p at a table point is the slope of the segment that
  starts there.
- **Beyond the table**, M1 continues the last segment linearly and writes one warning per run
  to the log. FS-204 (M2) defines the general extrapolation rule, and this section changes with
  it.
- **Swift:** σy = K (ε0 + ε̄p)ⁿ with K > 0, ε0 > 0 and 0 ≤ n < 1; its slope is
  H = nK (ε0 + ε̄p)ⁿ⁻¹. Validation rejects ε0 ≤ 0, which would give σy(0) = 0 and an infinite
  slope (Swift 1952).

## Return mapping

The plane-stress return mapping of Simo and Taylor (1986), also in Simo and Hughes (1998). In
the eigenbasis that C and P share, the corrector reduces to one scalar equation in Δγ.

**Input:** σn, ε̄pn and Δε. **Output:** σn+1, ε̄pn+1 and the thickness strain increment Δε33.

1. **Elastic predictor:** σ* = σn + C Δε.
2. **Check:** if σ̄(σ*) ≤ σy(ε̄pn), the step is elastic: σn+1 = σ*, ε̄pn+1 = ε̄pn and
   Δε33 = −(ν/E)(Δσ11 + Δσ22). The comparison has no tolerance.
3. **Plastic corrector.** Transform the trial stress:

   ```text
   a1* = (σ11* + σ22*)/√2,    a2* = (σ22* − σ11*)/√2,    a3* = σ12*
   ```

   For Δγ ≥ 0 define

   ```text
   a1(Δγ) = a1* / (1 + c1 Δγ),    c1 = E / (3(1 − ν))
   a2(Δγ) = a2* / (1 + c2 Δγ),    c2 = 2G
   a3(Δγ) = a3* / (1 + c2 Δγ)
   ξ(Δγ)   = a1²/3 + a2² + 2 a3²
   Δε̄p(Δγ) = Δγ √(2ξ/3)
   F(Δγ)   = ξ/2 − σy(ε̄pn + Δε̄p)² / 3
   ```

   and solve F(Δγ) = 0 for Δγ > 0 (below).
4. **Stress and plastic strain:** σ11 = (a1 − a2)/√2, σ22 = (a1 + a2)/√2, σ12 = a3, and
   ε̄pn+1 = ε̄pn + Δε̄p.
5. **Thickness strain:** Δε33 = −(ν/E)(Δσ11 + Δσ22) − Δγ (σ11 + σ22)n+1 / 3, with
   Δσ = σn+1 − σn.

The factors in step 3 are the eigenvalues of CP: E/(3(1 − ν)) on (1, 1, 0)/√2, and 2G on
(−1, 1, 0)/√2 and on (0, 0, 1).

**Solving F(Δγ) = 0.** F(0) = (σ̄*² − σy(ε̄pn)²)/3 > 0 in the plastic case, and F decreases
strictly: ξ falls, Δε̄p rises (2ξ + Δγ ξ′ > 0) and σy does not fall. So the root exists and is
unique. Use Newton's method safeguarded by bisection (the `rtsafe` scheme of Press et al. 2007,
§9.4):

- Derivatives:

  ```text
  ξ′    = −(2/3) a1² c1/(1 + c1Δγ) − 2 a2² c2/(1 + c2Δγ) − 4 a3² c2/(1 + c2Δγ)
  Δε̄p′  = (2ξ + Δγ ξ′) / (3 √(2ξ/3))
  F′    = ξ′/2 − (2/3) σy H Δε̄p′
  ```

  with σy and H at ε̄pn + Δε̄p.
- Bracket [0, Δγhi] with F(Δγhi) < 0, found by doubling from the first Newton step. A Newton
  step that leaves the bracket is replaced by bisection. F has kinks at table points, where a
  plain Newton iteration can cycle; the bracket prevents that.
- Converged when |F| ≤ 10⁻¹² · σy²/3, which holds the yield condition to about 10⁻¹²
  relative.
- At most 50 iterations. If it does not converge, the material returns an error with the input
  state; it never accepts an unconverged result.

**Not needed in M1:** the consistent tangent, which the implicit springback needs. FS-203
derives it with the general return mapping in M2.

## Uniaxial check

Under uniaxial stress (σ22 = σ12 = 0), σ̄ = |σ11|, so a uniaxial material-point test
reproduces the hardening curve: at every plastic step σ11 = σy(ε̄p), and ε̄p equals the
accumulated plastic strain ε11ᵖ. The plastic strain ratio is Δε22ᵖ/Δε11ᵖ = −1/2 (r = 1).

The driver prescribes Δε11 in each step and finds Δε22 such that σ22 = 0, for example with a
secant iteration to |σ22| ≤ 10⁻⁹ σy, and with Δγ12 = 0.

## Reference values

Inputs: E = 207 000 MPa and ν = 0.28, so G = 80 859.375 MPa. The hardening table is
illustrative, not a real material:

| ε̄p | 0 | 0.01 | 0.05 | 0.2 |
|---|---|---|---|---|
| σy (MPa) | 300 | 340 | 400 | 480 |

Each case applies Δε in one step from the state (σn, ε̄pn). The values come from
`tools/refcalc/fs_004_theory_m1.py`, which computes them in two independent ways: the scalar
equation above, solved by bisection to machine precision, and Newton's method on the full
closest-point residual in (σ, Δλ) with the von Mises gradient. The two agree to 4·10⁻¹⁶
relative. An implementation should match to 10⁻¹² relative.

| Case | σn (MPa) | ε̄pn | Δε |
|---|---|---|---|
| A: first yield, within one segment | (0, 0, 0) | 0 | (0.004, −0.001, 0.003) |
| B: crosses the table point at 0.01 | (0, 0, 0) | 0 | (0.02, −0.005, 0.01) |
| C: from a prestrained state | (250, 120, 60) | 0.03 | (−0.002, 0.006, −0.004) |

| Case | σn+1 (MPa) | Δε̄p | Δε33 | Δγ (1/MPa) |
|---|---|---|---|---|
| A | (308.893558792542, 60.3891265382656, 74.5513296762829) | 0.00289494821886064 | −0.00221505129688137 | 1.39367905993406·10⁻⁵ |
| B | (379.958458956891, 100.404076072150, 55.9108765769482) | 0.0196740566463229 | −0.0139789395390687 | 8.32444632077573·10⁻⁵ |
| C | (125.240419357341, 406.740559202060, −63.7230445459446) | 0.00487486174061892 | −0.00365569260596069 | 1.93799480009748·10⁻⁵ |

In every case σ̄(σn+1) = σy(ε̄pn + Δε̄p) to 10⁻¹⁵ relative.

## Pitfalls

- **Engineering against tensor shear.** The shear entry of C is G, and P's last entry is 6/3 = 2
  because σ̄² contains 3σ12². A factor of 2 in either moves σ12 in case A.
- **The plane-stress factors.** a1 scales with 1 + E Δγ/(3(1 − ν)) and a2, a3 with 1 + 2G Δγ.
  Using 2G for all three is the three-dimensional radial return, which is wrong here.
- **No 3-D return followed by σ33 = 0.** That breaks either plane stress or the yield
  condition.
- **Hardening at the end of the step.** σy and H are evaluated at ε̄pn + Δε̄p, not at ε̄pn.
- **Thickness strain.** The elastic part uses the stress change Δσ, the plastic part the new
  stress σn+1.
- **No shear correction factor in the material.** The factor κ = 5/6 belongs to the element.
- **No silent failures.** A non-finite input or an unconverged iteration is an error that
  names the integration point.

## References

- Simo, J.C. & Taylor, R.L. (1986). A return mapping algorithm for plane stress
  elastoplasticity. *Int. J. Numer. Methods Eng.* 22:649–670.
- Simo, J.C. & Hughes, T.J.R. (1998). *Computational Inelasticity*. Springer.
- Swift, H.W. (1952). Plastic instability under plane stress. *J. Mech. Phys. Solids* 1:1–18.
- Press, W.H., Teukolsky, S.A., Vetterling, W.T. & Flannery, B.P. (2007). *Numerical
  Recipes*, 3rd ed. Cambridge University Press. §9.4, Newton's method with bracketing.
