# Explicit time integration

The forming solver's time loop: central differences with a lumped mass, the time step, tool
motion, penalty contact, energies and output.

| Sections | Complete for | Tasks |
|---|---|---|
| [Equations of motion](#equations-of-motion) to [Pitfalls](#pitfalls) | M1 | FS-106 |
| Contact with the current thickness, offsets, damping and friction; Nagata tools and candidate lists | M2, written before FS-224 starts | FS-223, FS-224 |
| Mass scaling, force-controlled blankholders, symmetry, full energy accounting, adaptivity | M2 | FS-231 to FS-235, FS-243 |

## Equations of motion

With the lumped mass of [shell.md](shell.md#mass-and-rotary-inertia), each node a has

```text
ma aa = fext,a − fint,a + fc,a          (translations, N)
Ia ω̇a = mext,a − mint,a                 (rotations, N·mm)
```

where fint and mint are the internal forces and moments of the elements, fc the contact
forces and fext other external loads (none in M1). The rotary inertia Ia is a scalar, so
there is no gyroscopic term. Units: mm, tonne, s, N (ADR-0005), so accelerations are in mm/s².

## Central differences

The scheme of Belytschko, Liu, Moran and Elkhodary (2014, chapter 6), with velocities at
half steps for the update and at whole steps for the kinetic energy. Rotations are treated
the same way as translations.

**Start** (time 0): positions x0 from the mesh, v0 = 0, ω0 = 0, the element state from the
`BlankState` (zero stress, ε̄p = 0, thickness t0, Q = 0).

1. Compute the masses and the rotary inertias.
2. Element pass at x0: the internal forces (zero for a stress-free blank) and each element's
   Δte(x0).
3. The first step Δt1/2 = 0.9 · mine Δte(x0).
4. Contact pass at x0, with the penalty stiffness from Δt1/2 and the initial-penetration
   check ([below](#contact-in-m1)); then a0 and ω̇0.

**Step n → n+1:**

1. tn+1 = tn + Δtn+1/2.
2. vn+1/2 = vn + (Δtn+1/2/2) an, and the same for ω with ω̇.
3. Fixed degrees of freedom (M1: the clamped nodes of a test) are set to zero in vn+1/2 and
   ωn+1/2.
4. xn+1 = xn + Δtn+1/2 vn+1/2. Each tool moves to its position at tn+1.
5. **Element pass** ([shell.md](shell.md#which-configuration)): strain increments from
   vn+1/2, ωn+1/2 at xn+1/2, the material update, internal forces at xn+1, and each
   element's Δte(xn+1). The forces are gathered to the nodes in two passes
   (`formsim_core::par::gather`).
6. The next step Δtn+3/2 = 0.9 · mine Δte(xn+1).
7. **Contact pass** ([below](#contact-in-m1)): contact forces at xn+1, with the penalty
   stiffness from Δtn+3/2.
8. an+1 = (fext − fint + fc)/m and ω̇n+1 = (mext − mint)/I, zero on fixed degrees of freedom.
9. vn+1 = vn+1/2 + (Δtn+1/2/2) an+1, and the same for ω.
10. Energies at tn+1 ([below](#energies)).
11. Write a state if one is due ([below](#output)); stop at the first tn+1 ≥ tend, the run's
    end time, which the project sets.

Steps 2 and 9 together are the usual central difference with a variable step:
vn+1/2 = vn−1/2 + ((Δtn−1/2 + Δtn+1/2)/2) an. The contact forces at tn always use the step
that follows, Δtn+1/2, so that kΔt²/m = 0.1 holds for the step they drive
([below](#contact-in-m1)).

**Stability.** Central differences are stable when ωmax Δt ≤ 2, where ωmax is the highest
natural frequency of the discrete model (Belytschko et al. 2014, chapter 6). FormSim does not
compute ωmax: the element estimate Δte = Ls/c of shell.md stands in for 2/ωmax, and the
time-step factor 0.9 (SPEC.md) provides the margin. Ls/c has the form of the
Courant–Friedrichs–Lewy condition (1928), the domain-of-dependence condition of the wave
equation.

- **Large meshes:** in a large mesh of squares, ωmax approaches 2c/Ls, so the estimate is
  exact there and the factor leaves ωmax Δt = 1.80.
- **Small meshes and distorted elements** raise ωmax Ls/c a few per cent above 2
  ([Reference values](#reference-values)). At the factor 0.9, ωmax Δt is 1.83 for a free
  2 × 2 mesh of squares and 1.90 for a 2 × 2 mesh of 45° parallelograms, still below 2.
- **A single free element is the exception.** A single free square's dilatation mode has
  ω = 2√(1 + ν) c/Ls,
  so at the factor 0.9 and ν = 0.28, ωΔt = 2.04, and the amplitude grows by a factor of 1.46
  per step ([Pitfalls](#pitfalls)).

**Failure checks**, each an error that names the node or element and the step, after which
the results file keeps every state written so far:

- a non-finite acceleration or Δte;
- an element with a corner Jacobian ≤ 0 (shell.md);
- a time step below 1 % of the first step, which means an element is collapsing.

## Tool motion

Tools are rigid and only translate (ADR-0004). In M1 a tool is either fixed or follows a
prescribed stroke s(t) along a unit axis a: its position is xT(t) = xT,0 + s(t) a.

**The stroke with smooth ramps.** Given the stroke length S, the speed V and the ramp time
tr, the velocity ramps up with a half cosine, stays at V, and ramps down the same way. The
motion ends at T = S/V + tr, which needs S ≥ V tr:

```text
0 ≤ t ≤ tr:            s(t) = (V/2) (t − (tr/π) sin(π t/tr))
tr ≤ t ≤ T − tr:       s(t) = V (t − tr/2)
T − tr ≤ t ≤ T:        s(t) = S − (V/2) (τ − (tr/π) sin(π τ/tr)),    τ = T − t
t ≥ T:                 s(t) = S
```

The velocity s′(t) = V (1 − cos(π t/tr))/2 on the first ramp, and correspondingly on the
second. Both the velocity and the acceleration are continuous, and the acceleration is zero
at the start and at the end of each ramp. The pieces join exactly: s(tr) = V tr/2 and
s(T − tr) = S − V tr/2.

**The case tr = 0** (no ramps, which ADR-0009 allows) has T = S/V and is evaluated with its own
formula, not with the ramp formulas and a small tr: those are 0/0 at tr = 0. Their limit as
tr → 0 is a stroke at constant speed:

```text
0 ≤ t ≤ T = S/V:       s(t) = V t
t ≥ T:                 s(t) = S
```

The velocity jumps to V at t = 0 and to 0 at T: s′(t) = V for 0 ≤ t < T and 0 for t ≥ T.

- **Evaluate s(t) directly** at each step; never integrate the tool's velocity, which would
  drift.
- **Speeds** of 2 to 5 m/s (2000 to 5000 mm/s) are usual for forming with explicit
  dynamics: fast enough to keep the run short, slow enough that inertia stays small. The
  project sets S, V and tr; the defaults are V = 2000 mm/s and tr = 1 ms
  ([SPEC.md, Defaults](../../SPEC.md#defaults)).

## Contact in M1

One-way penalty contact of the blank's nodes against the tools' triangle meshes, after the
rule of ADR-0008, with the M1 simplifications that the owner decided on 2026-12-13 and that
ADR-0008 records: the search uses FS-107's bounding-volume hierarchy, the gap uses the
initial thickness, and there is no damping and no friction.

For each blank node a and each tool T:

1. **Closest point:** the query point is xa − sT(t) aT, the node in the tool's own frame,
   where the tool's bounding-volume hierarchy was built
   ([geometry.md](geometry.md#bounding-volume-hierarchy)). The query returns the closest
   point p, its feature (a vertex, an edge or the face of a triangle) and the contact
   normal n of the feature ([geometry.md](geometry.md#normals)), oriented from the tool
   toward the blank. The query radius is t0:
   - A node farther away on the contact side has g > 0 whenever x − p lies within 60° of n.
     At a face, x − p is parallel to n, so g > t0/2. At an edge, the angle is at most half
     the angle between the two face normals, so the condition holds when they differ by less
     than 120°. At a sharper feature, such as a knife edge or a sharp vertex, a node between
     t0 and 2t0 away can have g < 0 and go unseen; tool meshes rarely have one.
   - A node cannot get that far behind the surface without step 3 stopping the run first,
     because it moves far less than t0 in a step.
2. **Open boundary:** if the feature lies on the tool surface's boundary (a boundary edge, or
   a vertex on one), the node has no contact with T. The surface ends there, and the side of
   a point beside it is not defined ([geometry.md](geometry.md#normals)).
3. **Crossing:** if (xa − p) · n < 0, the node's mid-surface has passed through the tool
   surface, so the penetration exceeds t0/2, which penalty contact cannot recover from. The
   run stops with an error that names the node, the tool and the step.
4. **Gap:** g = (xa − p) · n − t0/2, with the blank's initial thickness t0.
5. **Force:** if g < 0, the node gets fc,a = −ka g n with ka = 0.1 ma/Δt², where ma is the
   node's mass and Δt the step that follows ([Central differences](#central-differences)).
   The tool gets −fc,a. Contacts with several tools add up, in tool order.

**Why 0.1 m/Δt².** A node of mass m on a spring k has ω² = k/m, so the spring adds
kΔt²/m = 0.1 to that node's ω²Δt². By Weyl's inequality for the mass-scaled stiffness
matrices, the highest ω²Δt² with contact is at most the value without contact plus 0.1 for
each tool that touches the node: 1.80² + 0.1 = 3.34 for a large mesh of squares and
1.90² + 0.1 = 3.69 for the distorted 2 × 2 mesh above, both below the limit 4. A node pinched
between two tools adds 0.2. So contact does not control the time step.

**Initial penetration:** at t = 0 the query radius is infinite, so that a node deep inside a
tool is found too. A node with g < −0.01 t0 against a feature that is not on an open
boundary is an error that lists the nodes; M1 does not move them.

**Determinism:** the contact pass runs in parallel over nodes, and each node writes only its
own force. A tool's total force is the ordered sum over the nodes in node order
(`formsim_core::par::ordered_sum`).

**Added in M2 (FS-222 to FS-224), defined here so that the rules agree with ADR-0008:**

- the gap uses the current nodal thickness and the tool offset:
  g = (x − p) · n − (tnode/2 + offset);
- damping of 20 % of critical, c = 0.4 √(k m), in compression only:
  fn = max(0, −k g − c ġ) while g < 0, with ġ = (va − vT) · n, so damping never makes the
  normal force tensile;
- Coulomb friction, Nagata tool surfaces (FS-222) and candidate lists (FS-223).

## Energies

Every step, from the whole-step velocities and the forces at tn and tn+1. Each work term
uses the trapezoidal rule over the step, with the nodal increments Δu = Δtn+1/2 vn+1/2 and
Δθ = Δtn+1/2 ωn+1/2:

```text
Ekin      = (1/2) Σa ( ma |va|² + Ia |ωa|² )                               at whole steps
ΔWint     = (1/2) Σa [ (fint,an + fint,an+1) · Δua + (mint,an + mint,an+1) · Δθa ]
ΔEhg      = Σe ΔEhg,e                                    (shell.md, hourglass control)
ΔWc       = (1/2) Σa (fc,an + fc,an+1) · Δua             work of contact on the blank
ΔWtool    = (1/2) Σ_T (FTn + FTn+1) · aT ΔsT              work done by the tools
```

FT is the total force tool T exerts on the blank, and ΔsT = sT(tn+1) − sT(tn).

**Reported:**

- the kinetic energy Ekin;
- the internal energy Eint = Wint − Ehg (elastic and plastic);
- the hourglass energy Ehg;
- the contact energy Ec = Wtool − Wc: the energy held in the penalty springs, which in M1
  has no damping or friction;
- the external work Wext of other loads (none in M1).

**Balance:**

```text
Ebal = Ekin + Eint + Ehg + Ec − (Ekin(0) + Wtool + Wext)
```

Ebal is zero up to the scheme's error, which stays bounded; the run reports
|Ebal| / max(Ekin, Eint + Ehg, Wtool) as the balance error, defined as 0 while the
denominator is 0. M1 has no damping and no friction, so with an elastic material nothing
dissipates: once the tools no longer touch the blank, Ekin + Eint + Ehg stays constant up to
the scheme's error. That is the M1 form of R-EXP-01's "an elastic run conserves energy".

**Determinism:** every sum over nodes or elements is an ordered sum
(`formsim_core::par::ordered_sum`), never `par_iter().sum()`.

## Output

- **States** are written at the times the project sets: node coordinates, element
  thicknesses, the in-plane stress and ε̄p at every integration point, the transverse shear
  stresses, and each tool's position. Stored as f32 (ADR-0005); the solver keeps f64.
- **Histories** of the energies, the balance error, the time step and each tool's force and
  stroke are written at least as often as the states.
- **Derived variables** for display (ADR-0005): thinning (t0 − t)/t0 and ε3 = ln(t/t0). A
  nodal value for a fringe plot is the area-weighted mean of the adjacent elements.
- One writer thread writes the states in order (ARCHITECTURE.md); the time loop hands it
  copies.

## Reference values

From `tools/refcalc/fs_004_theory_m1.py`. The stroke, the central differences and the
frequencies are each computed in two ways; the penalty case is checked against its
continuous limit and against the energy balance.

**Stroke** with S = 30 mm, V = 2000 mm/s and tr = 5 ms, so T = 20 ms. The closed form above
is checked against quadrature of s′ in 30-digit arithmetic, and s′ against numerical
differentiation of s:

| t | s (mm) | s′ (mm/s) |
|---|---|---|
| tr/3 | 0.288344428112187 | 500 |
| tr | 5 | 2000 |
| T/2 | 15 | 2000 |
| T − tr | 25 | 2000 |
| T − tr/3 | 29.7116555718878 | 500 |
| T + tr | 30 | 0 |

**Central differences on one degree of freedom:** x″ = −ω²x with ω = 1000 rad/s, x0 = 1 mm
and v0 = 0, through steps 2, 4, 8 and 9 of the loop. The loop must reproduce the discrete
solution xn = cos(nθ) with cos θ = 1 − (ωΔt)²/2:

- Δt = 10⁻⁴ s (ωΔt = 0.1): x100 = −0.836794927110388 mm, where the exact motion gives
  cos(10) = −0.839071529076452 mm.
- ωΔt = 2.036468, a single free element at the factor 0.9: |xn+1/xn| tends to 1.464262, the
  larger root of λ² − (2 − ω²Δt²) λ + 1 = 0.
- Variable steps Δtk = 10⁻⁴ (0.8 + 0.2 frac(0.6180339887498949 k)) s for k = 0..199:
  x200 = 0.663096476596069 mm, the same as from
  vn+1/2 = vn−1/2 + ((Δtn−1/2 + Δtn+1/2)/2) an.

**Penalty contact:** a node of mass m = 10⁻⁸ t at rest with g = 0 on a flat tool face that
starts to move toward it at V = 1000 mm/s; t0 = 1 mm and a constant step Δt = 3·10⁻⁷ s.

- k = 0.1 m/Δt² = 11111.1111111111 N/mm, so a gap of −0.001 mm gives a force of
  11.1111111111111 N.
- The node is in contact for 9 steps and leaves at 2.0048668310 V. The continuous limit is
  2V, an elastic bounce off a moving wall.
- Wtool = 0.02004866831 N·mm, against 2mV² = 0.02 N·mm in the continuous limit.
- After the separation, Ekin = Wc to round-off, so Ebal = 0. Ec = Wtool − Wc
  = −4.879·10⁻⁵ N·mm is the scheme's error, 0.24 % of Wtool.

**Highest frequencies** of free meshes of one-point membrane elements with lumped mass and
rm = 0.05, from two eigenvalue routines (symmetric and general). ωmax Ls/c, with the smallest
Ls, depends only on ν (here 0.28), rm and the shape of the mesh; ωmax Δt is at the factor 0.9,
and the last column adds one penalty spring per node ([Contact in M1](#contact-in-m1)):

| Mesh | ωmax Ls/c | ωmax Δt | ωmax²Δt² + 0.1 |
|---|---|---|---|
| 1 square | 2.262742 = 2√(1 + ν) | 2.036468 | 4.2472 |
| 2 × 2 squares | 2.030812 | 1.827731 | 3.4406 |
| 4 × 4 squares | 2.010452 | 1.809407 | 3.3740 |
| 16 × 16 squares | 2.001398 | 1.801258 | 3.3445 |
| 2 × 2 parallelograms, 45° | 2.106146 | 1.895532 | 3.6930 |
| 12 × 12 parallelograms, 45° | 2.017319 | 1.815587 | 3.3964 |

## Pitfalls

- **Whole and half steps:** the kinetic energy uses vn, the position update vn+1/2.
- **Fixed degrees of freedom** are zeroed in vn+1/2, in an+1 and in vn+1.
- **Tool positions** come from s(t), not from integrating velocities.
- **The gap** uses t0/2 in M1; the normal points from the tool toward the blank, so g > 0
  is open.
- **Penalty stiffness** uses the step that follows: Δt1/2 at the start, Δtn+3/2 in step 7.
- **Crossing and open boundaries:** a node behind the tool surface is an error, not a large
  force, and a closest feature on an open boundary means no contact.
- **Single-element dynamic tests** (the single-element rung of R-QA-01) use a time-step
  factor of at most 0.9/√(1 + ν) ≈ 0.79, or constrain the dilatation mode: at 0.9 a free
  element diverges ([Stability](#central-differences)).
- **Never** `par_iter().sum()` for energies or tool forces, and never a hash-map iteration
  that affects results.
- **No subcycling:** every element uses the same step.

## References

- Belytschko, T., Liu, W.K., Moran, B. & Elkhodary, K. (2014). *Nonlinear Finite Elements for
  Continua and Structures*, 2nd ed. Wiley. Chapter 6, explicit time integration, its
  stability (ωmax Δt ≤ 2) and the energy balance.
- Courant, R., Friedrichs, K. & Lewy, H. (1928). Über die partiellen Differenzengleichungen
  der mathematischen Physik. *Math. Ann.* 100:32–74. The domain-of-dependence condition.
