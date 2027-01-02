# Shell element

The one-point quadrilateral shell of Belytschko, Lin and Tsay (1984), here called the BT
element: corotational, Reissner–Mindlin, four nodes with six degrees of freedom each, one
integration point in the plane and NIP points through the thickness, and hourglass control.
FormSim's fast element mode (ADR-0006) builds on it. The M2 sections add the two
quadrilateral modes of ADR-0006, the C0 triangle, and the mass and time step of every element
type.

| Sections | Complete for | Tasks |
|---|---|---|
| [Nodal variables](#nodal-variables-and-element-state) to [Reference values](#reference-values) | M1 | FS-105 |
| [M2: the two quadrilateral modes](#m2-the-two-quadrilateral-modes) to [The accurate mode](#the-accurate-mode): warped geometry, the BWC correction, the drill treatment, assumed transverse shear, physical stabilization, both modes | M2 | FS-211 |
| [Lobatto points through the thickness](#lobatto-points-through-the-thickness) | M2 | FS-211 |
| [The C0 triangle](#the-c0-triangle) | M2 | FS-212 |
| [Mass and time step of every element type](#mass-and-time-step-of-every-element-type) | M2 | FS-213 |
| [Tests of the M2 elements](#tests-of-the-m2-elements), [Open points](#open-points-m2) and [M2 reference values](#m2-reference-values) | M2 | FS-211 to FS-213 |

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
- **Forces:** the frame, A, B, τ and zw for the nodal forces at time tn+1 are evaluated at
  xn+1.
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
M a = fext − fint. The drilling moment m̂z is zero, so the rotation about ê3 has no stiffness.
For the flat element of M1, in explicit dynamics, that needs no treatment beyond the rotary
inertia; warped elements in M2 need the
[drill treatment](#the-drill-treatment-of-warped-elements).

κ enters here and in the w-mode hourglass constant ([below](#hourglass-control)). The stored
σ31 and σ23 are G times the shear strain, without κ.

## Hourglass control

One-point integration leaves modes with zero strain energy at the centre. In M1 the element
resists them with the elastic hourglass resultants of Belytschko, Lin and Tsay (1984,
section 4 and Appendix B), here BLT, which extend Belytschko and Tsay (1983). The hourglass
shape vector is that of Flanagan and Belytschko (1981):

```text
τI = hI − (hJ x̂J) B1I − (hJ ŷJ) B2I,      h = (1, −1, 1, −1)
```

τ is orthogonal to the linear fields: τI x̂I = τI ŷI = 0 and ΣI τI = 0. In M2 the fast mode
uses the physical stabilization of Belytschko and Leviathan (1994a) by default and keeps this
control as its BLT variant ([M2](#m2-the-two-quadrilateral-modes); FS-211; the owner's
decision of 2026-12-13, noted in ADR-0006).

**Rates**, with v̂, θ̂, τ and zw from the midpoint configuration (BLT eqs. 4.6 and B.11):

```text
q̇ᴹx = τI v̂xI − zw ΣI θ̂yI,    q̇ᴹy = τI v̂yI + zw ΣI θ̂xI
q̇ᴮα = τI θ̂αI,    q̇ᵂ = τI v̂zI                                  α = x, y
```

**The warping terms** −zw ΣI θ̂yI and +zw ΣI θ̂xI are BLT's correction (B.11), with their
angular velocity ω̂ taken as the mean nodal angular velocity (1/4) ΣI θ̂I. Without them, a
rigid rotation of a warped element gives τI v̂αI = 4 zw (ω̂y, −ω̂x), so the hourglass
resultants grow and resist the rotation. Because ẑI = zw hI holds exactly with this frame,
the correction removes the rates of any rigid motion exactly; on a flat element it vanishes.
BLT's eq. B.10 prints the opposite sign; their eqs. B.6 and B.11 agree with the form here.

**Resultants**, with BB = ΣI (B1I² + B2I²), A and BB from the midpoint configuration and
t = tn (BLT eqs. 4.7 and 4.8):

```text
Qᴹα += Δt · rm E t A BB / 8        · q̇ᴹα
Qᴮα += Δt · rb E t³ A BB / 192     · q̇ᴮα
Qᵂ  += Δt · rw κ G t³ BB / 12      · q̇ᵂ
```

**Forces** at xn+1, with τ and zw at xn+1, added to the internal forces above:

```text
f̂xI += τI Qᴹx,    f̂yI += τI Qᴹy,    f̂zI += τI Qᵂ
m̂xI += τI Qᴮx + zw Qᴹy,    m̂yI += τI Qᴮy − zw Qᴹx
```

The moments zw Qᴹy and −zw Qᴹx are the forces conjugate to the warping terms of the rates,
derived here: BLT correct the rates but keep the nodal forces of their eq. 4.10. Without
these moments, the hourglass forces of a warped element have the net moment
(−4 zw Qᴹy, 4 zw Qᴹx, 0) about the centroid, so they are not in equilibrium, and their power
is not Q · q̇. With them, the forces are self-equilibrated and
ΣI (f̂I · v̂I + m̂I · θ̂I) = Qᴹ · q̇ᴹ + Qᴮ · q̇ᴮ + Qᵂ q̇ᵂ.

**Coefficients:** rm, rb and rw; BLT give the range 0.01 to 0.05. The project sets each of them within
0 < r ≤ 0.1 (ADR-0009), and the default is 0.05 for each
([SPEC.md, Defaults](../../SPEC.md#defaults)). The reference values below use 0.05.

**Moduli:** M1 uses the elastic E and G (the owner's decision of 2026-12-13, noted in
ADR-0006). For elastic-plastic materials BLT use E = ½ Ĉαα, the mean of the in-plane tangent
moduli, which needs the tangent that M1 does not compute
([material.md](material.md#return-mapping)). In plastic regions the elastic moduli resist
hourglass modes more than BLT's tangent does; the hourglass energy
([explicit.md](explicit.md#energies)) shows how much that matters. Belytschko and Leviathan
(1994a, §6.3.4) note that the choice of moduli for the stabilizing forces has not been
studied completely. They use the tangent, and in their elastic, perfectly plastic
cylindrical panel the elastic modulus instead made little difference. That remark concerns
their own stabilization ([Physical stabilization](#physical-stabilization)), so it supports
the elastic moduli here only indirectly.

**Hourglass energy** of the step: ΔEhg = Δt Σ Q̄ q̇ over the five modes, with
Q̄ = (Qn + Qn+1)/2. The time loop reports it ([explicit.md](explicit.md#energies)).

**Sign of Ehg.** With constant factors C (CM, CB, CW), Ehg = Σ Q²/(2C) is never negative.
But C takes t, A and BB from the midpoint configuration, with t³ in the bending and w-modes,
so it changes during a run. A mode loaded by a with C1 and unloaded with C2 < C1 ends at
Ehg = (C2 − C1) a²/2 < 0, with the resultant (C1 − C2) a left over, and nothing is wrong.
So an element that thins while its hourglass modes unload can make Ehg slightly negative.
The same holds for the physical stabilization of M2, whose resultants are integrated in the
same rate form. A negative Ehg beyond a few percent of the internal energy Eint points to an
error; FS-290's check bounds |Ehg|/Eint ≤ 10 % from tr on (ADR-0013).

**The w-mode constant has t³ and no A** (BLT eq. 4.8). It scales with the bending stiffness,
and that matters because the w-mode also resists physical twist. Under a pure twist
w = k x y with the Kirchhoff rotations, the element carries the twist in κ̇12 with no
transverse shear at the centre, but the nodal pattern of x y on a square is the hourglass
vector h, so q̇ᵂ = k a² on a square of side a, not zero. The w-mode then adds rw κ/2 ≈ 2.1 % to
the twist stiffness at rw = 0.05, whatever the element size. A constant proportional to t A
instead, rw κ G t A BB/12, which matches the fully integrated transverse shear energy of the
bilinear mode w = h, adds rw κ (a/t)²/2: 8 % at a/t = 2, 33 % at a/t = 4 and 208 % at
a/t = 10. That is shear locking in twist, and it grows with the element size.

**Dimensions:** Δt q̇ᴹ and Δt q̇ᵂ are displacements and Δt q̇ᴮ a rotation, so the membrane and
w-mode constants are in N/mm and the bending constant in N·mm, and Qᴹ and Qᵂ are forces and
Qᴮ a moment.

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
  α ≥ κ(1 − ν)Ls²/8, and A0/8 satisfies that at the start for every convex element, because
  Ls² ≤ A and κ(1 − ν) < 1. The same scaling appears in Hughes, Liu and Levit (1981).
- **Under stretch:** αe uses the initial area, but Ls follows the current geometry. Under an
  equibiaxial stretch λ of a square element (thickness and area change with the volume kept),
  the mode reaches ω = 2√(κ(1 − ν)) λ c/Ls. It passes the membrane limit 2c/Ls beyond about
  29 % stretch (λ² > 1/(κ(1 − ν))), and ωΔt passes 2 at the factor 0.9 beyond about 43 %.
- **Units:** ρ in t/mm³ (steel: 7.85·10⁻⁹), so me is in tonnes and Ie in t·mm².

## Time step

```text
Δte = Ls / c,    c = √( E / (ρ (1 − ν²)) ),    Ls = A / max(L1, L2, L3, L4)
```

with the current area A and the 3-D edge lengths LI = |xI+1 − xI| at xn+1. On a warped
element, edges projected onto the element plane give a different Ls (for the reference
element, 1.24812 instead of 1.24697). The global step is Δt = 0.9 · mine Δte; 0.9 is the
time-step factor (SPEC.md). Plasticity does not change c.

Δte estimates the stable step but does not bound it: [explicit.md](explicit.md#central-differences)
gives the margins that the factor 0.9 leaves, and the exception of a single free element.
The membrane hourglass stiffness is included in those margins, the penalty contact adds at
most 0.1 per tool to ω²Δt² ([explicit.md](explicit.md#contact-in-m1)), and the scaled rotary
inertia keeps the rotation mode below the membrane limit up to about 29 % equibiaxial
stretch ([above](#mass-and-rotary-inertia)).

## Element validity

A from the diagonals is positive even for an inverted or non-convex element. Check the corner
Jacobians at xn+1:

```text
JI = ( (xI+1 − xI) × (xI−1 − xI) ) · ê3 > 0        for I = 1..4, cyclic
```

A corner Jacobian ≤ 0 stops the run with an error that names the element and the step.

**Warping in M1** (the owner's decision, 2026-12-13): the element above is flat. B uses the
projected coordinates (x̂, ŷ) and ignores the warping zw, which is exact for flat elements
and an approximation for warped ones. FS-105 builds it so, and M2 adds the warping
correction, the drill treatment and the 2×2 mode ([M2](#m2-the-two-quadrilateral-modes)). A
blank meshed flat starts with zw = 0, and the M1 dome test bends it only gently. The
hourglass control of M1 already handles warped elements in rigid motion
([above](#hourglass-control)).

## Reference values

From `tools/refcalc/fs_004_theory_m1.py`, with E = 207 000 MPa and ν = 0.28
(G = 80 859.375 MPa) as in [material.md](material.md#reference-values), κ = 5/6 and
rm = rb = rw = 0.05.

**Element geometry.** Nodes x1 = (0, 0, 0), x2 = (2, 0, 0.1), x3 = (2.2, 1.5, 0) and
x4 = (−0.1, 1.2, 0.1). The properties of B and τ listed above hold to 10⁻¹⁵.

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
| max LI, Ls (3-D edge lengths) | 2.32163735324878, 1.24696477507518 |
| CM, CB, CW at t = 1 mm | 2891.38601036269 N/mm, 120.474417098446 N·mm, 216.742978372275 N/mm |
| CM, CB, CW at t = 0.8 mm | 2313.10880829016 N/mm, 61.6829015544042 N·mm, 110.972404926605 N/mm |

CM, CB and CW are the factors of Δt q̇ in the three resultant updates.

**Rotated copy:** x′I = R xI + d with d = (10, −5, 3), where R is the rotation by 0.7 rad
about u = (1, 2, 3)/√14: R = I + sin(0.7) K + (1 − cos(0.7)) K², with K the skew matrix of u.
Its frame is R E:

| Base vector | Value |
|---|---|
| ê1′ | (0.781639173907025, 0.550117230704358, −0.293957878438581) |
| ê2′ | (−0.482929284214212, 0.832030133774635, 0.272956338888314) |
| ê3′ | (0.394739798173800, −0.0713924994178758, 0.916015066887317) |

Its x̂, ŷ, ẑ, A, B, τ and Ls are those of the table above to 10⁻¹³.

**Rigid motion** of the reference element, with the angular velocity ω̂Δt = (0.003, 0.01, 0.02)
and the translation v0Δt = (0.5, −0.2, 0.1) (the frame is the identity, so global and element
components agree): the uncorrected membrane rates are
τI v̂αI Δt = 4 zw (ω̂y, −ω̂x) Δt = (−0.002, 0.0006). With the warping terms, the membrane
rates are zero to round-off, and so are q̇ᴮ and q̇ᵂ.

**Hourglass forces:** for any resultants, the net force and the net moment about the
centroid are zero to round-off, and ΣI (f̂I · v̂I + m̂I · θ̂I) = Q · q̇ for any velocities. The
script checks both with random values.

**Gauss–Legendre points** (Abramowitz and Stegun 1964, Table 25.4; checked with 30-digit
arithmetic):

| NIP | ±ζk | wk |
|---|---|---|
| 3 | 0, 0.7745966692414833770359 | 0.8888888888888888888889, 0.5555555555555555555556 |
| 4 | 0.3399810435848562648027, 0.8611363115940525752239 | 0.6521451548625461426269, 0.3478548451374538573731 |
| 5 | 0, 0.5384693101056830910363, 0.9061798459386639927976 | 0.5688888888888888888889, 0.4786286704993664680413, 0.2369268850561890875143 |
| 6 | 0.2386191860831969086305, 0.6612093864662645136614, 0.9324695142031520278123 | 0.4679139345726910473899, 0.3607615730481386075698, 0.1713244923791703450403 |
| 7 | 0, 0.4058451513773971669066, 0.7415311855993944398639, 0.9491079123427585245262 | 0.4179591836734693877551, 0.3818300505051189449504, 0.2797053914892766679015, 0.1294849661688696932706 |
| 8 | 0.1834346424956498049395, 0.5255324099163289858177, 0.7966664774136267395916, 0.9602898564975362316836 | 0.3626837833783619829652, 0.3137066458778872873380, 0.2223810344533744705444, 0.1012285362903762591525 |
| 9 | 0, 0.3242534234038089290385, 0.6133714327005903973087, 0.8360311073266357942994, 0.9681602395076260898356 | 0.3302393550012597631645, 0.3123470770400028400686, 0.2606106964029354623187, 0.1806481606948574040585, 0.08127438836157441197189 |

**Square element** of side a and thickness t: A BB = 2, τ = h, Ls = a, Δte = a/c,
CM = rm E t/4, CB = rb E t³/96 and CW = rw κ G t³/(6a²). Under the pure twist w = k x y,
q̇ᵂ = k a².

## M2: the two quadrilateral modes

ADR-0006 gives the quadrilateral two modes. Both keep the frame, A, B, the nodal variables,
the [configurations](#which-configuration) and the
[through-thickness integration](#through-thickness-integration) of M1:

| Mode | In-plane integration | Curvature rates | Transverse shear | Nonconstant strain fields |
|---|---|---|---|---|
| Fast | one point | with the [BWC correction](#the-bwc-warping-correction) | constant part of the [assumed shear](#assumed-transverse-shear) | [physical stabilization](#physical-stabilization) |
| Accurate (the default) | 2×2 Gauss points | with the BWC correction | assumed shear at each point | integrated at the Gauss points |

Both modes apply the [drill treatment](#the-drill-treatment-of-warped-elements) to the
nodal velocities before they compute any rate, and its transpose to the nodal forces. On a
flat element the BWC correction and the drill treatment change nothing. On a parallelogram,
flat or warped, the two modes have the same linear stiffness (checked to 10⁻¹²); they differ
on other shapes and once the material yields.

**M1's element stays available.** The fast mode has two variants, chosen by an explicit
option: physical (M2's default, the sections below) and BLT, which is M1's element exactly:
BT shear, no BWC correction, no drill treatment and BLT's hourglass control with rm, rb and
rw. FS-105's tests run against the BLT variant. The mode and the variant are fields of the
project file (open point 7).

**Element state:**

- fast mode: as in M1, with six stabilization resultants (Qᵐx, Qᵐy, Qᵇx, Qᵇy, Qˢx, Qˢy) in
  place of BLT's five;
- accurate mode: at each of the four Gauss points, the NIP layer states and the transverse
  shear stresses (σ31, σ23); the thickness t, one value per element; no hourglass
  resultants.

**Order:** [Warped geometry](#warped-geometry), [the BWC correction](#the-bwc-warping-correction),
[the drill treatment](#the-drill-treatment-of-warped-elements) and
[assumed shear](#assumed-transverse-shear) serve both modes.
[Physical stabilization](#physical-stabilization) and [The fast mode](#the-fast-mode)
complete the fast mode, and [The accurate mode](#the-accurate-mode) builds on all of them.

## Warped geometry

The nodes have the natural coordinates ξI = (−1, 1, 1, −1) and ηI = (−1, −1, 1, 1), and
hI = ξI ηI as above. Write (ξ·x̂) = ξI x̂I, and likewise (ξ·ŷ), (η·x̂), (η·ŷ), (h·x̂) and
(h·ŷ). The bilinear map of the projected element has the Jacobian (rows ∂/∂ξ and ∂/∂η of
x̂ and ŷ)

```text
J(ξ, η) = ¼ [ (ξ·x̂) + η (h·x̂)     (ξ·ŷ) + η (h·ŷ) ]
            [ (η·x̂) + ξ (h·x̂)     (η·ŷ) + ξ (h·ŷ) ]

det J = A/4 + j1 ξ + j2 η
j1 = ( (ξ·x̂)(h·ŷ) − (ξ·ŷ)(h·x̂) ) / 16,     j2 = ( (h·x̂)(η·ŷ) − (h·ŷ)(η·x̂) ) / 16
```

J0 = J(0, 0) is the Jacobian matrix at the centre, with det J0 = A/4; the scalars j1 and j2
are zero on a parallelogram. det J at corner I is a quarter of the corner Jacobian JI of
[Element validity](#element-validity).

**Hourglass vector** of Belytschko and Leviathan (1994a), here BL94: γI = τI/4, so
γI hI = 1, γI x̂I = γI ŷI = 0 and ΣI γI = 0. With it, the exact derivatives of the bilinear
shape functions split into the constant part and an hourglass part (BL94 eqs. 3.25, 3.26):

```text
NI,x̂ = B1I + h,x̂ γI,     NI,ŷ = B2I + h,ŷ γI
h,x̂ = ( (η·ŷ) η − (ξ·ŷ) ξ ) / (4 det J),     h,ŷ = ( (ξ·x̂) ξ − (η·x̂) η ) / (4 det J)
```

with det J at the same point (ξ, η).

**Fibre tilts.** The warped element's mid-surface is ẑ = zw ξη over the projected element.
Its normal at corner I is along (−txI, −tyI, 1) with

```text
txI = zw h,x̂(ξI, ηI),     tyI = zw h,ŷ(ξI, ηI)         (det J at the corner)
```

That is exactly the direction of the corner normal (xI+1 − xI) × (xI−1 − xI) in the element
frame (checked). The fibre of node I is taken along it. On a flat element, tI = 0.

## The BWC warping correction

Belytschko, Wong and Chiang (1992), here BWC, add the effect of the warping to the curvature
rates. With the fibres along the normals of the warped mid-surface, a point at height ẑ on a
fibre lies off the mid-surface point in the plane by −ẑ zw ∇h, so the Jacobian at height ẑ
is J0 + ẑ J′ with the matrix J′ = −zw ∂(∇h)/∂(ξ, η). Expanding the inverse to first order in
ẑ (and, like BWC, ignoring the change of det J with ẑ) adds in-plane velocity terms to the
curvature rates:

```text
κ̇x  += Bᶜ1I v̂xI
κ̇y  += Bᶜ2I v̂yI
κ̇xy += Bᶜ1I v̂yI + Bᶜ2I v̂xI

Bᶜ1 = (2 zw / A²) [x̂13, x̂42, x̂31, x̂24],     Bᶜ1I = (zw / A²) ( (ξ·x̂) ηI + (η·x̂) ξI )
Bᶜ2 = (2 zw / A²) [ŷ13, ŷ42, ŷ31, ŷ24],     Bᶜ2I = (zw / A²) ( (ξ·ŷ) ηI + (η·ŷ) ξI )
```

The bracketed forms are BWC's eq. 30b and equal BL94's eq. 3.34; the forms on the right are
the same vectors. The script checks all of them against the derivation above, carried out
numerically in 30-digit arithmetic. ΣI BᶜaI = 0 and BᶜaI hI = 0, and Bᶜ = 0 on a flat
element. BWC also give a variant that couples the curvature to the translations of flat
elements too; it is not used.

**Forces** from the power −A m̂ · κ̇:

```text
f̂xI += −A ( Bᶜ1I m̂11 + Bᶜ2I m̂12 ),     f̂yI += −A ( Bᶜ2I m̂22 + Bᶜ1I m̂12 )
```

**Rigid spin.** For a rigid rotation ω about ẑ (v̂xI = −ω ŷI, v̂yI = ω x̂I) the term gives

```text
κ̇ = (ω zw / A²) ( −s, s, 2 ((ξ·x̂)(η·x̂) − (ξ·ŷ)(η·ŷ)) ),     s = (ξ·x̂)(η·ŷ) + (ξ·ŷ)(η·x̂)
```

which is not zero: on its own, the correction makes a warped element resist a rigid spin.
The [drill treatment](#the-drill-treatment-of-warped-elements) removes it.

**Improved transverse shear.** BWC also replace the BT shear: they form the shear at each
node from the shear strains of the two edges that meet there and interpolate it to the
centre (their eqs. 31 to 36). M2 uses the [assumed shear](#assumed-transverse-shear) of
Dvorkin and Bathe instead (open point 2): its constant part is the fast mode's shear and its
full field the accurate mode's, so both modes share one formulation, and BL94 build their
shear stabilization on its nonconstant part. The assumed shear gives zero shear for
Kirchhoff modes; M1's BT shear does not ([values](#m2-reference-values)).

## The drill treatment of warped elements

The element uses the nodal rotations about x̂ and ŷ only. Two problems follow for warped
elements in a mesh with six degrees of freedom per node.

1. **Rigid spin:** the BWC term resists a rigid rotation about ẑ ([above](#the-bwc-warping-correction)).
2. **Hinges:** each element's free nodal rotations are those about its own ê3, so two
   neighbours see a node's rotation through different planes. Flat neighbours both contain
   their shared edge, so their free axes differ by a vector perpendicular to that edge, and
   a kink about the edge still costs bending energy. A warped element's edges leave its
   projection plane (their ends lie at ±zw), so the free axes of two warped neighbours
   differ by a vector with a component along their shared edge: a large rotation about the
   nearly common normal costs nothing and opens a hinge along the edge. Only the drilling
   springs of a static solve hold the hinges, so the result depends on them: in the twisted
   beam (fast mode, t = 0.32) with the rigid spin removed but the hinges left, the 12 × 2
   mesh deflects 155 and 339 times the reference values with springs of 10⁻⁸, and the
   in-plane factor goes from 110 to 155 for springs from 10⁻⁶ to 10⁻¹⁰
   ([values](#m2-reference-values)). M1's BT element has the same defect.

**Treatment.** Before any rate is computed, the element's nodal velocities in its frame are
mapped to treated velocities:

```text
Ω    = ½ ( B1I v̂yI − B2I v̂xI )                        the element's rigid spin
v̄xI = v̂xI + Ω ŷI,    v̄yI = v̂yI − Ω x̂I,    θ̄zI = θ̂zI − Ω            spin removed
θ̄xI = θ̂xI + txI θ̄zI,    θ̄yI = θ̂yI + tyI θ̄zI                        fibre rotation
```

v̂z is unchanged. Every rate of both modes (Dᵐ, κ̇ with the BWC term, the assumed shear and
the generalized rates of the stabilization) then uses (v̄x, v̄y, v̂z, θ̄x, θ̄y) in place of
(v̂x, v̂y, v̂z, θ̂x, θ̂y). θ̄z enters only through the tilts.

- **Spin removed:** the first line subtracts the rigid rotation about ẑ from all nodal
  velocities, nodal rotations included. Since ½ (B1I x̂I + B2I ŷI) = 1, it is a projection:
  applying it twice changes nothing. Dᵐ does not change.
- **Fibre rotation:** to first order in zw, (θ̄yI, −θ̄xI) is the in-plane velocity of the
  tip of the fibre (−txI, −tyI, 1) turning with the nodal angular velocity; a drilling
  rotation moves a tilted fibre. A nodal rotation about the fibre itself gives
  θ̄xI = θ̄yI = 0 and no rate at all.

The free nodal rotations are now those about the corner normals. At an end of an edge that
two neighbours share, both corner normals are perpendicular to the edge (each is the cross
product of two edges at that corner, one of them the shared edge), so a drilling rotation no
longer opens a hinge, as for flat elements. The twisted beam then gives 0.985 and 0.915 of
the reference values at t = 0.32, and 0.972 and 0.970 at t = 0.0032, and the drilling
springs no longer matter: springs of 10⁻², 10⁻⁶ or 10⁻¹⁰ instead of 10⁻⁸ change these values
by at most 5·10⁻¹¹ at t = 0.32 and 3·10⁻⁷ at t = 0.0032, the solve's round-off there (both
modes). In this mesh the edges at each node lie in one plane, so the elements at a node
share their corner normal, and the node keeps one free drilling rotation about it, which the
load does not excite.

After the treatment, the rates of all six rigid-body modes are zero in both modes and at
every Gauss point (checked to 10⁻¹⁴). With tilts evaluated with det J0 instead of det J at
the corners, the spin removal would not be needed for the BWC term: the BWC curvature of a
rigid spin is exactly minus the curvature of these tilts' drilling term (checked), so the
BWC term and the fibre rotation are the two first-order parts of one correction. The corner
tilts are used because they make the free axes exactly perpendicular to the shared edges. On
a flat element, tI = 0 and Bᶜ = 0, and the treatment changes no rate: the patch tests and
the time steps of flat meshes are those without it.

**Forces.** The element computes nodal forces f̄ and moments m̄ from the treated rates, as
the sections below give them, with no drilling moment, and maps them back with the
transpose:

```text
m̂zI = txI m̄xI + tyI m̄yI
Mz  = ΣI ( x̂I f̄yI − ŷI f̄xI ) + ΣI m̂zI
f̂xI = f̄xI + ½ B2I Mz,     f̂yI = f̄yI − ½ B1I Mz
f̂zI = f̄zI,     m̂xI = m̄xI,     m̂yI = m̄yI
```

These forces have zero moment about ẑ, drilling moments included, and their power on the
nodal velocities equals that of f̄ and m̄ on the treated velocities (checked with random
values). A warped element now has drilling moments, so its nodal rotations about ê3 carry
some stiffness; the highest frequency of a warped mesh does not rise
([Mass and time step](#mass-and-time-step-of-every-element-type)).

**Literature.** BL94 (§6 and §6.3.3) state that warped elements in a program with six
degrees of freedom per node need a projection so that drilling rotations produce no strain,
and that their twisted-beam results are unusable without it. They refer to Belytschko and
Leviathan (1994b), here BL94b, which presents two schemes, a drill projection and a full
projection; BL94's own twisted-beam results used the drill projection. BL94b has not been
accessed ([papers-needed.md](../research/papers-needed.md)). The treatment above is derived
in this chapter and tested by the script, and the owner adopted it (open point 1): if BL94b's
projection differs, only the map and its transpose change.

## Assumed transverse shear

Dvorkin and Bathe (1984) interpolate the transverse shear from the midpoints of the edges
(the MITC4 field). With the treated velocities, the shear strain rate along edge I→J times
its length is

```text
γIJ = (v̂zJ − v̂zI) + ½ (θ̄yI + θ̄yJ)(x̂J − x̂I) − ½ (θ̄xI + θ̄xJ)(ŷJ − ŷI)
```

written γ12, γ43, γ14 and γ23 for the edges 1→2 and 4→3 (along ξ) and 1→4 and 2→3 (along
η). The covariant shear at (ξ, η) and its components in the element frame are

```text
γξ = ¼ ( (1 − η) γ12 + (1 + η) γ43 ),     γη = ¼ ( (1 − ξ) γ14 + (1 + ξ) γ23 )
(γ̇31, γ̇23) = J(ξ, η)⁻¹ (γξ, γη)
```

- **Constant part** (fast mode): γ̇0 = J0⁻¹ (¼ (γ12 + γ43), ¼ (γ14 + γ23)), with the matrix
  J0 = J(0, 0). It equals BL94's eq. 3.38 (checked).
- **Nonconstant parts** (BL94 eq. 5.9): q̇ˢx = 4 (γ43 − γ12) and q̇ˢy = 4 (γ23 − γ14). With
  J ≈ J0 the field is

  ```text
  γ̇(ξ, η) = γ̇0 + (η / 16A) ( (η·ŷ), −(η·x̂) ) q̇ˢx + (ξ / 16A) ( −(ξ·ŷ), (ξ·x̂) ) q̇ˢy
  ```

- **Full field** (accurate mode): the covariant formula at each Gauss point, with J there.

All of them are zero for Kirchhoff modes, quadratic w with its Kirchhoff rotations, and the
constant shear state w = a x̂ + b ŷ with θ = 0 gives γ̇ = (a, b) at the centre and at every
Gauss point of a warped, non-parallelogram element (checked): its covariant strains are
J (a, b) at every point, so the full field returns (a, b) only with J at the point, not with
J0 or Jᵀ.

**Forces.** If S12, S43, S14 and S23 are the factors of γ12, γ43, γ14 and γ23 in the power,
each edge I→J with its factor S adds

```text
f̄zJ += S,    f̄zI −= S,    m̄yI += ½ S (x̂J − x̂I),    m̄yJ += ½ S (x̂J − x̂I),
m̄xI −= ½ S (ŷJ − ŷI),    m̄xJ −= ½ S (ŷJ − ŷI)
```

For the constant part, (g1, g2) = A κ J0⁻ᵀ (f̂31, f̂23), and S12 = S43 = g1/4 and
S14 = S23 = g2/4.

## Physical stabilization

BL94 replace hourglass control with the stiffness of the nonconstant strain fields of the
bilinear element, integrated in closed form.

**Generalized strain rates**, with the treated velocities and the midpoint configuration:

```text
q̇ᵐx = γI v̄xI − ¼ zw ΣI θ̄yI,     q̇ᵐy = γI v̄yI + ¼ zw ΣI θ̄xI        membrane
q̇ᵇx = γI θ̄xI,     q̇ᵇy = γI θ̄yI                                      bending
q̇ˢx = 4 (γ43 − γ12),     q̇ˢy = 4 (γ23 − γ14)                        shear
```

q̇ᵐ is BLT's q̇ᴹ/4, with the same warping terms ([Hourglass control](#hourglass-control)). The
nonconstant fields they scale are

```text
Dᵐ:  ( h,x̂ q̇ᵐx,     h,ŷ q̇ᵐy,     h,ŷ q̇ᵐx + h,x̂ q̇ᵐy )
κ̇:   ( h,x̂ q̇ᵇy,    −h,ŷ q̇ᵇx,     h,ŷ q̇ᵇy − h,x̂ q̇ᵇx )
```

and the shear field of [Assumed transverse shear](#assumed-transverse-shear).

**Integrals** with J ≈ J0, in closed form (BL94, Appendix B):

```text
Hxx = ∫ h,x̂² dA      = ( (ξ·ŷ)² + (η·ŷ)² ) / 3A
Hyy = ∫ h,ŷ² dA      = ( (ξ·x̂)² + (η·x̂)² ) / 3A
Hxy = ∫ h,x̂ h,ŷ dA  = −( (ξ·x̂)(ξ·ŷ) + (η·x̂)(η·ŷ) ) / 3A
```

With the exact det J they differ by +0.5 %, +0.8 % and −2.8 % on the reference element; BL94
use J0, and so does M2.

**Stiffness**, with C1 = E/(1 − ν²), C2 = ν C1 and C3 = G (BL94 eqs. 5.20 to 5.22 and
Appendix B):

```text
Km = t      [ C1 Hxx + C3 Hyy       (C2 + C3) Hxy    ]
            [ (C2 + C3) Hxy         C1 Hyy + C3 Hxx  ]
Kb = t³/12  [ C1 Hyy + C3 Hxx      −(C2 + C3) Hxy    ]
            [ −(C2 + C3) Hxy        C1 Hxx + C3 Hyy  ]
ksx = t κ G ( (η·x̂)² + (η·ŷ)² ) / 768A,     ksy = t κ G ( (ξ·x̂)² + (ξ·ŷ)² ) / 768A
```

These are the energies of the nonconstant fields: q̇ᵐ · Km q̇ᵐ = t ∫ Dᵐ · C Dᵐ dA for the
membrane field, and likewise for Kb and ks (checked against 2×2 quadrature with J0). BL94
leave out the coupling of the constant and nonconstant shear fields (their eq. 4.13), and so
does M2.

**Resultants**, integrated in rate form (BL94, Remark 5.2), with t = tn and A and H from the
midpoint configuration:

```text
Qᵐ += Δt Km q̇ᵐ,     Qᵇ += Δt Kb q̇ᵇ,     Qˢx += Δt ksx q̇ˢx,     Qˢy += Δt ksy q̇ˢy
```

**Forces** at xn+1, with γ, zw and the edges at xn+1:

```text
f̄xI += γI Qᵐx,     f̄yI += γI Qᵐy
m̄xI += γI Qᵇx + ¼ zw Qᵐy,     m̄yI += γI Qᵇy − ¼ zw Qᵐx
shear: S12 = −4 Qˢx,  S43 = 4 Qˢx,  S14 = −4 Qˢy,  S23 = 4 Qˢy, as in Assumed transverse shear
```

**Hourglass energy** of the step: ΔEhg = Δt (Q̄ᵐ · q̇ᵐ + Q̄ᵇ · q̇ᵇ + Q̄ˢ · q̇ˢ), with Q̄ the
mean of the resultants at the start and the end of the step. Its sign behaves as in
[Hourglass control](#hourglass-control).

**Moduli.** The stiffness above uses the elastic C1, C2 and C3, as M1 does (open point 3).
Belytschko and Leviathan (1994a, §6.3.4) note that the moduli of the stabilizing forces have
not been studied completely; they use the tangent, and in their elastic, perfectly plastic
panel the elastic modulus made little difference. That remark concerns their own
stabilization, whose resultants come from the energy of the nonconstant fields. M1's BLT
control is a different construction, scaled by rm, rb and rw, so the remark supports M1's
elastic moduli only indirectly.

**In-plane bending.** Km is the stiffness of the fully integrated bilinear membrane, which
is too stiff in in-plane bending of elongated elements (shear locking of the 4-node
membrane). The flat 12 × 2 strip of the twisted beam, loaded in its plane, deflects 0.738
of beam theory in both modes (triangles 0.393). The twisted beam's out-of-plane case bends
the strip in its plane near the root, which probably explains its 0.915. Open point 4.

## The fast mode

One step of a fast-mode element, rates at the midpoint configuration and forces at xn+1 as
in [Which configuration](#which-configuration):

1. Frame, x̂, ŷ, zw, A, B, γ, the six sums, J0, the tilts and Bᶜ.
2. The treated velocities.
3. Rates at the centre: Dᵐ, κ̇ with the BWC term, the constant assumed shear γ̇0, and q̇ᵐ,
   q̇ᵇ and q̇ˢ.
4. The layers, as in [Through-thickness integration](#through-thickness-integration), with
   Gauss or [Lobatto](#lobatto-points-through-the-thickness) points.
5. Transverse shear stresses: σ31 += G Δt γ̇31 and σ23 += G Δt γ̇23, with γ̇0.
6. The stabilization resultants.
7. At xn+1, the forces from the resultants, then the transpose of the drill treatment, then
   fI = E f̂I and mI = E m̂I:

```text
f̄xI = A ( B1I f̂11 + B2I f̂12 ) − A ( Bᶜ1I m̂11 + Bᶜ2I m̂12 )
f̄yI = A ( B2I f̂22 + B1I f̂12 ) − A ( Bᶜ2I m̂22 + Bᶜ1I m̂12 )
m̄xI = A ( B2I m̂22 + B1I m̂12 )
m̄yI = −A ( B1I m̂11 + B2I m̂12 )
+ the shear forces of the constant assumed shear (S12 = S43 = g1/4, S14 = S23 = g2/4)
+ the stabilization forces
```

The power check of FS-105 becomes, with every rate from the treated velocities:
ΣI (f̂I · v̂I + m̂I · θ̂I) = A [f̂ · Dᵐ − m̂ · κ̇ + κ (f̂31 γ̇31 + f̂23 γ̇23)] + Qᵐ · q̇ᵐ +
Qᵇ · q̇ᵇ + Qˢ · q̇ˢ.

The stiffness has the six rigid-body modes and the four nodal rotations about the corner
normals as its zero-energy modes (rank 14 of 24); M1's BT element has rank 13, since BLT's
five modes leave one more.

## The accurate mode

The accurate mode integrates the membrane, bending and shear energies at the 2×2 Gauss
points (ξg, ηg) = (±1/√3, ±1/√3), each with the weight wg = det J(ξg, ηg), so Σg wg = A.
With the treated velocities, at each point:

```text
Dᵐ(g) = Dᵐ0 + ( h,x̂ q̇ᵐx,     h,ŷ q̇ᵐy,     h,ŷ q̇ᵐx + h,x̂ q̇ᵐy )
κ̇(g)  = κ̇0  + ( h,x̂ q̇ᵇy,    −h,ŷ q̇ᵇx,     h,ŷ q̇ᵇy − h,x̂ q̇ᵇx )
γ̇(g)  = J(ξg, ηg)⁻¹ (γξ, γη) at (ξg, ηg)
```

Dᵐ0 and κ̇0 are the fast mode's centre rates, κ̇0 with the BWC term (BWC and BL94 evaluate it
at the centre only), q̇ᵐ and q̇ᵇ the generalized rates of
[Physical stabilization](#physical-stabilization), and h,x̂ and h,ŷ use det J at the point.
Each has a second form, which the script checks at a Gauss point of the reference element:
Dᵐ(g) is the exact bilinear derivative of v̄ plus the warping terms of q̇ᵐ; κ̇(g) is the exact
bilinear derivative of θ̄ plus the centre's BWC term; and γ̇(g) comes from the covariant
strains at the edge midpoints, with v̂z and θ̄ interpolated by the shape functions there,
transformed with J(ξg, ηg).

- **Layers:** NIP points through the thickness at each Gauss point, with ẑk from tn.
- **Transverse shear stresses** at each Gauss point: σ31(g) += G Δt γ̇31(g) and
  σ23(g) += G Δt γ̇23(g).
- **Thickness,** one value per element (open point 5): Δε33 = (1/A) Σg wg Δε33(g), with
  Δε33(g) the through-thickness mean at the point, and tn+1 = tn exp(Δε33).
- **Resultants** f̂(g), m̂(g), f̂31(g) and f̂23(g) at each point, with t = tn+1.

**Forces** at xn+1, from the power of the Gauss points:

```text
power:          Σg wg ( f̂ · Dᵐ − m̂ · κ̇ + κ (f̂31 γ̇31 + f̂23 γ̇23) ) at (ξg, ηg)
constant part:  the fast mode's membrane, bending and BWC forces with A f̂ and A m̂
                replaced by F = Σg wg f̂(g) and M = Σg wg m̂(g)
nonconstant:    Qᵐx = Σg wg ( f̂11 h,x̂ + f̂12 h,ŷ ),      Qᵐy = Σg wg ( f̂22 h,ŷ + f̂12 h,x̂ )
                Qᵇx = Σg wg ( m̂22 h,ŷ + m̂12 h,x̂ ),      Qᵇy = −Σg wg ( m̂11 h,x̂ + m̂12 h,ŷ )
                with the membrane and bending forces of Physical stabilization
shear:          (G1, G2) = wg κ J(ξg, ηg)⁻ᵀ (f̂31, f̂23)(g), and over the points
                S12 += ¼ (1 − ηg) G1,  S43 += ¼ (1 + ηg) G1,
                S14 += ¼ (1 − ξg) G2,  S23 += ¼ (1 + ξg) G2
```

then the transpose of the drill treatment. These Q are recomputed from the stresses at every
step; they are not state. The accurate mode has no hourglass energy (Ehg = 0): the energy of
the nonconstant fields is part of the internal energy.

On a parallelogram, flat or warped, with an elastic material, the accurate mode's stiffness
equals the fast mode's (checked to 10⁻¹²): the fast mode's stabilization is then the exact
energy of the fields that the 2×2 rule integrates. On the reference element they differ by
3.2 % of the largest entry. The zero-energy modes are those of the fast mode: the six
rigid-body modes and the four nodal rotations about the corner normals (rank 14 of 24).

## Lobatto points through the thickness

ADR-0006 offers Gauss–Lobatto points as an alternative to the Gauss points; the Gauss rule
stays the default. Lobatto points include the surfaces ζ = ±1, where bending stresses are
largest. NIP is 3 to 9, as for the Gauss points. The points are ±1 and the roots of P′NIP−1,
the derivative of the Legendre polynomial, found by Newton's method; the weights are

```text
wk = 2 / ( NIP (NIP − 1) PNIP−1(ζk)² ),     2 / ( NIP (NIP − 1) ) at ζ = ±1
```

The rule integrates polynomials up to degree 2 NIP − 3 exactly (the Gauss rule up to
2 NIP − 1). The layer update, the thickness and the resultants use the formulas of
[Through-thickness integration](#through-thickness-integration) with these points and
weights. Tests compare the points with the table under [M2 reference values](#m2-reference-values)
(Abramowitz and Stegun 1964, Table 25.6). The choice is an explicit option, the thickness
rule of open point 7.

## The C0 triangle

Belytschko, Stolarski and Carpenter (1984) give a three-node shell element with one-point
quadrature, for the triangles in meshes of complex outlines. Its nodal variables are those of
the quadrilateral.

**Frame:** ê1 along the edge 1→2, ê3 = (x2 − x1) × (x3 − x1) normalized, ê2 = ê3 × ê1; local
coordinates from the centroid. Three nodes define a plane, so ẑI = 0: no warping, no BWC
term and no drill treatment.

**Area and B**, the derivatives of the linear shape functions:

```text
2A = x̂21 ŷ31 − x̂31 ŷ21
B1 = (1/2A) [ŷ23, ŷ31, ŷ12],     B2 = (1/2A) [x̂32, x̂13, x̂21]
```

**Rates,** constant over the element:

```text
Dᵐ = ( B1I v̂xI,  B2I v̂yI,  B2I v̂xI + B1I v̂yI )
κ̇  = ( B1I θ̂yI, −B2I θ̂xI,  B2I θ̂yI − B1I θ̂xI )
γ̇  = ( B1I v̂zI + ⅓ ΣI θ̂yI,  B2I v̂zI − ⅓ ΣI θ̂xI ) + (1/12A) Σe (deᵀ K̇ de) ( de,ŷ, −de,x̂ )

K̇ = [ κ̇x     κ̇xy/2 ]       de = (x̂J − x̂I, ŷJ − ŷI) for the edges 1→2, 2→3, 3→1
    [ κ̇xy/2  κ̇y    ]
```

The first part of γ̇ is the shear of the linear fields at the centroid. The second removes
what a constant curvature puts into it. For a quadratic w with its Kirchhoff rotations, the
rotations are linear, so κ̇ is exact and the mean of the nodal rotations is the rotation at
the centroid. The first part then equals −(B1I qI, B2I qI) with qI = ½ x̂Iᵀ K̇ x̂I (x̂I from
the centroid): the error that the linear interpolation of w makes in the slope at the
centroid. The edge sum equals (B1I qI, B2I qI) for any constant K̇ (the divergence theorem,
with Simpson's rule on each edge), so Kirchhoff modes have zero shear, and rigid modes and
the constant shear states w = a x̂ + b ŷ with θ = 0 give (0, 0) and (a, b).

This form is derived in this chapter, because Belytschko, Stolarski and Carpenter (1984)
has not been accessed; the owner adopted it (open point 6). The script checks it three ways
on three triangles, each to 2·10⁻¹⁵: against the nodal form (B1I qI, B2I qI); against the
same formula written out in a frame with node 1 at the origin, acting on the rotations
relative to the rigid rotation that v̂z defines, which checks its algebra but not its
content; and by Kirchhoff modes, rigid modes and constant shear states.

**Forces** from the power A [f̂ · Dᵐ − m̂ · κ̇ + κ (f̂31 γ̇31 + f̂23 γ̇23)]: the membrane and
bending forces of the quadrilateral's constant part with the triangle's B, and the shear
forces A κ Sᵀ (f̂31, f̂23), where S is the 2 × 18 matrix of the shear rates above, curvature
term included.

**Zero-energy modes:** a single triangle has the six rigid-body modes, the three nodal
rotations about ê3 and one spurious bending mode (rank 8 of 18). Two triangles that form a
square have rank 14 of 24: the spurious mode does not survive assembly (checked), and the
patch tests and the twisted beam show no mechanism. No hourglass control.

**Validity** (open point 11). 2A = |(x2 − x1) × (x3 − x1)| is positive even for an inverted
triangle, whose normal simply flips. Recommended rule: at xn+1, the vector
(x2 − x1) × (x3 − x1) must have a positive component along ê3 of the same element at xn; a
value ≤ 0 stops the run with an error that names the element and the step, as a corner
Jacobian ≤ 0 does for a quadrilateral ([Element validity](#element-validity)). A valid
element's normal turns by only about |ω| Δt in one step, while an inversion turns it by 180°
through a collapsed state, so the check fails in the step of the inversion; a collapsed
triangle gives zero and fails too. As for quadrilaterals, there is no bound on the area: a
nearly collapsed element shows in the time step.

**In the mesh:** the triangle is its own three-node element type in the mesh and its files,
not a quadrilateral with a repeated node (open point 7, decided). The names and the formats
come with the contract tasks.

## Mass and time step of every element type

| Element | Nodal mass | Nodal rotary inertia | Ls |
|---|---|---|---|
| Quadrilateral, both modes and the BLT variant | ρ t0 A0 / 4 | α m, α = max(t0²/12, A0/8) | A / max(L1, L2, L3, L4) |
| C0 triangle | ρ t0 A0 / 3 | α m, α = max(t0²/12, A0/4) | 2A / max(L1, L2, L3) |

Δte = Ls/c with c = √(E/(ρ (1 − ν²))), and Δt = 0.9 · mine Δte, with the current A and the
3-D edge lengths at xn+1, while the mass and the rotary inertia use the initial geometry, as
in [Mass and rotary inertia](#mass-and-rotary-inertia) and [Time step](#time-step).

**Literature.** BLT (1984, end of §4) integrate with central differences and a lumped mass
whose rotary part is augmented to raise the stable step; the scaling and the quadrilateral's
Ls are M1's, after Hughes, Liu and Levit (1981). For the triangle, 2A/max L is its smallest
altitude, the counterpart of A/max L. The table below checks both rules against the
eigenvalues.

**Why A/4 for triangles** (open point 8): the rotation mode stays below the membrane limit
when α ≥ κ(1 − ν) Ls²/8 ([Mass and rotary inertia](#mass-and-rotary-inertia)). For a
triangle Ls² ≤ √3 A, with equality for the equilateral triangle, so A/8 is not always enough,
and A/4 ≥ √3 A/8 holds for every ν.

**The rule against the eigenvalues.** The script computes the highest frequency of free
elements and meshes (lumped mass, rotary inertia as above) and reports ω Ls/c with the
smallest Ls; the step at factor 0.9 is stable while 0.9 ω Ls/c < 2, that is ω Ls/c < 2.222.

| Mesh | Fast and accurate | BLT variant (M1) | Triangles |
|---|---|---|---|
| one element | square 2.262742 = 2√(1 + ν) | 2.262742 | equilateral 2.4 = (3/√2)√(1 + ν); right 2.160346; obtuse 2.260685 |
| 2×2 squares (as 8 triangles) | 2.036280 | 2.030812 | 2.072326 |
| 4×4 squares (as 32 triangles) | 2.013533 | 2.010452 | 2.045424 |
| 2×2 parallelograms at 45° | 2.122569 | 2.106146 | – |

The free square and the free equilateral and obtuse triangles exceed the limit (the
exception of a single free element in [explicit.md](explicit.md#central-differences));
meshes stay below it. The values are the same at t/a = 0.001 and 0.1: the rotation modes
stay below the membrane maximum with both rotary-inertia rules (the script checks both
claims for every mesh). A warped mesh of 4×4 unit squares on the saddle
z = 0.2 (x − 2)(y − 2) (zw = 0.05 in every element) gives, at t/a = 0.001 in the fast mode,
1.907328 with the drill treatment and 1.907332 with the spin removed only: the drilling
stiffness does not raise the highest frequency. At t/a = 0.1 the fast mode gives 1.907341
and 1.907345; the accurate mode gives 1.907344 and 1.907348 at t/a = 0.001, and 1.907357
and 1.907361 at t/a = 0.1.

## Tests of the M2 elements

**Patch tests** (MacNeal and Harder 1985): the unit-free patch of five quadrilaterals in the
rectangle 0.24 × 0.12, with the inner nodes (0.04, 0.02), (0.18, 0.03), (0.16, 0.08) and
(0.08, 0.08); E = 10⁶, ν = 0.25, t = 0.001. For triangles, each quadrilateral is split along
its diagonal from its first node.

- **Membrane:** u = 10⁻³ (x + y/2), v = 10⁻³ (y + x/2) give σx = σy = 1333.33 and τ = 400.
- **Bending:** w = 10⁻³ (x² + xy + y²)/2, with θx = ∂w/∂y and θy = −∂w/∂x, gives
  mx = my = 1.1111·10⁻⁷ and mxy = 3.3333·10⁻⁸, surface stresses ±0.667 and ±0.200, and zero
  transverse shear.
- **Procedure** as in FS-105: impose the exact field times s = 10⁻⁶ on all nodes in one
  increment from the unstressed state, with the rates at the midpoint configuration and the
  forces at xn+1. The stresses and moments at every sampling point (the centre in the fast
  mode, the four Gauss points in the accurate mode, the centroid of a triangle) then equal s
  times the exact values, the transverse shear strains are zero, and the inner nodes are in
  equilibrium. In the membrane patch, that is the net force at each inner node; in the
  bending patches, the net moment, because their translational nodal forces are only
  round-off. The scale keeps the step geometrically linear: at the printed amplitude, the
  midpoint configuration changes the rates by about 10⁻³ relative.
- **Tolerance** (open point 10): stresses and moments within 10⁻⁶ relative of s times the
  exact values, and transverse shear strains within 10⁻⁶ of the largest nodal rotation; in
  the membrane patch, the net force at an inner node within 10⁻⁹ of the largest nodal force
  (FS-105's tolerance, kept), and in the bending patches, the net moment at an inner node
  within 10⁻⁸ of the largest nodal moment. The script runs this procedure with the printed
  force formulas and reaches 6·10⁻¹⁰ in the membrane stresses, 10⁻¹⁵ in the moments, and net
  forces and moments of 10⁻¹⁰ and 6·10⁻¹¹ of the largest. The bending patches get the larger
  bound because t = 0.001 puts the bending terms 10⁻⁶ below the membrane terms.
- The script also solves for the inner nodes statically and recovers the exact field (to
  2·10⁻¹¹ in the stresses and moments, both modes and triangles), with a second bending field
  w = 10⁻³ (0.6 x² − 0.8 xy + 1.4 y²) + 2·10⁻⁴ x − 10⁻⁴ y + 5·10⁻⁵ that adds rigid motions.
  M1's BT element fails the bending patches with the inner nodes solved for.

**Twisted beam** (MacNeal and Harder 1985): length 12, width 1.1, twisted by 90° from root to
tip, E = 29·10⁶, ν = 0.22, κ = 5/6, a 12 × 2 mesh with the nodes (s, w cos φ, w sin φ) at
s = i, w = −0.55 + 0.55 j and φ = (π/2) s/12. The element of cell (i, j) has the nodes
(i, j), (i + 1, j), (i + 1, j + 1) and (i, j + 1) in this order; for triangles it is split
along its diagonal from its first node, as in the patch. The root is clamped and the tip
carries the total load P in Z (in-plane case) or Y (out-of-plane case), a third on each tip
node. The result is the mean tip displacement along the load.

MacNeal and Harder's reference values are 5.424·10⁻³ (in-plane) and 1.754·10⁻³
(out-of-plane) for t = 0.32 and P = 1, and 5.256·10⁻³ and 1.294·10⁻³ for t = 0.0032 and
P = 10⁻⁶. Their paper has not been accessed: BL94 (§6.3.3) quote the first value, and
Štembera and Füssl (2019, Tables 17 to 20) all four, with the load scaled by 10³, from
Belytschko, Wong and Stolarski (1989). Pretwisted Euler–Bernoulli theory differs from them by
−0.03 %, +0.45 %, −1.13 % and −0.18 % (the script checks each within 1.5 %), which rules out
a typing error of more than about 3 %.

- **Procedure** (open point 10): the linear stiffness of the mesh, column by column by
  central differences of FS-105's step from the unstressed state (rates at the midpoint
  configuration, forces at xn+1, an elastic material) for the increments ±ε on each nodal
  component, with ε = 10⁻⁸ in the units of the coordinates and in radians; then drilling
  springs of 10⁻⁸ (quadrilaterals) or 10⁻¹⁴ (triangles) times the largest rotational diagonal
  entry about the mean nodal normal at every node, and a dense solve for the tip load. The
  truncation error of the central difference falls as ε², and the thin beam magnifies it: at
  t = 0.0032 the tip values are off by 3.5·10⁻³ at ε = 10⁻⁵, 3.5·10⁻⁵ at 10⁻⁶ and 6·10⁻⁷ at
  10⁻⁷. At ε = 10⁻⁸ the script's run of this procedure agrees with BᵀCB to 5·10⁻¹⁰
  (t = 0.32) and 8·10⁻⁷ (t = 0.0032): round-off, which the solve magnifies (the
  quadrilaterals' stiffness with its springs has the condition number 7·10⁹ at t = 0.32 and
  3·10¹⁰ at t = 0.0032). The alternative is a linear stiffness that FS-211 exposes for its
  tests.
- **Drilling springs:** the quadrilaterals' values do not depend on them
  ([above](#the-drill-treatment-of-warped-elements)). Triangles that meet at small angles
  stiffen their drilling rotations only through those angles, so their values at t = 0.0032
  depend on springs down to 10⁻¹²: in-plane 0.000695, 0.00487 and 0.00521 at 10⁻⁶, 10⁻⁸ and
  10⁻¹⁰, and 0.00521036 at 10⁻¹², 10⁻¹⁴ and 10⁻¹⁶ (to 8·10⁻⁶). Triangle tests therefore use
  10⁻¹⁴, or t = 0.32 only, where 10⁻⁸ instead of 10⁻¹⁴ changes the values by 9·10⁻⁶. Only
  the thin beam needs such small springs because they are scaled to the largest rotational
  diagonal entry, which transverse shear dominates: from t = 0.32 to 0.0032 that entry falls
  only about 139 times for the quadrilaterals and 121 times for the triangles (the script
  prints both), while the bending stiffness falls 10⁶ times. So, measured against bending, the
  same factor stiffens the drilling rotations of the thin beam about 7200 times more for the
  quadrilaterals and 8300 times more for the triangles.
- **Tolerance** (open point 10): the script's values for the same mesh within 10⁻⁴ relative,
  which checks the formulation; the quadrilaterals within 10 % of MacNeal and Harder's
  values; the triangles within their own bound of 15 % (their out-of-plane value at t = 0.32
  is 0.896 of the reference), or none. The BWC term moves only one of the four values by
  more than 10⁻⁴ (out-of-plane at t = 0.32, by 5.7·10⁻⁴; the others by 4·10⁻⁵ or less), so
  the twisted beam does not test it. Its test is the unit values: Bᶜ, κ̇ of a unit spin, and
  κ̇ with the BWC term and the treatment.

**Tests of the reference values** (proposed, as FS-105 did for M1). The patch tests, the
rank, the rigid modes and the twisted beam miss some errors in the nonconstant fields:
swapped weights (1 − η) and (1 + η) in the covariant interpolation, a flipped sign of the
nonconstant κ̇ field, J0 or Jᵀ in place of J(ξg, ηg) in the shear, and the sign of Hxy in
the stabilization. The linear fields of the patch tests do not excite the nonconstant
fields, Kirchhoff modes make every edge strain zero, and on parallelograms the cross terms
integrate to zero; each of these errors, put into the script, changes the twisted beam's tip
values by less than 10⁻⁶. The unit values of (a) and the constant shear state of (c) catch
them, (b) also catches Jᵀ and the sign of Hxy, and (d) guards the drill treatment:

- (a) the element values of [M2 reference values](#m2-reference-values) (warped geometry and
  BWC vectors, stabilization, the rates of the test velocity, time step and mass) within
  10⁻¹² relative, or to the printed digits where fewer are given;
- (b) the fast and accurate stiffness equal on a skewed, warped parallelogram within 10⁻¹⁰;
- (c) the constant shear state w = a x̂ + b ŷ with θ = 0: γ̇ = (a, b) at the centre and at all
  four Gauss points of the warped reference element, within 10⁻¹²;
- (d) the twisted beam insensitive to the drilling springs: 10⁻⁶ and 10⁻¹⁰ instead of 10⁻⁸
  change the quadrilaterals' tip values by less than 10⁻⁹ at t = 0.32 and 10⁻⁶ at
  t = 0.0032.

## Open points (M2)

The owner decided open points 1 to 9 on 2026-12-27; points 10 and 11 wait for the owner's
decision. The chapter is written with the decided or the recommended option.

1. **The drill treatment. Decided: (a), with (b) in parallel.** Options: (a) the map derived
   here; (b) fetch Belytschko and Leviathan (1994b) first and compare; (c) remove only the
   rigid spin, which leaves the hinges: the twisted beam then depends on the drilling
   springs, and at 10⁻⁸ it deflects 155 and 339 times the reference values; (d) the
   orthogonal projection P = I − R(RᵀR)⁻¹Rᵀ over the three rigid rotations and four nodal
   drilling rotations, the form that secondary descriptions give for BL94b's full
   projection. With the drilling axes along the corner normals, (d) gives 0.9937, 0.9217,
   0.9792 and 0.9781 of the reference values, independent of the springs and within 1 % of
   (a), but it costs a 7 × 7 solve per element and step, and no public source gives it in
   full; with the axes along ê3 it gives 154.7 and 339.5 at t = 0.32, like (c). Evidence:
   BL94 (§6.3.3) state that BL94b presents two schemes, a drill projection and a full
   projection, and that their own twisted-beam results used the drill projection; those
   results are dynamic, with the load in the plane only, and BL94 call them "superb". The
   owner fetches BL94b; if its projection differs from the map, only the map and its
   transpose change.
2. **The fast mode's transverse shear. Decided: (a).** Options: (a) the constant part of the
   assumed shear (BL94 eq. 3.38); (b) BWC's nodal projection. (a) gives both modes one
   formulation, on which BL94's shear stabilization rests.
3. **Moduli of the physical stabilization. Decided: (a).** Options: (a) elastic, as in M1;
   (b) the tangent, as BL94 use it, which M2 does not compute; (c) elastic scaled by a
   factor. (a) holds for M2, watched through Ehg, and is revisited when M3 computes the
   tangent (FS-301).
4. **In-plane bending. Decided: (a).** BL94's membrane stabilization locks in in-plane
   bending of elongated elements (0.738 on the flat strip). Options: (a) accept it for M2;
   (b) an assumed-strain form of Km, as in Belytschko and Bindeman (1991), in a later task.
   Sheet forming loads elements mainly in stretching and out-of-plane bending; (b) becomes a
   task when a benchmark needs it.
5. **The accurate mode's thickness. Decided: (a).** Options: (a) one value per element, the
   area-weighted mean of the Gauss points' Δε33; (b) one value per Gauss point. The element
   state and the output keep one thickness per element.
6. **The triangle's shear. Decided: adopt the derived form, and compare with the paper when
   the owner fetches it.** Belytschko, Stolarski and Carpenter (1984) has not been accessed,
   and the open sources searched give no published form of its shear; Kennedy, Belytschko
   and Lin (1986), which describes a triangle with one-point quadrature, has not been
   accessed either. Both are requested ([papers-needed.md](../research/papers-needed.md)).
   The evidence is the derivation in [The C0 triangle](#the-c0-triangle) and the script's
   checks: the nodal form, the Kirchhoff, rigid and constant shear states, and the patch
   tests.
7. **Contracts. Direction decided.** The triangle is a distinct three-node element type in
   the mesh and its files, not a quadrilateral with a repeated node, which would be a hidden
   convention. The project file's `forming` section gets three fields: the element mode
   (fast or accurate); the fast mode's hourglass control (the BLT variant with today's
   `hourglass` coefficients rm, rb and rw, or the physical stabilization, which has no
   coefficients, so that `hourglass` then applies to the BLT variant only); and the
   thickness rule (Gauss or Lobatto; today `thickness_integration_points` counts Gauss
   points). The results file's MESH record stores neither the rule nor the ζk (ADR-0010), so
   the Lobatto option needs them there too. Names, defaults and the MESH record come as
   contract tasks, each for the owner's approval.
8. **The triangle's rotary inertia,** α = max(t0²/12, A0/4). Decided as written.
9. **H with J0.** BL94 integrate with J0, and M2 follows them; the exact det J changes H by
   up to 3 % on the reference element. Decided as written.
10. **Tolerances and procedures of the patch tests and the twisted beam. Open.** Recommended,
    as [Tests of the M2 elements](#tests-of-the-m2-elements) states them:
    - (a) the twisted beam's triangles get their own bound, 15 % of MacNeal and Harder's
      values (their out-of-plane value at t = 0.32 is 0.896), or none;
    - (b) the BWC term is tested by its unit values: Bᶜ, κ̇ of a unit spin, and κ̇ with the
      BWC term and the treatment. At 10⁻⁴ the twisted beam sees the term in only one of its
      four values, so it cannot test it;
    - (c) the twisted beam's stiffness comes from central differences of FS-105's step with
      ε = 10⁻⁸, which is feasible: the script meets 10⁻⁴ at t = 0.0032 with ε ≤ 10⁻⁶ and
      reaches 8·10⁻⁷ at ε = 10⁻⁸, while ε = 10⁻⁵ misses it (3.5·10⁻³). The alternative is a
      linear stiffness that FS-211 exposes for its tests;
    - (d) the patch tests impose the fields times FS-105's scale s = 10⁻⁶ and compare with s
      times the exact values;
    - (e) the bending patches check the net moment at the inner nodes, not the net force,
      which is round-off there;
    - (f) the membrane patch keeps FS-105's 10⁻⁹ for the net force, and the bending patches
      get 10⁻⁸ for the net moment.
11. **The triangle's validity. Open.** Options: (a) the rule of [The C0 triangle](#the-c0-triangle):
    (x2 − x1) × (x3 − x1) at xn+1 must have a positive component along ê3 at xn; (b) (a)
    with a lower bound on A/A0, whose value would be the owner's choice, which stops a run
    at a nearly collapsed element instead of letting its time step shrink; (c) no rule in
    M2. Recommended: (a), parallel to the quadrilateral's corner Jacobians, which have no
    area bound either.

## M2 reference values

From `tools/refcalc/fs_210_shell_m2.py`, with E = 207 000 MPa, ν = 0.28 and κ = 5/6 unless a
test states its own, on the reference element of [Reference values](#reference-values).

**Warped geometry and the BWC vectors:**

| Quantity | Value |
|---|---|
| (ξ·x̂), (ξ·ŷ) | 4.3, 0.3 |
| (η·x̂), (η·ŷ) | 0.1, 2.7 |
| (h·x̂), (h·ŷ) | 0.3, 0.3 |
| A/4, j1, j2 (det J = A/4 + j1 ξ + j2 η) | 0.72375, 0.075, 0.04875 |
| det J at the corners | (0.6, 0.75, 0.8475, 0.6975) |
| γ = τ/4 | (0.292746113989637, −0.240932642487047, 0.207253886010363, −0.259067357512953) |
| Bᶜ1 | (0.0262497725516867, 0.0250566010720646, −0.0262497725516867, −0.0250566010720646) |
| Bᶜ2 | (0.0178975721943318, −0.0143180577554655, −0.0178975721943318, 0.0143180577554655) |
| tx | (0.05, 0.05, −0.0353982300884956, −0.053763440860215) |
| ty | (0.0875, −0.0733333333333333, −0.0619469026548673, 0.0788530465949821) |
| κ̇ of a unit spin, no treatment | (0.0694425801140075, −0.0694425801140075, 0.00453405162256406) 1/(mm s) |

**Stabilization:**

| Quantity | Value |
|---|---|
| Hxx, Hyy, Hxy (J0) | 0.849740932642487, 2.13010938399539, −0.179620034542314 |
| the same with the exact det J | 0.854307115318, 2.14682688935, −0.174664185785 |
| Km at t = 1 mm (11, 12, 22) | 363099.093264249, −25820.3799654577, 547152.058146229 N/mm |
| Kb at t = 1 mm (11, 12, 22) | 45596.0048455191, 2151.69833045481, 30258.2577720207 N·mm |
| ksx, ksy at t = 1 mm | 221.239264559046, 563.099388425626 N/mm |
| Km at t = 0.8 mm | 290479.274611399, −20656.3039723662, 437721.646516983 N/mm |
| Kb at t = 0.8 mm | 23345.1544809058, 1101.66954519286, 15492.2279792746 N·mm |
| ksx, ksy at t = 0.8 mm | 176.991411647237, 450.479510740501 N/mm |

**Rates for a test velocity.** Nodal velocities in the element frame (v̂x, v̂y, v̂z, θ̂x, θ̂y,
θ̂z): node 1 (0.3, −0.1, 0.2, 0.05, −0.02, 0.4), node 2 (−0.2, 0.4, −0.1, 0.03, 0.07, −0.3),
node 3 (0.1, 0.2, 0.3, −0.06, 0.01, 0.2), node 4 (0.25, −0.3, −0.15, 0.02, −0.04, 0.1).

| Quantity | Value |
|---|---|
| Ω | 0.0725388601036269 |
| θ̄z | (0.327461139896373, −0.372538860103627, 0.127461139896373, 0.0274611398963731) |
| θ̄x | (0.0663730569948187, 0.0113730569948187, −0.0645118987573937, 0.0185235946292273) |
| θ̄y | (0.00865284974093265, 0.0973195164075993, 0.00210417717456096, −0.0378346054562) |
| Dᵐ | (−0.158031088082902, −0.157167530224525, 0.341968911917098) |
| κ̇ (BWC term, treated) | (0.0225939817944316, 0.0343996436869386, −0.00539174292076836) |
| κ̇ (M1: no BWC term, no treatment) | (0.0347150259067357, 0.0436960276338515, −0.0107081174438687) |
| γ12, γ43, γ14, γ23 | (−0.194027633851468, 0.41580825309534, −0.399478903188664, 0.449796500680147) |
| γ̇0 (assumed shear, centre) | (0.0504069423757348, 0.0167692234273739) |
| γ̇ (M1's BT shear, no treatment) | (0.0386787564766839, 0.00727115716753022) |
| q̇ᵐ | (0.0928469361404346, −0.00687365656109225) |
| q̇ᵇ | (−0.00147888658968355, −0.0106765499626852) |
| q̇ˢ | (2.43934354778723, 3.39710161547525) |
| accurate mode, Gauss point (−1/√3, −1/√3): det J; h,x̂, h,ŷ | 0.652302904187784; −0.531057211749055, −0.929350120560846 |
| there: Dᵐ | (−0.207338123109083, −0.15077949667078, 0.259331905509135) |
| there: κ̇ | (0.0282638406487146, 0.0330252402565203, 0.00374513668541659) |
| there: γ̇ | (−0.026202462390042, −0.174897430558382) |

M1's BT shear of the Kirchhoff modes w = x², xy and y² on the reference element is
(−0.0132124, 0.239378), (0.0400259, 0.126295) and (0.0932642, 0.0132124); the assumed shear
gives zero for all three.

**Patch tests:** the exact values are σx = σy = 1333.333333 and τ = 400; D = 8.888888889·10⁻⁵,
mx = my = 1.111111111·10⁻⁷, mxy = 3.333333333·10⁻⁸ and surface stresses ±0.6666666667 and
±0.2. With the inner nodes solved for, both modes and the triangles reproduce them to
2·10⁻¹¹ or better. With FS-105's procedure (s = 10⁻⁶) they reproduce s times them to
6·10⁻¹⁰ (membrane stresses) and 10⁻¹⁵ (moments), with net forces at the inner nodes of
10⁻¹⁰ (membrane) and net moments of 6·10⁻¹¹ (bending) of the largest.

**Twisted beam,** static, with drilling springs of 10⁻⁸ (quadrilaterals) and 10⁻¹⁴
(triangles); the ratio to MacNeal and Harder's value in brackets. These values do not depend
on the springs:

| Element | t = 0.32, in-plane | t = 0.32, out-of-plane | t = 0.0032, in-plane | t = 0.0032, out-of-plane |
|---|---|---|---|---|
| Fast and accurate modes | 0.00534391 (0.9852) | 0.00160524 (0.9152) | 0.0051091 (0.9721) | 0.00125504 (0.9699) |
| C0 triangles | 0.00573757 (1.0578) | 0.00157200 (0.8962) | 0.00521036 (0.9913) | 0.00127616 (0.9862) |
| Fast mode without the BWC term (comparison) | 0.00534369 (0.9852) | 0.00160615 (0.9157) | 0.00510909 (0.9720) | 0.00125504 (0.9699) |
| Fast mode with open point 1's option (d), drilling axes along the corner normals (comparison) | 0.00538973 (0.9937) | 0.00161665 (0.9217) | 0.00514683 (0.9792) | 0.0012656 (0.9781) |

Illustrations, not test targets: the hinges make these values depend on the springs (here
10⁻⁸):

| Element | t = 0.32, in-plane | t = 0.32, out-of-plane | t = 0.0032, in-plane | t = 0.0032, out-of-plane |
|---|---|---|---|---|
| Fast mode, spin removed only | 0.839142 (154.7) | 0.595438 (339.5) | 0.0162752 (3.097) | 0.00751532 (5.808) |
| Fast mode, option (d) with the drilling axes along ê3 | 0.839142 (154.7) | 0.595438 (339.5) | 0.0162753 (3.097) | 0.00751533 (5.808) |
| Fast mode, no drill treatment | 0.631045 (116.3) | 0.438587 (250.0) | 0.0137558 (2.617) | 0.00578604 (4.471) |
| M1's BT element | 18.4096 (3394) | 13.8893 (7919) | 0.0363871 (6.923) | 0.0165548 (12.79) |

Pretwisted Euler–Bernoulli theory gives 0.00542588 and 0.00174618 at t = 0.32 (with shear
0.00542932 and 0.00174962) and 0.00531619 and 0.00129633 at t = 0.0032; MacNeal and Harder's
values lie −0.03 %, +0.45 %, −1.13 % and −0.18 % from it.

- **Second way:** the stiffness from FS-105's step by central differences (ε = 10⁻⁸) gives
  the tip values of both modes and the triangles to 5·10⁻¹⁰ at t = 0.32 and 8·10⁻⁷ at
  t = 0.0032. In the fast mode at t = 0.0032, ε = 10⁻⁵, 10⁻⁶ and 10⁻⁷ give 3.5·10⁻³,
  3.5·10⁻⁵ and 5.9·10⁻⁷.
- **Springs, quadrilaterals:** 10⁻², 10⁻⁶ and 10⁻¹⁰ instead of 10⁻⁸ change the values by at
  most 3.3·10⁻¹¹ (fast) and 4.5·10⁻¹¹ (accurate) at t = 0.32, and 2.0·10⁻⁷ and 2.8·10⁻⁷ at
  t = 0.0032.
- **Springs, triangles:** 10⁻¹² and 10⁻¹⁶ instead of 10⁻¹⁴ change the values by at most
  1.0·10⁻⁹ at t = 0.32 and 8.0·10⁻⁶ at t = 0.0032. Springs of 10⁻⁶, 10⁻⁸ and 10⁻¹⁰ give
  0.005732394, 0.0057375194 and 0.0057375707 (in-plane) and 0.0015714297, 0.0015719907 and
  0.0015719964 (out-of-plane) at t = 0.32, but 0.00069499942, 0.0048704161 and 0.0052067154
  and 0.00054849986, 0.0012272307 and 0.0012756388 at t = 0.0032.
- **Springs, illustrations** (t = 0.32, in-plane, at 10⁻⁶, 10⁻⁸ and 10⁻¹⁰): spin removed
  only 0.596111, 0.839142 and 0.842931 (the same for option (d) along ê3); no drill
  treatment 0.421455, 0.631045 and 0.634678; M1's BT element 2.97319, 18.4096 and 20.0947.
  Option (d) along the corner normals gives 0.00538973 at all three.
- **Flat strip:** without twist, loaded in its plane (t = 0.32), the strip deflects
  0.00041538 in both modes and 0.000221308 with triangles, against 0.000563042 from beam
  theory.

**Time step and mass** (FS-213), steel ρ = 7.85·10⁻⁹ t/mm³, c = 5349080.22333455 mm/s:

| Quantity | Reference quadrilateral | Reference triangle (nodes 1, 2, 3) |
|---|---|---|
| A | 2.895 | 1.50589674280809 |
| max L | 2.32163735324878 | 2.66270539113887 |
| Ls | 1.24696477507518 | 1.13110278577533 |
| Δte | 2.3311760583352·10⁻⁷ s | 2.11457435400028·10⁻⁷ s |
| α | 0.361875 mm² | 0.376474185702021 mm² |
| me at t0 = 1 mm | 2.272575·10⁻⁸ t | 1.18212894310435·10⁻⁸ t |
| nodal m, I at t0 = 1 mm | 5.6814375·10⁻⁹ t, 2.0559701953125·10⁻⁹ t·mm² | 3.94042981034782·10⁻⁹ t, 1.48347010416667·10⁻⁹ t·mm² |
| me at t0 = 0.8 mm | 1.81806·10⁻⁸ t | 9.45703154483478·10⁻⁹ t |
| nodal m, I at t0 = 0.8 mm | 4.54515·10⁻⁹ t, 1.64477615625·10⁻⁹ t·mm² | 3.15234384827826·10⁻⁹ t, 1.18677608333333·10⁻⁹ t·mm² |

**Gauss–Lobatto points** (Abramowitz and Stegun 1964, Table 25.6; checked with 30-digit
arithmetic):

| NIP | ±ζk | wk |
|---|---|---|
| 3 | 0, 1 | 1.333333333333333333333, 0.3333333333333333333333 |
| 4 | 0.4472135954999579392818, 1 | 0.8333333333333333333333, 0.1666666666666666666667 |
| 5 | 0, 0.6546536707079771437983, 1 | 0.7111111111111111111111, 0.5444444444444444444444, 0.1 |
| 6 | 0.2852315164806450963142, 0.765055323929464692851, 1 | 0.5548583770354863530167, 0.3784749562978469803166, 0.06666666666666666666667 |
| 7 | 0, 0.4688487934707142138038, 0.830223896278566929872, 1 | 0.4876190476190476190476, 0.4317453812098626234179, 0.2768260473615659480107, 0.04761904761904761904762 |
| 8 | 0.2092992179024788687687, 0.5917001814331423021445, 0.8717401485096066153374, 1 | 0.4124587946587038815671, 0.3411226924835043647642, 0.210704227143506039383, 0.03571428571428571428571 |
| 9 | 0, 0.3631174638261781587108, 0.6771862795107377534459, 0.8997579954114601573123, 1 | 0.3715192743764172335601, 0.3464285109730463451151, 0.2745387125001617352807, 0.1654953615608055250463, 0.02777777777777777777778 |

## Pitfalls

- **The frame comes from the diagonals,** not from an edge cross product. Otherwise ẑ loses
  the ±zw pattern and BaI hI = 0 no longer removes the warping from the membrane rates.
- **Rates at the midpoint, forces at xn+1.** Mixing them up breaks the rigid-rotation test.
- **Engineering shear.** The third Voigt component of Dᵐ and κ̇ is 2d12; the material
  expects exactly that.
- **κ only in the forces and the w-mode constant,** not in the stored σ31, σ23 and not in the
  material.
- **Signs:** v̂x = v̂xᵐ + ẑ θ̂y but v̂y = v̂yᵐ − ẑ θ̂x, and the moments are
  m̂ = −∫ ẑ σ dẑ. A sign error here still passes the membrane patch test; the bending tests
  catch it.
- **Thicknesses:** ẑk uses tn, the resultants use tn+1, the mass uses t0.
- **Hourglass:** rates and constants from the midpoint geometry, forces with τ and zw at
  xn+1, and the resultants Q kept as element state between steps.
- **Warped elements:** the membrane hourglass rates carry the warping terms of BLT's eq. B.11,
  and the forces the conjugate moments. Without the first, a rigid rotation builds hourglass
  forces; without the second, the forces are not in equilibrium. The rigid-motion and force
  values above catch both.
- **The w-mode constant has t³ and no A.** With t A it locks in twist.
- **The time step uses the current geometry,** the mass the initial one, and Ls the 3-D edge
  lengths.

M2:

- **Treated velocities in every rate,** and the transpose of the treatment on every force.
  A rate computed from the raw velocities makes a warped element resist a rigid spin; the
  rigid-motion values catch it. Leaving out the fibre rotation leaves the hinges, which only
  a warped mesh shows (the twisted beam).
- **Tilts with det J at the corner,** not det J0; the BWC vectors as printed, with A² of the
  centre.
- **γ = τ/4.** BL94's generalized rates and stiffness refer to γ; with τ they are four times
  too large and the stiffness sixteen times.
- **Edge directions:** 1→2 and 4→3 both run along +ξ, 1→4 and 2→3 along +η. Reversing one
  flips the sign of its nonconstant shear.
- **The covariant interpolation:** γ12 carries the weight (1 − η) and γ43 the weight (1 + η),
  and the accurate mode transforms with J(ξg, ηg), not J0 and not Jᵀ. Swapped weights, J0 and
  Jᵀ all pass the patch tests and change the twisted beam's tip values by less than 10⁻⁶; the
  constant shear state and the unit values at the Gauss point catch them, and Jᵀ also breaks
  the equality of the two modes on parallelograms.
- **H with det J0 in the fast mode, det J at the points in the accurate mode.** The fast and
  accurate modes agree on parallelograms either way; on other shapes, these are the
  definitions.
- **The BWC term stays at the centre** in the accurate mode: κ̇0 carries it, the Gauss points
  add only the nonconstant fields.
- **Static tests need drilling springs** (a mesh with six degrees of freedom per node is
  singular about its normals); explicit runs need none. Triangles need small ones (10⁻¹⁴ in
  the twisted beam), because their drilling rotations are stiff only through the angles
  between neighbours.
- **The triangle's frame comes from an edge,** not from diagonals, and its rotary inertia uses
  A/4, not A/8 (open point 8).
- **Ehg can be slightly negative** when elements thin ([Hourglass control](#hourglass-control)).

## References

- Belytschko, T., Lin, J.I. & Tsay, C.-S. (1984). Explicit algorithms for the nonlinear
  dynamics of shells. *Comput. Methods Appl. Mech. Eng.* 42:225–251. Section 4, hourglass
  control; Appendix A, the element frame; Appendix B, rigid body motion.
- Belytschko, T. & Tsay, C.-S. (1983). A stabilization procedure for the quadrilateral plate
  element with one-point quadrature. *Int. J. Numer. Methods Eng.* 19:405–419.
- Flanagan, D.P. & Belytschko, T. (1981). A uniform strain hexahedron and quadrilateral with
  orthogonal hourglass control. *Int. J. Numer. Methods Eng.* 17:679–706.
- Belytschko, T., Wong, B.L. & Chiang, H.-Y. (1992). Advances in one-point quadrature shell
  elements. *Comput. Methods Appl. Mech. Eng.* 96:93–107. Eqs. 27 to 30, the warping
  correction; eqs. 31 to 36, their transverse shear.
- Belytschko, T. & Leviathan, I. (1994a). Physical stabilization of the 4-node shell element
  with one point quadrature. *Comput. Methods Appl. Mech. Eng.* 113:321–350.
  doi:10.1016/0045-7825(94)90052-3. Here BL94. Section 3, the kinematics; sections 4 and 5
  and Appendix B, the stabilization; section 6, the tests.
- Belytschko, T. & Leviathan, I. (1994b). Projection schemes for one-point quadrature shell
  elements. *Comput. Methods Appl. Mech. Eng.* 115:277–286. doi:10.1016/0045-7825(94)90063-9.
  Here BL94b. Not accessed; requested (open point 1).
- Belytschko, T., Stolarski, H. & Carpenter, N. (1984). A C0 triangular plate element with
  one-point quadrature. *Int. J. Numer. Methods Eng.* 20:787–802. doi:10.1002/nme.1620200502.
  Not accessed; requested (open point 6).
- Kennedy, J.M., Belytschko, T. & Lin, J.I. (1986). Recent developments in explicit finite
  element techniques and their application to reactor structures. *Nucl. Eng. Des.*
  97:1–24. doi:10.1016/0029-5493(86)90067-1. A triangle with one-point quadrature. Not
  accessed; requested (open point 6).
- Belytschko, T. & Bindeman, L.P. (1991). Assumed strain stabilization of the 4-node
  quadrilateral with 1-point quadrature for nonlinear problems. *Comput. Methods Appl. Mech.
  Eng.* 88:311–340. Open point 4.
- Dvorkin, E.N. & Bathe, K.-J. (1984). A continuum mechanics based four-node shell element
  for general non-linear analysis. *Eng. Comput.* 1:77–88.
- MacNeal, R.H. & Harder, R.L. (1985). A proposed standard set of problems to test finite
  element accuracy. *Finite Elem. Anal. Des.* 1:3–20. doi:10.1016/0168-874X(85)90003-4. The
  patch tests and the twisted beam. Not accessed; requested. The twisted beam's values are
  quoted from BL94 (§6.3.3) and Štembera and Füssl (2019).
- Štembera, V. & Füssl, J. (2019). DKMQ24 shell element with improved membrane behaviour.
  arXiv:1906.06136. Tables 17 to 20: MacNeal and Harder's twisted-beam values, with the load
  scaled by 10³.
- Belytschko, T., Wong, B.L. & Stolarski, H. (1989). Assumed strain stabilization procedure
  for the 9-node Lagrange shell element. *Int. J. Numer. Methods Eng.* 28:385–414.
  doi:10.1002/nme.1620280210. The source that Štembera and Füssl give for the twisted beam's
  values. Not accessed.
- Hughes, T.J.R. & Winget, J. (1980). Finite rotation effects in numerical integration of
  rate constitutive equations arising in large-deformation analysis. *Int. J. Numer.
  Methods Eng.* 15:1862–1867.
- Hughes, T.J.R., Liu, W.K. & Levit, I. (1981). Nonlinear dynamic finite element analysis of
  shells. In: Wunderlich, W., Stein, E. & Bathe, K.-J. (eds.), *Nonlinear Finite Element
  Analysis in Structural Mechanics*. Springer.
- Belytschko, T., Liu, W.K., Moran, B. & Elkhodary, K. (2014). *Nonlinear Finite Elements for
  Continua and Structures*, 2nd ed. Wiley.
- Abramowitz, M. & Stegun, I.A. (1964). *Handbook of Mathematical Functions*. National Bureau
  of Standards. Tables 25.4 (Gauss) and 25.6 (Lobatto).
