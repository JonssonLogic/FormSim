---
id: FS-244
title: 'BlankState: lossless and serialisable'
status: To Do
assignee: []
created_date: '2026-12-13T18:09:11Z'
updated_date: '2026-12-23T07:11:53Z'
labels:
  - tier-a
  - lane-geometry
  - contract
milestone: m-2
dependencies:
  - FS-242
  - FS-243
  - FS-102
ordinal: 244000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The `BlankState` of ADR-0004 in `formsim-mesh`: the mesh with its refinement tree, coordinates and rotations, thickness, stress, plastic strain and history at every integration point, the material axes, and the tool contact forces at the end of an operation, all in f64, written to and read from `.fsstate` in FS-102's container. It is the hand-over from forming to springback (FS-305). The `.fsstate` content is part of the results contract: the implementer writes its ADR with "Needs owner: yes". An outline: the lane's Preparation session details it before Ready.

**Requirements:** none directly; R-SPB-01 needs it (springback follows forming).

**Owned paths:** `crates/formsim-mesh/`, its ADR and the `.fsstate` part of `docs/formats/results.md` (detailed before Ready).

**Contracts:** the `.fsstate` content, with its ADR (Needs owner: yes).

**Theory:** ADR-0004; `docs/theory/mesh.md`, the BlankState section that FS-240 writes.

**Interface:** detailed before Ready.

**Pitfalls:** lossless means every bit: no f32 anywhere in the state.

**Out of scope:** the springback procedure (FS-305).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Writing and reading a BlankState after a refined forming run gives back every value bit for bit
- [ ] #2 cargo xtask check passes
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
2026-12-23 · Opus 5.5 (orchestrator) · From FS-102 (#18, merged as ad9c8d4; ADR-0010 accepted): write the blank-state records (content kind 2, f64 arrays) with ResultsWriter::write_record, tags from 6, registered in docs/formats/results.md, and read them through Container. A change to the results content is a contract change.
<!-- SECTION:NOTES:END -->
