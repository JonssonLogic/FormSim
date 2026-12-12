# ADR-0007: Explicit forming, then implicit springback

- Status: Accepted
- Date: 2026-12-12
- Needs owner: yes (architecture)
- Tasks: FS-003, FS-106, FS-232, FS-243, FS-305

## Context

Forming is dominated by contact that opens and closes everywhere, and by large rotations;
springback is a quasi-static unloading of a stressed part. The research is in
`docs/research/01-fe-methods.md`, sections 2, 4 and 5.

## Options

1. **Explicit dynamics for both:** robust, but springback by dynamic relaxation is slow and
   less accurate than static implicit springback (Lee, Yoon & Yang 1999).
2. **Static implicit for both:** large steps, but Newton's method struggles with contact
   that changes in every iteration, and each iteration needs a sparse factorisation.
3. **Explicit forming, then static implicit springback:** each procedure where it is
   strongest. The standard approach in forming simulation.

## Decision

Option 3.

**Forming (explicit):**

- Central-difference time integration with a lumped mass matrix, in f64.
- Time step Δt = 0.9·L/c (the factor 0.9 is the default), with c the plane-stress wave speed
  and L the element's characteristic length; the theory chapter defines both.
- A virtual tool speed of 2–5 m/s with smooth ramps, so that the process stays
  quasi-static.
- Targeted mass scaling: only blank elements whose own stable step L/c is below the target
  get extra mass, enough to raise it to the target. The target is a step before the
  time-step factor, so the solver's step is never below the factor times the target
  (SPEC.md, "Defaults"). The added mass is reported in grams and as a percentage of the blank
  mass.
- The ratio of kinetic to internal energy is monitored and should stay at or below 5–10 %.
- Selective mass scaling comes later, behind an "apply M⁻¹" operator, so that the time loop
  does not change when it arrives. No subcycling.
- Adaptive refinement inside the time loop: a forest of quadtrees with 1→4 splits, 2:1
  balance and at most one hanging node per edge; refine only, at most 2 levels by default
  and 3 at most. The indicators are the angle between neighbouring normals and a look-ahead
  to approaching tools. The parent's integration-point state passes to its children.

**Springback (implicit, static):**

- Newton–Raphson with the consistent elastoplastic and geometric tangent, line search and
  adaptive steps.
- The tool contact forces at the end of forming become external loads and are released to
  zero over 1 to 10 steps.
- 3-2-1 supports, chosen automatically near the centre of gravity or by the user.
- The refined mesh is kept; hanging nodes are eliminated as constraints; a small drilling
  stiffness is added.
- Linear solves use faer: supernodal LLᵀ with an LDLᵀ fallback, the symbolic factorisation
  reused between iterations, and a check of the matrix inertia.
- An arc-length or implicit-dynamic fallback for snap-through comes in phase 2.

## Consequences

- The explicit loop needs energy accounting from the start (kinetic, internal, hourglass,
  contact and sliding, external work), because it is the main check of a run's quality
  (R-EXP, R-RES).
- Mass scaling changes the dynamics. The checks panel (R-RES-09) shows the three run checks,
  the motion, the energy balance with the kinetic-to-internal energy ratio, and the added
  mass, so that a student can judge a run.
- Springback needs the element's consistent tangent (FS-301), which the explicit solver does
  not; it is tested against finite differences of the internal force.
- Both procedures use the same element and integration points (ADR-0006), and the formed
  `BlankState` carries the contact forces to be released (ADR-0004).

## Approval

Accepted by the owner on 2026-12-12, in FS-003's pull request. The procedure was accepted with
the plan on 2026-12-11. The owner also decided that the mass-scaling target is a step before
the time-step factor, which gives about 84 % added mass on the unrefined 4 mm mesh of the
Lecture level instead of about 127 %. The owner accepted the performance budget as
ARCHITECTURE.md describes it: FS-253 proposes the four numbers, and the owner approves each.
