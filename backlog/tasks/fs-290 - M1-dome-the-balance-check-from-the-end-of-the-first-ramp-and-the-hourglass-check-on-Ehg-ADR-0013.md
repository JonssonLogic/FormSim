---
id: FS-290
title: >-
  M1 dome: the balance check from the end of the first ramp, and the hourglass
  check on |Ehg| (ADR-0013)
status: To Do
assignee: []
created_date: '2026-12-26T06:30:47Z'
updated_date: '2026-12-26T19:19:29Z'
labels:
  - lane-validation
  - tier-c
dependencies:
  - FS-110
ordinal: 290000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From FS-110's review (#42, round 1); a decision for the owner, as an ADR, because it changes a check's limit or the reported figure. The energy balance error at a contact onset is the explicit scheme's own error, not a defect, and M1's plausibility check (at most 1 % at every history row) cannot hold it with the margin the check expects.

- **The identity:** with central differences, trapezoidal work and a constant step, Ekin + Wint − Wc = Σa Δt²|fa|²/(8 ma) exactly, where fa is the net force on node a. With explicit.md's penalty k = 0.1 m/Δt² this is 2.5 % of the penalty energy wherever the contact force dominates. The single-node case of explicit.md#contact-in-m1 gives 2.5 % of Ec in every contact step.
- **The dome (FS-110):** the coarse dome's row at t = 0.5612 ms has a balance error of 0.901 % of Wtool (1.74 % of Ec), against the 1 % limit; after the ramp (t ≥ 1 ms) the rows stay below 0.005 % (coarse) and 0.0001 % (full). Whether a row falls in the few microseconds after an impact decides the check's value. The largest error over every step is 1.917 % (coarse) and 1.968 % (full), and `formsim run` prints the latter in the demo, while the rows' largest is 0.069 % for the full dome.

**Decided by the owner on 2026-12-26 (ADR-0013, `docs/decisions/0013-energy-checks-at-a-contact-onset.md`, #43):**
1. The dome's balance check applies to the history rows from the end of the first ramp, t ≥ tr = 1 ms, like the energy ratios; its limit stays 1 %.
2. `formsim run` keeps printing the largest balance error over every step; the figure a run reports and its threshold are decided in M2 (FS-230, FS-234, R-RES-09's checks panel). Nothing changes in the CLI or the string table here.
3. The hourglass check bounds |Ehg|/Eint ≤ 10 % from t ≥ tr, so that a negative hourglass energy of real size fails it.

**The work left:** decisions 1 and 3 in `crates/formsim-api/tests/m1_dome.rs` (the checks, and tests of the check functions that show each: a balance error above 1 % before tr passes and one from tr on fails; a negative Ehg beyond 10 % of Eint fails); a new entry in `docs/validation/log.md` with both domes' values under the new checks (the coarse dome in the test suite, the full dome's results through `FORMSIM_DOME_RESULTS`); `docs/validation/m1-demo.md`'s description of both checks and its table. Criteria and the scaffold come in a Preparation session before Ready.

**Owned paths:** `crates/formsim-api/tests/m1_dome.rs`; `docs/validation/log.md` (a new entry); `docs/validation/m1-demo.md`.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Public items documented; the theory chapter updated if a formula changed
- [ ] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [ ] #6 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
- [ ] #7 Student-facing errors are dialogs with cause and fix; UI strings are in the string table
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-26 · Opus 5.5 (orchestrator) · Decided by the owner in the decisions session: ADR-0013 (#43), the orchestrator's recommendation on each question. 1(a): the dome's balance check from t ≥ tr, limit 1 %. 2(i): `formsim run` keeps the per-step figure until M2's energy accounting decides the reported figure (notes added to FS-230, FS-234 and FS-279). 3(a): the hourglass check on |Ehg|/Eint ≤ 10 %. The needs-owner label is removed; the task keeps the test and document changes, and a Preparation session writes its criteria and scaffold.
<!-- SECTION:NOTES:END -->
