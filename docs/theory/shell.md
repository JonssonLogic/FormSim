# Shell element

The one-point quadrilateral shell of Belytschko, Lin and Tsay (1984), here called the BT
element: corotational, Reissner–Mindlin, four nodes with six degrees of freedom each, one
integration point in the plane and NIP points through the thickness, and hourglass control.
FormSim's fast element mode (ADR-0006) builds on it.

| Sections | Complete for | Tasks |
|---|---|---|
| [Nodal variables](#nodal-variables-and-element-state) to [Reference values](#reference-values) | M1 | FS-105 |
| The warping correction of Belytschko, Wong and Chiang (1992) | M2, once the paper is available ([below](#warping-and-the-bwc-correction)) | FS-211 |
| The 2×2 mode with assumed transverse shear, the Lobatto option, the C0 triangle, mass and time step for every element type | M2, written before FS-211 starts | FS-211 to FS-213 |

## Nodal variables and element state

- **Node I:** position xI, velocity vI and angular velocity ωI, all in global components.
  Rotations follow the right-hand rule. The BT element needs no nodal rotation angles: only
  angular velocities enter.
- **Element:** four nodes, numbered counterclockwise seen from the side the normal ê3 points
  to. For a blank meshed in the XY plane, ê3 starts as +Z ([mesh.md](mesh.md)).
- **Element state:**
  - the thickness t, one value per element;
  - at each of the NIP integration points: the in-plane stress (σ11, σ22, σ12) and ε̄p
    ([material.md](material.md));
  - the transverse shear stresses (σ23, σ31), one pair per element;
  - five hourglass resultants (Qᴹx, Qᴹy, Qᴮx, Qᴮy, Qᵂ).

  All are components in the element frame. They are carried from one step's frame to the
  next without transformation; that is what makes the formulation corotational.
- **Notation:** a hat marks components in the element frame (x̂, v̂, θ̂). Indices I, J run over
  the four nodes, and a repeated index is summed. xIJ = xI − xJ.

## Corotational frame

For nodal positions xI (of whichever configuration is needed, see [below](#which-configuration)):

```text
s3 = r31 × r42,                ê3 = s3 / |s3|          (rIJ = xI − xJ)
s1 = r21 − (r21 · ê3) ê3,      ê1 = s1 / |s1|
ê2 = ê3 × ê1
```

E = [ê1 ê2 ê3] is the 3×3 matrix with the base vectors as columns, so a global vector a has
local components â = Eᵀa. Local nodal coordinates are taken from the centroid
x̄ = (x1 + x2 + x3 + x4)/4:

```text
x̂I = ê1 · (xI − x̄),    ŷI = ê2 · (xI − x̄),    ẑI = ê3 · (xI − x̄)
```

Because ê3 is normal to both diagonals, ẑI = zw hI with h = (1, −1, 1, −1): the four nodes
lie alternately at ±zw, the element's warping.

## Area and B

```text
2A  = x̂31 ŷ42 − x̂42 ŷ31            (= |s3|, always > 0)
B1I = (1/2A) [ŷ24, ŷ31, ŷ42, ŷ13]
B2I = (1/2A) [x̂42, x̂13, x̂24, x̂31]
```

B1I and B2I are the derivatives ∂NI/∂x̂ and ∂NI/∂ŷ of the bilinear shape functions at the
centre. They satisfy ΣI BaI = 0, B1I x̂I = 1, B1I ŷI = 0, B2I x̂I = 0, B2I ŷI = 1 and
BaI hI = 0. The last property means the warping zw does not enter the membrane strain rates.

## Velocity strains

Local nodal velocities: v̂I = Eᵀ vI and θ̂I = Eᵀ ωI. A fibre rotates rigidly, so a point at
height ẑ above the mid-surface moves with v̂ = v̂ᵐ − ẑ ê3 × θ̂, that is
v̂x = v̂xᵐ + ẑ θ̂y and v̂y = v̂yᵐ − ẑ θ̂x. At the centre:

```text
membrane rates     Dᵐ = ( B1I v̂xI,  B2I v̂yI,  B2I v̂xI + B1I v̂yI )
curvature rates    κ̇  = ( B1I θ̂yI, −B2I θ̂xI,  B2I θ̂yI − B1I θ̂xI )
in-plane rates at height ẑ:  D(ẑ) = Dᵐ + ẑ κ̇          Voigt (11, 22, 12), engineering shear

transverse shear (constant through the thickness):
γ̇31 = B1I v̂zI + (1/4) ΣI θ̂yI
γ̇23 = B2I v̂zI − (1/4) ΣI θ̂xI
```

The third components of Dᵐ and κ̇ are engineering shear rates (2d12).

## Which configuration

The time loop ([explicit.md](explicit.md)) calls the element with xn, xn+1 and the
half-step velocities vn+1/2 and ωn+1/2.

- **Rates:** the frame, A and B for the strain increment are evaluated at the midpoint
  configuration xn+1/2 = (xn + xn+1)/2. For a rigid rotation, the displacement increment is
  then a skew-symmetric map of xn+1/2, so the strain increment is zero to round-off
  (incremental objectivity, Hughes and Winget 1980). Evaluated at xn+1 instead, a rigid
  rotation by Δθ per step stretches the element by about Δθ²/2 per step, and that error
  accumulates over large rotations.
- **Forces:** the frame, A, B and τ for the nodal forces at time tn+1 are evaluated at xn+1.
- **Strain increment** of the step: Δε = Δt D with Δt = Δtn+1/2.

A test of rigid rotation prescribes vI = W xIn+1/2 / Δt and ωI = w/Δt, where W is the skew
matrix of the vector w and the rotation is the Cayley transform
R = (I − W/2)⁻¹(I + W/2). The strain increments are then zero to round-off.

## Through-thickness integration

- **Points:** NIP Gauss–Legendre points ζk ∈ (−1, 1) with weights wk (Σ wk = 2), at heights
  ẑk = ζk t/2. NIP is 3 to 9 in M1, default 7 (SPEC.md). The points come from Newton's method
  on the Legendre polynomial; tests compare them with the table under
  [Reference values](#reference-values) (Abramowitz and Stegun 1964, Table 25.4).
- **Layer update:** at each point, Δεk = Δt (Dᵐ + ẑk κ̇) with ẑk from the thickness tn at the
  start of the step. The material ([material.md](material.md)) returns σk, ε̄pk and Δε33,k.
- **Transverse shear** is elastic, one value per element:
  σ31 += G Δt γ̇31 and σ23 += G Δt γ̇23, with G = E/(2(1 + ν)).
- **Thickness:** Δε33 = (1/2) Σk wk Δε33,k, the Gauss mean over the thickness, and
  tn+1 = tn exp(Δε33).
- **Resultants** with t = tn+1:

  ```text
  f̂αβ = ∫ σαβ dẑ   = (t/2)  Σk wk σαβ,k
  m̂αβ = −∫ ẑ σαβ dẑ = −(t²/4) Σk wk ζk σαβ,k        αβ = 11, 22, 12
  f̂31 = t σ31,    f̂23 = t σ23
  ```

## Nodal forces

The internal forces of node I in the element frame, with A and B at xn+1 and the shear
correction factor κ = 5/6:

```text
f̂xI = A ( B1I f̂11 + B2I f̂12 )
f̂yI = A ( B2I f̂22 + B1I f̂12 )
f̂zI = A κ ( B1I f̂31 + B2I f̂23 )
m̂xI = A ( B2I m̂22 + B1I m̂12 − κ f̂23 / 4 )
m̂yI = −A ( B1I m̂11 + B2I m̂12 − κ f̂31 / 4 )
m̂zI = 0
```

They follow from the internal power: Σ_I (f̂I · v̂I + m̂I · θ̂I) equals
A [f̂ · Dᵐ − m̂ · κ̇ + κ (f̂31 γ̇31 + f̂23 γ̇23)]. Add the hourglass forces below, then transform:
fI = E f̂I and mI = E m̂I. These are internal forces: the equation of motion is
M a = fext − fint. The drilling moment m̂z is zero, so the rotation about ê3 has no stiffness;
in explicit dynamics that needs no treatment beyond the rotary inertia.

κ enters only here. The stored σ31 and σ23 are G times the shear strain, without κ.

## Hourglass control

One-point integration leaves modes with zero strain energy at the centre. The element resists
them with elastic hourglass resultants, after Belytschko and Tsay (1983) and Belytschko, Lin and
Tsay (1984), with the hourglass shape vector of Flanagan and Belytschko (1981):

```text
τI = hI − (hJ x̂J) B1I − (hJ ŷJ) B2I,      h = (1, −1, 1, −1)
```

τ is orthogonal to the linear fields: τI x̂I = τI ŷI = 0 and ΣI τI = 0.

**Rates**, with v̂, θ̂ and τ from the midpoint configuration:

```text
q̇ᴹα = τI v̂αI,    q̇ᴮα = τI θ̂αI,    q̇ᵂ = τI v̂zI          α = x, y
```

**Resultants**, with BB = ΣI (B1I² + B2I²), A and BB from the midpoint configuration and t = tn:

```text
Qᴹα += Δt · rm E t A BB / 8        · q̇ᴹα
Qᴮα += Δt · rb E t³ A BB / 192     · q̇ᴮα
Qᵂ  += Δt · rw κ G t A BB / 12     · q̇ᵂ
```

**Forces** at xn+1, added to the internal forces above:

```text
f̂xI += τI Qᴹx,    f̂yI += τI Qᴹy,    m̂xI += τI Qᴮx,    m̂yI += τI Qᴮy,    f̂zI += τI Qᵂ
```

**Coefficients:** rm = rb = rw = 0.05 by default; the usual range is 0.01 to 0.05.

**Hourglass energy** of the step: ΔEhg = Δt Σ Q̄ q̇ over the five modes, with
Q̄ = (Qn + Qn+1)/2. The time loop reports it ([explicit.md](explicit.md#energies)).

**The w-mode constant.** The factor κ G t A BB/12 is derived here. On a square element of
side a, the bilinear mode w = w0 hI has transverse shear energy κ G t (4/3) w0², and
q = τI wI = 4 w0, so matching (1/2) C q² gives C = κ G t/6 = κ G t A BB/12 (A BB = 2 on a
square). Some descriptions of this hourglass control print t³ in this constant, which has the
wrong dimension (N·mm² instead of N). The constant is to be confirmed against Belytschko, Lin
and Tsay (1984), which is in [papers-needed.md](../research/papers-needed.md). The membrane
and bending constants have the right dimensions (N/mm and N·mm per unit rate), and the r
coefficients scale all three.

## Mass and rotary inertia

- **Mass:** element mass me = ρ t0 A0 from the initial thickness and area, a quarter to each
  node. It does not change during the run; mass scaling (FS-232, M2) adds to it.
- **Rotary inertia:** Ie = αe me with αe = max(t0²/12, A0/8), a quarter to each node. The
  nodal rotary inertia is a scalar, the same about every axis, so the angular equation of
  motion is I ω̇ = mext − mint, with no gyroscopic term.
- **Why A/8:** t²/12 is the physical rotary inertia of the fibre. With it alone, the mode
  in which all four nodes rotate together against the transverse shear stiffness has the
  frequency √(κG/(αρ)), which for thin elements exceeds the highest membrane frequency 2c/Ls
  and would cut the time step. The mode stays below the membrane frequency when
  α ≥ κ(1 − ν)Ls²/8, and A/8 satisfies that for every convex element, because Ls² ≤ A and
  κ(1 − ν) < 1. The same scaling appears in Hughes, Liu and Levit (1981).
- **Units:** ρ in t/mm³ (steel: 7.85·10⁻⁹), so me is in tonnes and Ie in t·mm².

## Time step

```text
Δte = Ls / c,    c = √( E / (ρ (1 − ν²)) ),    Ls = A / max(L1, L2, L3, L4)
```

with the current area A and edge lengths LI at xn+1. The global step is
Δt = 0.9 · mine Δte; 0.9 is the time-step factor (SPEC.md). Plasticity does not change c.
The hourglass resultants, the penalty contact (explicit.md) and the scaled rotary inertia are
chosen so that none of them lowers the step.

## Element validity

A from the diagonals is positive even for an inverted or non-convex element. Check the corner
Jacobians at xn+1:

```text
JI = ( (xI+1 − xI) × (xI−1 − xI) ) · ê3 > 0        for I = 1..4, cyclic
```

A corner Jacobian ≤ 0 stops the run with an error that names the element and the step.

## Warping and the BWC correction

The element above is flat: B uses the projected coordinates (x̂, ŷ) and ignores the warping
zw. That is exact for flat elements and an approximation for warped ones; the known weakness
is the twisted-beam test. Belytschko, Wong and Chiang (1992) add a warping correction to the
curvature rates and an improved transverse shear. FormSim has no open source for their
equations, so the paper is in [papers-needed.md](../research/papers-needed.md).

**M1 (proposed, the owner decides):** FS-105 builds the element without the correction, and
the correction is added in M2 with the 2×2 mode (FS-211), once the paper is available. A
blank meshed flat starts with zw = 0, and the M1 dome test bends it only gently.

## Reference values

**Element geometry.** Nodes x1 = (0, 0, 0), x2 = (2, 0, 0.1), x3 = (2.2, 1.5, 0) and
x4 = (−0.1, 1.2, 0.1), from `tools/refcalc/fs_004_theory_m1.py`. The properties of B and τ
listed above hold to 10⁻¹⁶.

| Quantity | Value |
|---|---|
| ê1, ê2, ê3 | (1, 0, 0), (0, 1, 0), (0, 0, 1) |
| x̂ | (−1.025, 0.975, 1.175, −1.125) |
| ŷ | (−0.675, −0.675, 0.825, 0.525) |
| ẑ | (−0.05, 0.05, −0.05, 0.05), so zw = −0.05 |
| A | 2.895 |
| B1 | (−0.207253886010363, 0.259067357512953, 0.207253886010363, −0.259067357512953) |
| B2 | (−0.362694300518135, −0.379965457685665, 0.362694300518135, 0.379965457685665) |
| τ | (1.17098445595855, −0.963730569948187, 0.829015544041451, −1.03626943005181) |
| BB | 0.771981947315513 |
| max LI, Ls | 2.32163735324878, 1.24696477507518 |

A test can rotate and translate this element rigidly: A, B, τ and Ls must not change, and the
frame must rotate with it.

**Gauss–Legendre points** (Abramowitz and Stegun 1964, Table 25.4; checked with 30-digit
arithmetic):

| NIP | ±ζk | wk |
|---|---|---|
| 3 | 0, 0.7745966692414833770359 | 0.8888888888888888888889, 0.5555555555555555555556 |
| 5 | 0, 0.5384693101056830910363, 0.9061798459386639927976 | 0.5688888888888888888889, 0.4786286704993664680413, 0.2369268850561890875143 |
| 7 | 0, 0.4058451513773971669066, 0.7415311855993944398639, 0.9491079123427585245262 | 0.4179591836734693877551, 0.3818300505051189449504, 0.2797053914892766679015, 0.1294849661688696932706 |

**Square element** of side a, thickness t, Young's modulus E: A BB = 2, τ = h, Ls = a and
Δte = a/c.

## Pitfalls

- **The frame comes from the diagonals,** not from an edge cross product. Otherwise ẑ loses
  the ±zw pattern and BaI hI = 0 no longer removes the warping from the membrane rates.
- **Rates at the midpoint, forces at xn+1.** Mixing them up breaks the rigid-rotation test.
- **Engineering shear.** The third Voigt component of Dᵐ and κ̇ is 2d12; the material
  expects exactly that.
- **κ only in the forces,** not in the stored σ31, σ23 and not in the material.
- **Signs:** v̂x = v̂xᵐ + ẑ θ̂y but v̂y = v̂yᵐ − ẑ θ̂x, and the moments are
  m̂ = −∫ ẑ σ dẑ. A sign error here still passes the membrane patch test; the bending tests
  catch it.
- **Thicknesses:** ẑk uses tn, the resultants use tn+1, the mass uses t0.
- **Hourglass:** rates and constants from the midpoint geometry, forces with τ at xn+1, and
  the resultants Q kept as element state between steps.
- **The time step uses the current geometry,** the mass the initial one.

## References

- Belytschko, T., Lin, J.I. & Tsay, C.-S. (1984). Explicit algorithms for the nonlinear
  dynamics of shells. *Comput. Methods Appl. Mech. Eng.* 42:225–251.
- Belytschko, T. & Tsay, C.-S. (1983). A stabilization procedure for the quadrilateral plate
  element with one-point quadrature. *Int. J. Numer. Methods Eng.* 19:405–419.
- Flanagan, D.P. & Belytschko, T. (1981). A uniform strain hexahedron and quadrilateral with
  orthogonal hourglass control. *Int. J. Numer. Methods Eng.* 17:679–706.
- Belytschko, T., Wong, B.L. & Chiang, H.-Y. (1992). Advances in one-point quadrature shell
  elements. *Comput. Methods Appl. Mech. Eng.* 96:93–107.
- Belytschko, T. & Leviathan, I. (1994). Physical stabilization of the 4-node shell element
  with one point quadrature. *Comput. Methods Appl. Mech. Eng.* 113:321–350.
- Hughes, T.J.R. & Winget, J. (1980). Finite rotation effects in numerical integration of
  rate constitutive equations arising in large-deformation analysis. *Int. J. Numer.
  Methods Eng.* 15:1862–1867.
- Hughes, T.J.R., Liu, W.K. & Levit, I. (1981). Nonlinear dynamic finite element analysis of
  shells. In: Wunderlich, W., Stein, E. & Bathe, K.-J. (eds.), *Nonlinear Finite Element
  Analysis in Structural Mechanics*. Springer.
- Belytschko, T., Liu, W.K., Moran, B. & Elkhodary, K. (2014). *Nonlinear Finite Elements for
  Continua and Structures*, 2nd ed. Wiley.
- Abramowitz, M. & Stegun, I.A. (1964). *Handbook of Mathematical Functions*. National Bureau
  of Standards. Table 25.4.
