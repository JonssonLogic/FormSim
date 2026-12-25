---
id: FS-224
title: >-
  Penalty contact: offsets, current thickness, damping, friction, per-tool
  forces and energies
status: To Do
assignee: []
created_date: '2026-12-13T18:08:51Z'
updated_date: '2026-12-25T09:29:40Z'
labels:
  - tier-a
  - lane-explicit
  - numerics
milestone: m-2
dependencies:
  - FS-223
  - FS-106
  - FS-112
  - FS-230
ordinal: 224000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Contact as ADR-0008 describes it, replacing M1's simplifications (FS-112): the gap with the current nodal thickness and the tool offset, damping of 20 % of critical in compression only, Coulomb friction (default μ = 0.125, SPEC.md) with the sliding energy, contact against Nagata tools through FS-223's search, and the per-tool forces and energies. On ARCHITECTURE.md's critical path (FS-211 → FS-224 → FS-243), a priority for picking work, not a chain of dependencies. An outline: the lane's Preparation session details it before Ready.

**Requirements:** R-PROC-03 (Coulomb friction), R-RES-07 (tool forces), R-EXP-01 (contact and sliding energy).

**Owned paths:** `crates/formsim-contact/` and the contact calls in `crates/formsim-explicit/` (detailed before Ready).

**Contracts:** none.

**Theory:** `docs/theory/explicit.md`, the contact sections that FS-230 writes; ADR-0008.

**Interface:** detailed before Ready.

**Pitfalls:** damping never makes the normal force tensile (explicit.md#contact-in-m1, "Added in M2"); friction must not create energy: the sliding energy is never negative.

**Out of scope:** pressure-dependent friction and draw beads (phase 2).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Pressing equilibrium: a blank pressed between a punch and a die at rest carries the same total force in both tools, within FS-230's tolerance
- [ ] #2 An analytical sliding case (a block sliding under friction) matches the Coulomb solution within FS-230's tolerance
- [ ] #3 The sliding energy is never negative, and the contact and sliding energies enter the balance of FS-106
- [ ] #4 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Public items documented; the theory chapter updated if a formula changed
- [ ] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [ ] #6 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-25 · Opus 5.5 (orchestrator) · From FS-111 (#36, merged as 8505258; ADR-0011 accepted): formsim-api re-exports formsim-explicit's Energies (ADR-0011, point 6), so the contact damping and sliding energies that this task adds to it are a change to the facade's contract, though this task says 'Contracts: none'. When detailing: name the change and give the task the contract label, or first make Energies, QualityReport and Extremes #[non_exhaustive] in their crates (itself a contract change, smaller).
<!-- SECTION:NOTES:END -->
