---
id: FS-015
title: 'Process documents: follow-ups from the review of the dry-run fixes'
status: Done
assignee:
  - '@orchestrator'
created_date: '2026-12-12T07:02:17Z'
updated_date: '2026-12-12T12:57:26Z'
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
- [x] #1 reviewer.md fetches the verifier's verify/ branch, the verdict on #M has its own file name, and orchestrator.md has a re-review prompt for #M
- [x] #2 implementer.md step 4 and the review checklist apply the likeliest-wrong-implementation rule to the implementers' own tests
- [x] #3 The take-task skill says what a /take-task session does after a merge conflict and after a blocked comment
- [x] #4 workflow.md's commit-message rule names the exception for merge commits from origin/main, as the checklist does
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance tests pass, with the evidence in the pull request
- [x] #2 cargo xtask check is green
- [x] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [x] #4 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-12 · Opus 5.5 (orchestrator) · Pull request #8: the four process fixes (reviewer.md verifier branch and verdict file, orchestrator.md re-review prompt for #M, implementer.md and checklist own-test rule, take-task step 8, workflow.md merge-commit exception). Waits for the reviewer.

2026-12-12 · Opus 5.5 (orchestrator) · Review round 1 (changes requested: the verdict on #M named the task branch's head; 7 Should fix) fixed in 874e863, with two one-sentence follow-ups taken in (how the reviewer checks the implementer's own tests; the reviewer agent's summary); round 2 approve · Merged as 6c17c47 (#8) · The other three follow-ups are FS-016 · none · git show 6c17c47 --stat
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged as 6c17c47 (#8). The reviewer fetches and runs the verifier's branch and gives the verdict on #M its own file and head, the own-test rule covers implementers' tests, take-task says what the session does where a protocol names another role, and workflow.md names the merge-commit exception. Follow-ups: FS-016.
<!-- SECTION:FINAL_SUMMARY:END -->
