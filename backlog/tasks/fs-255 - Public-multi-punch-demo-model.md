---
id: FS-255
title: Public multi-punch demo model
status: To Do
assignee: []
created_date: '2026-12-13T18:09:20Z'
labels:
  - tier-b
  - lane-validation
  - local
milestone: m-2
dependencies: []
ordinal: 255000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A public multi-punch forming model of FormSim's own, with simple geometry: a blankholder and two punches that move in sequence (for example a bracket bent and then flanged), built in SOLIDWORKS through its API and committed as STEP and SLDPRT files. It replaces private models in every public test and tutorial. It needs SOLIDWORKS, so it runs in a "Local tasks" session. An outline: the Preparation session details it before Ready.

**Requirements:** R-PROC-02 (several punches in sequence or overlapping).

**Owned paths:** `benchmarks/` (the model's folder; detailed before Ready).

**Contracts:** none.

**Theory:** none.

**Interface:** none.

**Pitfalls:** the model must be original: no geometry taken from private models.

**Out of scope:** running it in FormSim (FS-251).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The model has a blankholder and two punches whose strokes can run in sequence or overlap, and its tools are exported as STEP and SLDPRT files in benchmarks/
- [ ] #2 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [ ] #4 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
<!-- DOD:END -->
