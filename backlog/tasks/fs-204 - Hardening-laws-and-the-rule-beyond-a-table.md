---
id: FS-204
title: Hardening laws and the rule beyond a table
status: To Do
assignee: []
created_date: '2026-12-13T18:08:30Z'
updated_date: '2026-12-13T18:09:46Z'
labels:
  - tier-b
  - lane-material
  - numerics
milestone: m-2
dependencies:
  - FS-104
  - FS-200
ordinal: 204000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The isotropic hardening laws of R-MAT-03 in `formsim-material`: Swift, Voce, Hockett–Sherby and Swift–Voce besides the table, and the rule for strains beyond a table that FS-200 states, which replaces M1's linear continuation (default: the Swift fit through the curve's end points; linear continuation as an option). An outline: the lane's Preparation session details it before Ready.

**Requirements:** R-MAT-03.

**Owned paths:** `crates/formsim-material/src/hardening.rs` and its tests (detailed before Ready).

**Contracts:** none.

**Theory:** `docs/theory/material.md#hardening`, as FS-200 extends it.

**Interface:** detailed before Ready.

**Pitfalls:**
- The rule beyond a table must keep σy continuous at the last point; state whether the slope may jump.
- M1's one warning per run stays: a run beyond the table says which rule it used.

**Out of scope:** fitting laws to test data (later); the material library (FS-206).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each law's value and slope at the reference points of FS-200's chapter match within 1e-12 relative
- [ ] #2 Swift with K 609 MPa, ε0 0.0101 and n 0.167 gives 282.71 MPa at ε̄p = 0 and 544.25 MPa at 0.5 (as in FS-104), and the exact Swift fit through the BH250 curve's end points with ε0 = 0.0101 gives n = 0.16399 and K = 608.84 MPa (computed in the planning, confirmed by FS-200), within 1e-5 relative
- [ ] #3 Beyond the BH250 curve's last point, the default rule follows the Swift fit and the option continues the last segment; σy is continuous at the last point in both
- [ ] #4 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Public items documented; the theory chapter updated if a formula changed
- [ ] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->
