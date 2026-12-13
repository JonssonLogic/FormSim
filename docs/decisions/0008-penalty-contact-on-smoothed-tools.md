# ADR-0008: Penalty contact on smoothed rigid tools

- Status: Accepted
- Date: 2026-12-12
- Needs owner: yes (architecture)
- Tasks: FS-003, FS-106, FS-107, FS-222, FS-223, FS-224

## Context

The tools are rigid surfaces from CAD; the blank is a shell mesh that slides over them.
Faceted tool surfaces cause contact-force oscillations and springback that depends on the tool
mesh (Hama et al. 2008; Neto et al. 2014). Force-controlled blankholders and nodes pinched
between two tools must work. The research is in `docs/research/01-fe-methods.md`, section 3.

## Options

- **Enforcement:** penalty forces, or kinematic constraints (defence-node methods). Kinematic
  constraints are exact, but they complicate force-controlled blankholders, nodes between two
  tools, and selective mass scaling.
- **Tool surface:** flat facets (oscillations), Phong or PN triangles (their normals do not
  match their geometry), Nagata patches (local, need only vertex positions and normals), or
  exact NURBS (needs a CAD kernel in Rust).
- **Search:** brute force (fine for M1's small tests), or a bounding-volume hierarchy per tool.

## Decision

- **One-way penalty contact** from blank nodes to rigid tool surfaces.
- **Tool surfaces:** the CAD tessellation with exact CAD normals at the vertices, smoothed
  with Nagata patches (Nagata 2005), including their crease and degenerate cases (Neto et al.
  2013). The contact normal comes from the patch.
- **Gap:** g = (x − p)·n − (t_node/2 + tool_offset), where p is the closest point on the
  tool, n the tool's contact normal at p, pointing from the tool toward the blank (ADR-0005),
  and t_node the current shell thickness at the node. The tool offset defaults to 0: the
  CAD face is the real tool face.
- **Penalty stiffness:** k = 0.1·m/Δt², with the node's mass after mass scaling.
- **Damping:** 20 % of critical, c = 0.4·√(k·m), in compression only: while g < 0, the
  normal force on the node is fn = max(0, −k·g − c·ġ), so damping never makes the total
  normal force tensile.
- **Friction:** Coulomb with elastic-slip regularisation (a return mapping), μ = 0.125 by
  default, behind an interface that later allows μ to depend on pressure, velocity and plastic
  strain.
- **Search:** tools only translate, so each tool gets one static axis-aligned
  bounding-volume hierarchy, built once in the tool's own frame. Each blank node keeps a
  candidate list with a margin, refreshed when its relative travel exceeds half the margin.
  The closest point is found by Newton projection onto the patch, starting from the
  flat-triangle projection.
- **Force-controlled blankholders** are 1-DOF rigid bodies in the same time loop.
- **Output:** forces and energies per tool, including the sliding (friction) energy.

M1's explicit solver (FS-106) searches flat triangles through FS-107's bounding-volume
hierarchy, which returns the same closest point as a brute-force search (FS-107 tests that).
M1's gap uses the initial thickness, t0/2, and M1 has no damping and no friction. M2 adds the
Nagata patches, the candidate lists, the Newton projection, the current thickness, damping
and friction (FS-222 to FS-224).

## Consequences

- The `.fsgeo` format must carry exact normals per face vertex, with vertices duplicated
  across sharp edges and a weld map (R-GEO); converters and the add-in must provide them.
- Penalty contact allows small penetrations; the stiffness rule ties them to the time step
  and the scaled mass, and the contact energy appears in the energy balance.
- Tool features smaller than the blank's elements can be missed by node-to-surface contact;
  the mesh preview and the refinement look-ahead must account for tool radii.
- Damping and friction dissipate energy; the energy balance includes both, and sliding energy
  must be non-negative.

## Approval

Accepted by the owner on 2026-12-12, in FS-003's pull request. The contact scheme was accepted
with the plan on 2026-12-11. On 2026-12-13, in FS-004's pull request, the owner amended the
milestone sentence: M1 searches through FS-107's hierarchy instead of brute force, and its
contact uses t0/2 with no damping and no friction.
