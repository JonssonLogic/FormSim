# Shell element

The one-point quadrilateral shell of Belytschko, Lin and Tsay (1984), here called the BT
element: corotational, Reissner–Mindlin, four nodes with six degrees of freedom each, one
integration point in the plane and NIP points through the thickness, and hourglass control.
FormSim's fast element mode (ADR-0006) builds on it.

| Sections | Complete for | Tasks |
|---|---|---|
| [Nodal variables](#nodal-variables-and-element-state) to [Reference values](#reference-values) | M1 | FS-105 |
| The warping correction of Belytschko, Wong and Chiang (1992) ([below](#warping-and-the-bwc-correction)) | M2, written before FS-211 starts | FS-211 |
| The physical hourglass stabilization of Belytschko and Leviathan (1994), which replaces the [hourglass control](#hourglass-control) of M1 | M2, written before FS-211 starts | FS-211 |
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
M a = fext − fint. The drilling moment m̂z is zero, so the rotation about ê3 has no stiffness;
in explicit dynamics that needs no treatment beyond the rotary inertia.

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

τ is orthogonal to the linear fields: τI x̂I = τI ŷI = 0 and ΣI τI = 0. M2 replaces this
control with the physical stabilization of Belytschko and Leviathan (1994) (FS-211; the
owner's decision of 2026-12-13, noted in ADR-0006).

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
(1994, §6.3.4) note that the choice of moduli for the stabilizing forces has not been
studied completely. They use the tangent, and in their elastic, perfectly plastic
cylindrical panel the elastic modulus instead made little difference.

**Hourglass energy** of the step: ΔEhg = Δt Σ Q̄ q̇ over the five modes, with
Q̄ = (Qn + Qn+1)/2. The time loop reports it ([explicit.md](explicit.md#energies)).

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

## Warping and the BWC correction

The element above is flat: B uses the projected coordinates (x̂, ŷ) and ignores the warping
zw. That is exact for flat elements and an approximation for warped ones; the known weakness
is the twisted-beam test. Belytschko, Wong and Chiang (1992) add a warping correction to the
curvature rates and an improved transverse shear. No open source gives their equations
completely; the owner has fetched the paper ([papers-needed.md](../research/papers-needed.md)),
and this section is written before FS-211 starts.

**M1 (the owner's decision, 2026-12-13):** FS-105 builds the element without the correction,
and FS-211 adds the correction in M2 with the 2×2 mode. A blank meshed flat starts with
zw = 0, and the M1 dome test bends it only gently. The hourglass control of M1 already
handles warped elements in rigid motion ([above](#hourglass-control)).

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

## References

- Belytschko, T., Lin, J.I. & Tsay, C.-S. (1984). Explicit algorithms for the nonlinear
  dynamics of shells. *Comput. Methods Appl. Mech. Eng.* 42:225–251. Section 4, hourglass
  control; Appendix A, the element frame; Appendix B, rigid body motion.
- Belytschko, T. & Tsay, C.-S. (1983). A stabilization procedure for the quadrilateral plate
  element with one-point quadrature. *Int. J. Numer. Methods Eng.* 19:405–419.
- Flanagan, D.P. & Belytschko, T. (1981). A uniform strain hexahedron and quadrilateral with
  orthogonal hourglass control. *Int. J. Numer. Methods Eng.* 17:679–706.
- Belytschko, T., Wong, B.L. & Chiang, H.-Y. (1992). Advances in one-point quadrature shell
  elements. *Comput. Methods Appl. Mech. Eng.* 96:93–107.
- Belytschko, T. & Leviathan, I. (1994). Physical stabilization of the 4-node shell element
  with one point quadrature. *Comput. Methods Appl. Mech. Eng.* 113:321–350. M2 (FS-211).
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
