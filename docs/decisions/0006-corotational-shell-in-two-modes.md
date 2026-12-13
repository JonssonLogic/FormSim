# ADR-0006: A corotational shell element in two modes

- Status: Accepted
- Date: 2026-12-12
- Needs owner: yes (architecture)
- Tasks: FS-003, FS-105, FS-211

## Context

The shell element decides accuracy, speed and how much else is possible: adaptive refinement
with hanging nodes, springback on the same mesh, anisotropic plasticity through the
thickness. The research is in `docs/research/01-fe-methods.md`, section 1. Forming needs a
cheap element; springback needs accurate bending and a consistent tangent.

## Options

1. **A 4-node corotational Reissner–Mindlin quad** (Belytschko, Lin & Tsay 1984), in two
   modes: full 2×2 integration with assumed natural transverse shear strains (Dvorkin & Bathe
   1984), or one-point integration with hourglass control. Standard in forming codes; local,
   so it works with hanging nodes; the same element serves springback.
2. **A rotation-free triangle (EBST):** translations only and cheap, but it computes curvature
   from neighbouring elements, which hanging nodes break.
3. **A solid-shell:** captures through-thickness effects such as ironing, but its time step is
   limited by the thickness unless selective mass scaling is used.
4. **Kirchhoff–Love subdivision or isogeometric shells:** smooth, but heavy to implement and to
   refine locally.

## Decision

Option 1:

- A 4-node corotational Reissner–Mindlin quad with 6 degrees of freedom per node.
- **Accurate mode (the default):** 2×2 in-plane integration, the Belytschko–Wong–Chiang
  warping correction, and Dvorkin–Bathe assumed natural transverse shear strains.
- **Fast mode:** one-point integration (Belytschko–Tsay) with the Belytschko–Wong–Chiang
  warping correction and physical hourglass control (Belytschko & Leviathan 1994).
- **Through the thickness:** Gauss integration with 3 to 9 points (default 7), with a Lobatto
  option. Plane stress, with the thickness updated from ε33.
- **Degenerate elements:** a C0 triangle covers them (for example at transitions).
- **Springback uses the same element and the same integration points,** with the consistent
  elastoplastic tangent, the geometric stiffness and a small drilling stiffness, so no state
  mapping is needed between forming and springback.
- The element interface leaves room for solid-shells later (ADR-0001).

M1 builds the fast mode (FS-105, element v0) with two simplifications: no
Belytschko–Wong–Chiang correction, and the hourglass control of Belytschko, Lin and Tsay
(1984) in place of physical stabilization. M2 adds both, and the accurate mode, the triangle
and the mass and time-step rules for all element types (FS-211 to FS-213).

## Consequences

- One code base serves both modes, so the two modes share kinematics, the corotational frame,
  the thickness update and the material interface.
- The fast mode needs hourglass energy in the energy balance (R-EXP), and its hourglass
  settings influence springback; the accurate mode has no hourglass modes.
- Rotary inertia is scaled for the time step; the theory chapter gives the rule.
- Contact uses the current thickness from the element (ADR-0008).

## Approval

Accepted by the owner on 2026-12-12, in FS-003's pull request. The element choice was accepted
with the plan on 2026-12-11. On 2026-12-13 the owner decided the order of work: FS-105 builds
the fast mode without the Belytschko–Wong–Chiang correction in M1, and FS-211 adds the
correction in M2 together with the accurate mode, once the paper is available. Also on
2026-12-13, in FS-004's pull request, the owner decided that M1's fast mode uses the
hourglass control of Belytschko, Lin and Tsay (1984), with their correction of the membrane
hourglass rates of warped elements, and that FS-211 brings the physical stabilization of
Belytschko and Leviathan (1994) in M2, together with the Belytschko–Wong–Chiang correction.
In the same pull request the owner accepted the two places where `docs/theory/shell.md`
departs from that paper's printed scheme:
- **Conjugate moments.** The membrane hourglass forces get the moments zw Qᴹy and −zw Qᴹx,
  which make the hourglass forces self-equilibrated. BLT do not have them.
- **Elastic moduli.** M1 uses the elastic E and G in plastic regions, where BLT use the tangent
  ½Ĉαα, which M1 does not compute. Belytschko and Leviathan (1994, §6.3.4) found that the
  elastic modulus made little difference in their plastic test.
