---
id: FS-015
title: 'Process documents: follow-ups from the review of the dry-run fixes'
status: Review
assignee:
  - '@orchestrator'
created_date: '2026-12-12T07:02:17Z'
updated_date: '2026-12-12T11:56:45Z'
labels:
  - lane-process
dependencies: []
ordinal: 15000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-ups from the review of the FS-002 dry-run fixes (#5, round 1 verdict). Process documents only; the orchestrator writes them as preparation work in a session at max effort, through a pull request and a reviewer.

1. **The verifier's pull request:** step 2 of `reviewer.md` fetches only `task/FS-NNN-slug`, but step 4 runs the verifier's script from `verify/FS-NNN-slug`. Fetch both. Both verdicts are written to `target/FS-NNN-review-R.md`; give the verdict on #M its own file name. `orchestrator.md` has no re-review prompt for #M; add one.
2. **The likeliest wrong implementation:** the rule covers only scaffolds. Apply it to the tests implementers write themselves (implementer.md step 4, and the checklist item "Tests are independent…").
3. **`take-task`:** after a merge conflict ("resume the implementer") and after a blocked comment ("the orchestrator posts it"), nobody is there to act in a `/take-task` session. Say what the session does instead: do it itself, or tell the owner.
4. **Commit messages:** the rule in `workflow.md` (lines 181-183 at 0710ee1) lacks the checklist's exception "merge commits from origin/main excepted".
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 reviewer.md fetches the verifier's verify/ branch, the verdict on #M has its own file name, and orchestrator.md has a re-review prompt for #M
- [ ] #2 implementer.md step 4 and the review checklist apply the likeliest-wrong-implementation rule to the implementers' own tests
- [ ] #3 The take-task skill says what a /take-task session does after a merge conflict and after a blocked comment
- [ ] #4 workflow.md's commit-message rule names the exception for merge commits from origin/main, as the checklist does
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
2026-12-12 · Opus 5.5 (orchestrator) · Pull request #8: the four process fixes (reviewer.md verifier branch and verdict file, orchestrator.md re-review prompt for #M, implementer.md and checklist own-test rule, take-task step 8, workflow.md merge-commit exception). Waits for the reviewer.
<!-- SECTION:NOTES:END -->
