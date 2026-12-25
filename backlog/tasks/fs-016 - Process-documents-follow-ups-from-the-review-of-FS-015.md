---
id: FS-016
title: 'Process documents: follow-ups from the review of FS-015'
status: To Do
assignee:
  - '@orchestrator'
created_date: '2026-12-12T12:57:20Z'
updated_date: '2026-12-25T00:47:36Z'
labels:
  - lane-process
dependencies: []
ordinal: 16000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-ups from the review of FS-015 (#8, round 1 verdict), and one from FS-014. Process documents only; the orchestrator writes them as preparation work, through a pull request and a reviewer.

1. **Changed reference values:** when a verifier fix changes a reference value, nothing re-checks the implementation #N against it: the scoped re-review of #M looks only at the verify branch, and its prompt does not name #N. Decide how the re-review of #M re-checks #N, for example with "Implementation: pull request #N." in the prompt (orchestrator.md §6) and a sentence in the round-2 part of reviewer.md.
2. **The verifier's fix rounds:** orchestrator.md §6 runs a review loop on #M, but `verifier.md` has no fix-round section. Say how the verifier reads the verdict on #M, names its fix commits and reports.
3. **`take-task` and the verifier:** the skill never starts a verifier for a `numerics` task. Say how a `/take-task` session starts it (orchestrator.md step 4), names #M to the reviewer and merges #M first (orchestrator.md step 7).
4. **The second ruleset (FS-014):** workflow.md's Git section says that only the deny rules in `.claude/settings.json` stop force pushes. Since 2026-12-13 the ruleset "main: no force push or deletion" (id 29386021, no bypass) also stops them on main; the deny rules still guard the task branches.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 When a verifier fix changes a reference value, the re-review of the verifier's pull request #M also re-checks the implementation #N against it (orchestrator.md §6 and reviewer.md, round 2)
- [ ] #2 verifier.md has a fix-round section: how the verifier reads the verdict on #M, names its fix commits and reports
- [ ] #3 The take-task skill starts the verifier for a numerics task, names #M to the reviewer and merges #M first
- [ ] #4 workflow.md's Git section describes both rulesets on main: 'main: light safety net' (admins bypass it, so board commits go straight to main) and 'main: no force push or deletion' (no bypass, FS-014)
- [ ] #5 orchestrator.md's 'Preparation work' gives both forms of the scaffold's dead_code expectation: the plain #[expect(dead_code, reason = ...)] for a private item that nothing uses, and #[cfg_attr(not(test), expect(dead_code, reason = ...))] only for one that a unit test uses (FS-109's scaffold, #23)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-13 · Opus 5.5 (orchestrator) · Added criterion 4 from FS-014: the owner added a second ruleset on main without bypass, so workflow.md's Git section, which says only the deny rules stop force pushes, is out of date.

2026-12-22 · Opus 5.5 (orchestrator) · From FS-104's escalation (#13): implementer.md does not say whether a higher tier that takes over a branch rewrites the pull-request body (Plan, Handoff) or only adds a round comment. The tier-A implementer updated the body. Say which in 'Fix rounds'.

2026-12-24 · Opus 5.5 (orchestrator) · From FS-109's scaffold (#23): orchestrator.md's 'Preparation work' prescribes `#[cfg_attr(not(test), expect(dead_code, reason = ...))]` for every private item that nothing calls yet. That form is right only for an item that a unit test uses. For an item that nothing uses in either build, clippy --all-targets also compiles the test build, where the item is dead and the expectation is absent, so `-D warnings` fails; FS-109 used the plain `#[expect(dead_code, reason = ...)]`. Give both forms and when each applies.

2026-12-25 · Opus 5.5 (orchestrator) · Owner decision of 2026-12-25: the orchestrator may delete an agent worktree's target/ folder, without asking, once that agent has finished and its commits are pushed; never source files, never a running agent's folder (the disk filled up on 2026-12-24 with seven worktrees of 3 to 4.5 GB each). CLAUDE.md's 'Ask the owner before … deleting anything except merged task branches' and orchestrator.md should say so.
<!-- SECTION:NOTES:END -->
