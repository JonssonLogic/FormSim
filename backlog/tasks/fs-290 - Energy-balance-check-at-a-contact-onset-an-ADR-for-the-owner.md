---
id: FS-290
title: 'Energy balance check at a contact onset: an ADR for the owner'
status: To Do
assignee: []
created_date: '2026-12-26T06:30:47Z'
labels:
  - needs-owner
  - lane-validation
dependencies:
  - FS-110
ordinal: 290000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From FS-110's review (#42, round 1); a decision for the owner, as an ADR, because it changes a check's limit or the reported figure. The energy balance error at a contact onset is the explicit scheme's own error, not a defect, and M1's plausibility check (at most 1 % at every history row) cannot hold it with the margin the check expects.

- **The identity:** with central differences, trapezoidal work and a constant step, Ekin + Wint − Wc = Σa Δt²|fa|²/(8 ma) exactly, where fa is the net force on node a. With explicit.md's penalty k = 0.1 m/Δt² this is 2.5 % of the penalty energy wherever the contact force dominates. The single-node case of explicit.md#contact-in-m1 gives 2.5 % of Ec in every contact step.
- **The dome (FS-110):** the coarse dome's row at t = 0.5612 ms has a balance error of 0.901 % of Wtool (1.74 % of Ec), against the 1 % limit; after the ramp (t ≥ 1 ms) the rows stay below 0.005 % (coarse) and 0.0001 % (full). Whether a row falls in the few microseconds after an impact decides the check's value. The largest error over every step is 1.917 % (coarse) and 1.968 % (full), and `formsim run` prints the latter in the demo, while the rows' largest is 0.069 % for the full dome.

**Questions for the owner:**
1. The balance check of the plausibility checks: (a) apply it from t ≥ tr, as the energy ratios are; (b) keep it at every row and accept that a solver change can move a row onto an impact; (c) a floor on the denominator in explicit.md#energies, which changes the balance error the solver reports (a theory change, and a separate task).
2. Whether `formsim run` (and the log's completed line, FS-279) also gives the history rows' largest balance error beside the per-step one, so that a demo does not show a number above 1 % for a run that meets its checks.
3. Whether the hourglass check also requires Ehg ≥ 0 (or bounds |Ehg|): stricter than M1's wording, and it would catch a negative hourglass energy, which the ratio Ehg/Eint does not see when Eint stays positive.

**Owned paths:** `docs/decisions/` (the ADR); then, depending on the answers, `crates/formsim-api/tests/m1_dome.rs` and `docs/validation/` (1a, 3), `docs/theory/explicit.md` and `crates/formsim-explicit/` (1c), `crates/formsim-cli/` and the string table (2).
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
