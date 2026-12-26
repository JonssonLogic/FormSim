---
id: FS-234
title: Full energy accounting and per-part histories
status: To Do
assignee: []
created_date: '2026-12-13T18:09:00Z'
updated_date: '2026-12-26T19:19:31Z'
labels:
  - tier-b
  - lane-explicit
  - numerics
  - contract
milestone: m-2
dependencies:
  - FS-224
ordinal: 234000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The complete energy balance of R-EXP-01 in `formsim-explicit`: kinetic, internal, hourglass, contact, sliding and external work, with added mass, per part and in total, written as histories that the curves of FS-404 read. An outline: the lane's Preparation session details it and writes the scaffold before Ready.

**Requirements:** R-EXP-01 (the energy balance closes), R-RES-05 (energy curves and their sum).

**Owned paths:** `crates/formsim-explicit/` (detailed before Ready).

**Contracts:** the new history records change the results content, which is part of the results contract (ADR-0010 and its rule for changes); the pull request carries the `contract` label.

**Theory:** `docs/theory/explicit.md#energies` and the accounting section that FS-230 writes.

**Interface:** detailed before Ready.

**Pitfalls:** every sum is an ordered sum (ADR-0005).

**Out of scope:** the curves in the viewer (FS-404).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The energy balance closes within 1 % on the dome and on a friction case
- [ ] #2 The sliding energy is never negative
- [ ] #3 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Public items documented; the theory chapter updated if a formula changed
- [ ] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-26 · Opus 5.5 (orchestrator) · From ADR-0013 (FS-290): define the energy balance figure a run reports, and its threshold, so that a correct run's contact onset does not cross it. At a contact onset the central-difference scheme misses Σa Δt²|fa|²/(8 ma), 2.5 % of the penalty energy at k = 0.1 m/Δt²; the M1 dome's per-step balance error reaches 1.968 % in the first microseconds of contact and stays below 0.0001 % after the ramp. Candidates: a floor on the denominator, a normalisation by the run's largest energy, or leaving out the ramps. FS-234's criterion 1 ("closes within 1 % on the dome") must name the figure it applies to; FS-279's log line and the checks panel (R-RES-09) use the same figure.
<!-- SECTION:NOTES:END -->
