# ADR-0012: The energy test starts with Kirchhoff rotation rates

- Status: Accepted
- Date: 2026-12-25
- Needs owner: yes (an acceptance criterion and its tolerance)
- Tasks: FS-106

ADR-0011 is reserved for `formsim-api` v0 (FS-111), so this ADR takes the next free number.

## Context

FS-106's criterion 4 tests R-EXP-01, that an elastic run conserves energy. An elastic, clamped
8 × 8 plate (10 × 10 mm, t 1 mm; all six degrees of freedom of the boundary nodes clamped) is
started with the transverse velocity v_z = 100 sin(πx/10) sin(πy/10) mm/s and run at a
time-step factor of 0.2. Over 5000 steps, Ekin + Eint + Ehg must stay within 1e-3 relative of
Ekin(0), and the balance error ([explicit.md](../theory/explicit.md#energies)) must stay below
1e-3 at every step. The factor 0.2 was the owner's call in FS-006.

The verifier's reference, a linearised BT plate built from shell.md's internal power
(`tools/refcalc/fs_106_explicit_loop.py`, pull request #33), and the implementation (pull
request #34) agree: the energy stays within 8.42e-4 of Ekin(0), but the balance error reaches
1.52e-3 (step 1248) and is above 1e-3 first at step 25. A correct implementation fails the
criterion as written.

**The cause** is the start. It moves w only, but a bending mode also turns its nodes with the
slopes, so the start is not one. 2.7 % of Ekin(0) goes into the three highest modes, rotations
against the transverse shear (ω = 6.0e6 to 6.7e6 rad/s). At the factor 0.2 their (ωΔt)²/4 is
about 0.024, so they dominate the deviation: 6.4e-4 of its modal bound of 8.9e-4, against
1.25e-4 from the first mode. The balance error then reaches nearly twice the deviation,
because its denominator, max(Ekin, Eint + Ehg), drops to about Ekin(0)/2 while the energy moves
between kinetic and internal.

**The criterion's explanation** uses ω ≈ 5.6e5 rad/s, the thin-plate value. The 8 × 8 BT plate
has ω1 = 4.98e5 rad/s, so (ω1Δt)²/4 is 1.35e-4 at the factor 0.2 and 2.74e-3 at 0.9, not
1.7e-4 and 3.4e-3 (the verifier's finding 2).

The verifier's table, the largest deviation and the largest balance error over 5000 steps:

| Start | Factor 0.2 | Factor 0.1 |
|---|---|---|
| v_z only (criterion 4 as written) | 8.42e-4 / 1.52e-3 | 2.09e-4 / 3.74e-4 |
| v_z with Kirchhoff rotation rates | 2.07e-4 / 2.85e-4 | 5.08e-5 / 7.03e-5 |
| the discrete first mode | 1.35e-4 / 1.35e-4 | 3.38e-5 / 3.38e-5 |

## Options

1. **Keep the start, raise the balance limit to about 2e-3:** no change to the test's setup,
   but a looser tolerance. The measured 1.52e-3 leaves a margin of 1.3, so a defect that adds
   a third to the balance error would still pass.
2. **Start with Kirchhoff rotation rates,** ω_x = ∂v_z/∂y and ω_y = −∂v_z/∂x (shell.md's
   right-hand rule, for which the transverse shear rates γ̇31 and γ̇23 of the start vanish).
   The start is then close to the first bending mode. The limits (1e-3) and the factor (0.2)
   stay; the deviation (2.07e-4) and the balance error (2.85e-4) keep margins of 4.8 and 3.5.
   The start option of FS-106's setup must give rotation rates as well as translations.
3. **Keep the start, run at the factor 0.1:** 2.09e-4 and 3.74e-4, with the limits unchanged.
   It overrides the FS-006 call of 0.2, the 5000 steps then cover half the time, and the test
   says less about the time step's effect at factors in use.

## Decision

Option 2. Criterion 4 starts the plate with the transverse velocity and the rotation rates of a
Kirchhoff plate. Its limits, 1e-3 for the energy and 1e-3 for the balance error, and its factor
of 0.2 stay. No tolerance is loosened, the test keeps a margin that shows a defect, and its
start no longer excites the shear modes that the criterion does not test.

## Consequences

- FS-106's criterion 4 is amended in a board commit: at the nodes that are not clamped, the
  start gives v_z = 100 sin(πx/10) sin(πy/10) mm/s, ω_x = 10π sin(πx/10) cos(πy/10) rad/s and
  ω_y = −10π cos(πx/10) sin(πy/10) rad/s. Its explanation uses ω1 = 4.98e5 rad/s.
- The verifier's script gives Ekin(0) for the new start, which now holds rotary kinetic energy,
  and the deviation and balance error over 5000 steps, as checks.
- The implementer's test starts with the rotation rates, compares Ekin(0) with the verifier's
  value, and loses its `#[ignore]`.
- For the explicit theory of M2 (FS-230): the balance error can reach about twice the relative
  energy deviation, and a shell started with translations only excites its
  rotation-against-shear modes.

## Approval

Accepted by the owner on 2026-12-25, in the orchestrator's session: option 2, from the
verifier's table.
