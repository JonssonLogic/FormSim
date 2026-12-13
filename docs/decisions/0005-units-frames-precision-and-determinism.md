# ADR-0005: Units, frames, precision and determinism

- Status: Accepted
- Date: 2026-12-12
- Needs owner: yes (conventions every module follows)
- Tasks: FS-003, FS-005

## Context

Every numerical module shares these conventions, and the classic bugs of solver codes hide
in them: a unit off by 1000, a stress in the wrong frame, engineering shear strain mixed with
tensor shear strain (a factor of 2), single precision where double is needed, and sums whose
bits change with the number of threads. Fixing the conventions once, before the first solver
code, lets every task and every review check against one page. The course's material data
and settings use mm, tonne, s, N and MPa.

## Options

- **Units:** SI (m, kg, s, N, Pa), or the consistent set mm, tonne, s, N, MPa that the
  course uses. Mixed units with conversions at every boundary were not considered.
- **Precision:** f32 throughout (half the memory, but a displacement per time step of about
  10⁻⁴ mm is close to the f32 resolution of a coordinate of 10³ mm, about 6·10⁻⁵ mm), f64
  throughout (twice the memory for stored results), or f64 for solver state and f32 for
  stored results.
- **Parallel sums:** atomic adds or per-thread buffers (results depend on scheduling), graph
  colouring (must be redone after every refinement), or compute-then-gather with ordered
  reductions (bit-identical, no colouring).

## Decision

**Units:** mm, tonne, s, N and MPa, a consistent set: 1 N = 1 t·mm/s². Density is in t/mm³
(steel 7.85·10⁻⁹), energy in N·mm (= mJ), velocity in mm/s. Every value shown to a user
carries its unit (R-UX). Added mass is shown in grams.

**Frames:**

- The **global frame** (X, Y, Z) is the right-handed frame of the project's geometry, in mm.
- The **shell normal** of the blank is the normal of the blank face that the user selects
  (in `.fsgeo`, the face's normal; for a blank generated in a plane, the plane's normal as
  the project states it). The mesher numbers each element's nodes counterclockwise about
  that normal, by the right-hand rule, so the element's third axis starts along it. The
  **top** surface is the side the normal points to, the **bottom** the other side; layer
  results named top and bottom are at +t/2 and −t/2 along the normal. Which surface meets
  the punch depends on the setup, not on this convention.
- The **element frame** is the corotational orthonormal frame of a shell element (or of an
  integration point); its third axis is the shell normal.
- The **material frame** (1, 2, 3): axis 1 is the rolling direction, projected onto the
  shell at t = 0 and then rotated with the in-plane polar rotation of the element; axis 3 is
  the shell normal; axis 2 = axis 3 × axis 1. Constitutive updates and stored stress and
  strain tensors are in the material frame. In M1 the element frame serves as the material
  frame (FS-104, FS-105); FS-207 (M2) introduces the frame described here.
- The **rolling direction** is a vector in the global frame (default +X), given in the
  project. At t = 0 it is projected onto each element's plane; a vector within 10° of an
  element's normal is a validation error.
- In-plane angles of material directions (for example the r-values at 0°, 45° and 90°, or an
  off-axis test) are measured counterclockwise about the shell normal from axis 1. They are
  radians in code and degrees in the UI and project files.

**Voigt notation:**

- In-plane vectors are ordered (11, 22, 12): stress (σ11, σ22, σ12) and strain
  (ε11, ε22, γ12), where **strains use engineering shear γ12 = 2ε12** and stresses use the
  tensor component σ12. The plane-stress elastic matrix is then
  E/(1−ν²)·[[1, ν, 0], [ν, 1, 0], [0, 0, (1−ν)/2]]. With this pairing the Voigt dot
  product gives the work: the work increment per unit volume is σ·Δε, and the elastic energy
  per unit volume is ½σ·εᵉ.
- Transverse shear is ordered (23, 31), with γ23 and γ31 for strains.
- Full 3-D vectors, where needed, are ordered (11, 22, 33, 12, 23, 31), with the same shear
  rule.

**Signs and measures:** tension is positive. Strains in results are logarithmic (true)
strains; the in-plane principal strains satisfy ε1 ≥ ε2. ε3 = ln(t/t0), and thinning is
(t0 − t)/t0, positive when the sheet gets thinner. The contact normal of a tool points from
the tool toward the blank, so a contact gap is positive when open and negative in
penetration (ADR-0008).

**Precision:** all solver state is f64. Stored results are f32, except the `BlankState`
(`.fsstate`), which is f64 so that it is lossless (ADR-0004).

**Determinism:** results are bit-identical for any number of threads, and between repeated
runs of the same build on the same platform.

- Parallel loops write disjoint outputs. Sums scattered to nodes use two passes, "compute,
  then gather": elements write their contributions to per-element slots, and each node then
  sums its slots in a fixed order.
- Reductions (energies, total forces) sum fixed-size chunks in order, then the chunk sums in
  order. Never `par_iter().sum()`, atomics or per-thread accumulators for floating-point
  sums.
- Nothing that affects results iterates over a hash map or hash set; use vectors, sorted
  maps, or sort first.
- Random numbers come from a seeded generator in `formsim-core`.
- Node and element numbering is deterministic, including the numbering of new elements made
  by refinement.
- Every crate with parallel code has a test that runs with 1 and 16 threads and compares the
  results bit for bit. `formsim-core` provides the helpers (FS-005); FS-235 tests the full
  solver.

## Consequences

- Reviewers check units, frames, the shear convention and determinism on every numerical
  pull request (docs/process/review-checklist.md).
- Reference values in tasks and theory chapters use these units and conventions. A value from
  a paper in other units is converted in the theory chapter, with the conversion shown.
- Imports convert to mm at the boundary: the SOLIDWORKS API works in metres, and STL files
  carry no units, so the user confirms their unit.
- Golden-file tests can compare bit for bit across thread counts. Comparisons across
  platforms use tolerances, because the platform's maths library may round `exp` and `pow`
  differently.

## Approval

Accepted by the owner on 2026-12-12, in FS-003's pull request. The units, the precision and
the determinism rule were accepted with the plan on 2026-12-11; the owner also accepted what
is new here: the Voigt order, the three frames, the rolling direction as a global vector and
the top and bottom surfaces defined by the shell normal. On 2026-12-13, in FS-004's pull
request, the owner decided that M1 uses the element frame as the material frame. That frame
follows the element's side 1–2, which Belytschko, Lin and Tsay (1984, Appendix A) find
accurate while the in-plane shear strains stay below about 10 %. FS-207 introduces the
material frame above in M2, and M1 results can change with it.
