# ADR-0013: Energy checks at a contact onset

- Status: Accepted
- Date: 2026-12-26
- Needs owner: yes (a check's scope and limit, and the figure the CLI reports)
- Tasks: FS-290

## Context

M1's dome (FS-110, [m1-demo.md](../validation/m1-demo.md)) is checked against plausibility
limits. The balance error ([explicit.md](../theory/explicit.md#energies)) must be at most 1 %
at every history row: one every thousandth of the end time, and one at each state. The
kinetic and hourglass checks, Ekin/Eint and Ehg/Eint at most 10 %, apply only from the end of
the first ramp, t ≥ tr = 1 ms.

**The scheme's error at a contact onset.** FS-110's review (#42) found that with central
differences, trapezoidal work and a constant step, Ekin + Wint − Wc, which an exact
integration keeps at zero, equals Σa Δt²|fa|²/(8 ma), where fa is the net force on node a.
With explicit.md's penalty k = 0.1 m/Δt², this is 2.5 % of the penalty energy wherever the
contact force dominates; the single-node case of
[explicit.md, "Contact in M1"](../theory/explicit.md#contact-in-m1) gives 2.5 % of Ec in every
contact step. In the first microseconds of contact the penalty springs hold nearly all the
energy of the run, so the balance error is large there, and it falls as the internal energy
grows. It is the scheme's own error, not a defect.

**The dome** ([log.md](../validation/log.md)):

| | Coarse (the test suite) | Full (the demo) |
|---|---|---|
| Balance error, the largest over every step | 1.917 % | 1.968 %, between t = 0.400 and 0.405 ms |
| Balance error, the largest of the history rows | 0.901 %, the row at t = 0.5612 ms | 0.069 % |
| Balance error of the rows from t ≥ tr on | below 0.005 % | below 0.0001 % |

The coarse dome passes the 1 % limit only because no history row falls on its worst step.
Its row at t = 0.5612 ms lies on the impact of the four nodes around the pole, and holds
0.901 % of Wtool (1.74 % of Ec). A change that moves the rows or the impact by a few
microseconds can fail the check with no fault in the solver.

**The figure that `formsim run` prints** is the largest over every step:
`completed: 73375 steps to t = 0.011 s, 21 states, largest energy balance error 1.968 %` in
the demo, above the check's 1 % for a run that meets all its checks.

**The hourglass check** bounds Ehg/Eint, so a negative Ehg passes. M1's hourglass resultants
are elastic ([shell.md, "Hourglass control"](../theory/shell.md#hourglass-control)): Ehg is
the energy they store and is not negative when it is computed correctly. A negative Ehg of
real size means a sign error.

## Options

**The balance check of the dome:**

1. **From the end of the first ramp, t ≥ tr,** as the energy ratios are. The check no longer
   depends on where the rows fall. After the ramp the error is at least 200 times below the
   limit, so a lost force or a sign error still breaks it by far.
2. **At every row, as now:** the check stays fragile; a solver change can move a row onto an
   impact.
3. **A floor on the denominator of the balance error** in explicit.md: changes the figure the
   solver reports in every run, a theory change and a task of its own. Which energy scale,
   known before the run, makes a good floor is not obvious.

**The figure that `formsim run` prints:**

1. **No change now.** The figure and its threshold are designed once, in M2, with the full
   energy accounting and the checks panel.
2. **The history rows' largest beside the per-step one:** the rows' largest depends on where
   the rows fall (0.901 % coarse against 0.069 % full), the line gets two numbers, and
   formsim-api's string table, a contract (ADR-0011), changes now and likely again in M2.
3. **The per-step largest after the first ramp:** robust, but "the first ramp" is an M1
   notion; M2 has tools in sequence and several ramps.

**The hourglass check:**

1. **|Ehg|/Eint ≤ 10 %:** the same limit; it catches a negative Ehg of real size, and round-off
   near zero does not trip it.
2. **Ehg ≥ 0 at every row:** stricter, but round-off near zero trips it, so it needs a
   tolerance of its own.
3. **Ehg/Eint ≤ 10 %, as now.**

## Decision

1. **The dome's balance check applies from the end of the first ramp, t ≥ tr,** like the
   energy ratios. Its limit stays 1 %.
2. **`formsim run` keeps printing the largest balance error over every step.** formsim-api's
   string table does not change now. The figure a run reports, and its threshold, are decided
   once in M2, with the full energy accounting (FS-230's theory, FS-234) and the checks panel
   (R-RES-09).
3. **The hourglass check bounds |Ehg|/Eint ≤ 10 %** from the end of the first ramp.

The scheme's error at a contact onset is known and bounded, and the rows after the ramp test
what the check is for. The CLI's 1.968 % is the true figure over every step, and the
validation log explains it; changing the contract twice would cost more than it gains. The
hourglass check becomes stricter only.

## Consequences

- **Removing the rows before tr from the balance check is a loosened check.** This ADR is the
  record that CLAUDE.md requires for it. The hourglass check only becomes stricter.
- **FS-290 makes the change:** `crates/formsim-api/tests/m1_dome.rs`, and the checks' wording
  and values in `docs/validation/m1-demo.md` and `docs/validation/log.md`. The balance values
  fall to those of the rows from tr on: below 0.005 % for the coarse dome and below 0.0001 %
  for the full one.
- **For M2's explicit theory (FS-230):** define the balance figure a run reports, and its
  threshold, so that a correct run's contact onset does not cross it. The onset's error is
  2.5 % of the penalty energy at k = 0.1 m/Δt². Candidates: a floor on the denominator, a
  normalisation by the run's largest energy, or leaving out the ramps.
- **FS-234's criterion 1** ("the energy balance closes within 1 % on the dome") must name the
  figure it applies to: over every step, the dome's onset reaches 1.968 %.
- **FS-279** (the balance figure in `log.txt`'s completed line) waits for that decision and
  gives the same figure as `formsim run`.
- **The checks panel (R-RES-09)** uses the same figure and threshold when its task is
  written.

## Approval

Accepted by the owner on 2026-12-26, in the orchestrator's session: the orchestrator's
recommendation on each of the three questions.
