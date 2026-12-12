---
id: FS-016
title: 'Process documents: follow-ups from the review of FS-015'
status: To Do
assignee:
  - '@orchestrator'
created_date: '2026-12-12T12:57:20Z'
labels:
  - lane-process
dependencies: []
ordinal: 16000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-ups from the review of FS-015 (#8, round 1 verdict). Process documents only; the orchestrator writes them as preparation work, through a pull request and a reviewer.

1. **Changed reference values:** when a verifier fix changes a reference value, nothing re-checks the implementation #N against it: the scoped re-review of #M looks only at the verify branch, and its prompt does not name #N. Decide how the re-review of #M re-checks #N, for example with "Implementation: pull request #N." in the prompt (orchestrator.md §6) and a sentence in the round-2 part of reviewer.md.
2. **The verifier's fix rounds:** orchestrator.md §6 runs a review loop on #M, but `verifier.md` has no fix-round section. Say how the verifier reads the verdict on #M, names its fix commits and reports.
3. **`take-task` and the verifier:** the skill never starts a verifier for a `numerics` task. Say how a `/take-task` session starts it (orchestrator.md step 4), names #M to the reviewer and merges #M first (orchestrator.md step 7).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 When a verifier fix changes a reference value, the re-review of the verifier's pull request #M also re-checks the implementation #N against it (orchestrator.md §6 and reviewer.md, round 2)
- [ ] #2 verifier.md has a fix-round section: how the verifier reads the verdict on #M, names its fix commits and reports
- [ ] #3 The take-task skill starts the verifier for a numerics task, names #M to the reviewer and merges #M first
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->
