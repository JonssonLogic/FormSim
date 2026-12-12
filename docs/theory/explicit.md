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
Ia αa = mext,a − mint,a                 (rotations, N·mm; αa = ω̇a)
```

where fint and mint are the internal forces and moments of the elements, fc the contact
forces and fext other external loads (none in M1). The rotary inertia Ia is a scalar, so
there is no gyroscopic term. Units: mm, tonne, s, N (ADR-0005), so accelerations are in mm/s².

## Central differences

The scheme of Belytschko, Liu, Moran and Elkhodary (2014, chapter 6), with velocities at
half steps for the update and at whole steps for the kinetic energy. Rotations are treated
the same way as translations.

**Start** (t0 = 0): positions x0 from the mesh, v0 = 0, ω0 = 0, the element state from the
`BlankState` (zero stress, ε̄p = 0, thickness t0, Q = 0). Compute the masses, the forces at
t0 and a0, and the first step Δt1/2 = 0.9 · mine Δte(x0).

**Step n → n+1:**

1. tn+1 = tn + Δtn+1/2.
2. vn+1/2 = vn + (Δtn+1/2/2) an, and the same for ω with α.
3. Fixed degrees of freedom (M1: the clamped nodes of a test) are set to zero in vn+1/2 and
   ωn+1/2.
4. xn+1 = xn + Δtn+1/2 vn+1/2. Each tool moves to its position at tn+1.
5. **Element pass** ([shell.md](shell.md#which-configuration)): strain increments from
   vn+1/2, ωn+1/2 at xn+1/2, the material update, internal forces at xn+1, and each
   element's Δte(xn+1). The forces are gathered to the nodes in two passes
   (`formsim_core::par::gather`).
6. **Contact pass** ([below](#contact-in-m1)): contact forces at xn+1.
7. an+1 = (fext − fint + fc)/m and αn+1 = (mext − mint)/I, zero on fixed degrees of freedom.
8. vn+1 = vn+1/2 + (Δtn+1/2/2) an+1, and the same for ω.
9. Energies at tn+1 ([below](#energies)).
10. Write a state if one is due ([below](#output)); stop at the first tn+1 ≥ tend.
11. Δtn+3/2 = 0.9 · mine Δte(xn+1).

Steps 2 and 8 together are the usual central difference with a variable step:
vn+1/2 = vn−1/2 + ((Δtn−1/2 + Δtn+1/2)/2) an.

**Stability.** The scheme is stable when ω Δt ≤ 2 for the highest frequency ω of the mesh
(Courant, Friedrichs and Lewy 1928). The element estimate Δte = Ls/c of shell.md is below
that limit, and the factor 0.9 (SPEC.md) leaves a margin.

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

- **Evaluate s(t) directly** at each step; never integrate the tool's velocity, which would
  drift.
- **Speeds** of 2 to 5 m/s (2000 to 5000 mm/s) are usual for forming with explicit
  dynamics: fast enough to keep the run short, slow enough that inertia stays small. The
  project sets S, V and tr; FS-106's task gives the defaults.

## Contact in M1

One-way penalty contact of the blank's nodes against the tools' triangle meshes, after the
rule of ADR-0008, without the parts that FS-224 adds in M2.

For each blank node a and each tool T:

1. **Closest point:** the query point is xa − sT(t) aT, the node in the tool's own frame,
   where the tool's bounding-volume hierarchy was built
   ([geometry.md](geometry.md#bounding-volume-hierarchy)). The query returns the closest
   point p and the contact normal n of the closest feature
   ([geometry.md](geometry.md#normals)), oriented from the tool toward the blank. The query
   radius is t0, since a node farther away cannot be in contact.
2. **Gap:** g = (xa − p) · n − t0/2, with the blank's initial thickness t0.
3. **Force:** if g < 0, the node gets fc,a = −ka g n with ka = 0.1 ma/Δt², where ma is the
   node's mass and Δt = Δtn+1/2. The tool gets −fc,a. Contacts with several tools add up, in
   tool order.

**Why 0.1 m/Δt².** A node of mass m on a spring k has ω² = k/m, so the spring adds
k Δt²/m = 0.1 to ω²Δt². The stiffest element mode has ω²Δt² ≤ (2 · 0.9)² = 3.24 at the
factor 0.9, and the sum, 3.34, stays below the limit 4. So contact never controls the time
step.

**Initial penetration:** a node with g < −0.01 t0 at t = 0 is an error that lists the nodes;
M1 does not move them.

**Determinism:** the contact pass runs in parallel over nodes, and each node writes only its
own force. A tool's total force is the ordered sum over the nodes in node order
(`formsim_core::par::ordered_sum`).

**Added in M2 (FS-224), defined here so that the rules agree with ADR-0008:**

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
|Ebal| / max(Ekin, Eint + Ehg, Wtool) as the balance error. An elastic run without tools
conserves Ekin + Eint + Ehg.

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

## Pitfalls

- **Whole and half steps:** the kinetic energy uses vn, the position update vn+1/2.
- **Fixed degrees of freedom** are zeroed in vn+1/2, in an+1 and in vn+1.
- **Tool positions** come from s(t), not from integrating velocities.
- **The gap** uses t0/2 in M1; the normal points from the tool toward the blank, so g > 0
  is open.
- **Penalty stiffness** is recomputed with the current step.
- **Never** `par_iter().sum()` for energies or tool forces, and never a hash-map iteration
  that affects results.
- **No subcycling:** every element uses the same step.

## References

- Belytschko, T., Liu, W.K., Moran, B. & Elkhodary, K. (2014). *Nonlinear Finite Elements for
  Continua and Structures*, 2nd ed. Wiley. Chapter 6, explicit time integration and the
  energy balance.
- Courant, R., Friedrichs, K. & Lewy, H. (1928). Über die partiellen Differenzengleichungen
  der mathematischen Physik. *Math. Ann.* 100:32–74.
