---
id: FS-002
title: Process kit
status: Done
assignee:
  - '@orchestrator'
created_date: '2026-12-11T20:00:17Z'
updated_date: '2026-12-12T07:02:26Z'
labels:
  - tier-a
  - lane-process
milestone: m-0
dependencies:
  - FS-001
  - FS-007
ordinal: 2000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
CLAUDE.md (full version, replacing the bootstrap), docs/process/* (workflow; orchestrator, implementer and reviewer protocols; review checklist; templates for tasks, handoffs, pull requests and ADRs), .claude/agents/* (implementer-a/b/c, reviewer, verifier, with model and effort per role), FormSim's own thin skills (take-task, handoff, triage) on top of Superpowers, permissions in .claude/settings.json, STATUS.md generation, GitHub issue and pull-request templates, and branch protection for main (ask the owner first).

Keep docs/process/starting-sessions.md in line with the final skills, commands and agent settings.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A Sonnet dry run finishes a toy task using only the docs
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-11 · Opus 5.5 · Owner decisions (question dialog, 2026-12-11):
1. Routine GitHub work for board tasks needs no question: pushing claim, Done and journal commits to main; pushing task branches; opening pull requests; posting review verdicts; squash-merging after green CI and an approving review. Still ask the owner: contract changes (label contract), ADRs marked needs-owner, repository settings, releases and tags, force pushes, and deleting anything except merged task branches.
2. Branch protection applied: ruleset 'main: light safety net' (id 29320919). It blocks deletion and force pushes of main and requires the check 'cargo xtask check' (GitHub Actions, not strict). Repository admins (the owner's account) may always bypass, so direct pushes to main work; agents never merge with --admin.
3. STATUS.md: `cargo xtask status` regenerates it; the orchestrator commits it with each Done and journal commit. CI does not commit it.
4. Agent models: implementer-a Opus 5.5 at max, implementer-b Sonnet 5.5 at high, implementer-c Haiku 5.5 at high, reviewer Opus 5.5 at xhigh, verifier Opus 5.5 at max; at most 3 implementers in parallel. Agents never use Fable.

2026-12-11 · Opus 5.5 (orchestrator) · Claimed. Branch: task/FS-002-process-kit. Done by the lead session in its own worktree; reviewed through a pull request.

2026-12-11 · Opus 5.5 (orchestrator) · Process kit written (documents, agents, skills, permissions, xtask status, templates) · in review as #2 · next: after the merge, check that the project agents load, then run the dry run (a toy task, implementer-b, using only the documents) and fix whatever it shows · open question: whether the project agents load without a session restart · cargo xtask check; cargo xtask status --check

2026-12-12 · Opus 5.5 (orchestrator) · Owner decisions 2026-12-12: (1) when Claude Code's safety check blocks an agent's verdict or pull-request comment, the agent reports the file and the orchestrator posts it unchanged; (2) the process extensions listed in the journal are confirmed: board commits also for Review, Blocked, Ready, Create and "Waiting for the owner", the verifier starts at the claim, no sprint workflow for now, agents pinned to the 5.5 models, issue labels `enhancement` and `question`. · PR #2 merged as 6fc7ea4 after three review rounds. · Left for FS-002: the dry run (FS-010) and the documentation fixes it shows, together with round 3's small points: step 7.3 returns to step 1's head check; "and do not try another way" in implementer.md; the verifier changes tracked files only under `tools/refcalc/`; no implementation values in a verdict on the verifier's pull request; a re-review of the verifier's pull request fetches its `verify/` branch; delete the ADR branch after its merge. Then file the pre-push hook (or a ruleset that binds admins too) as a follow-up task.

2026-12-12 · Opus 5.5 (orchestrator) · The dry run's fixes merged as #5 after two review rounds: agents run `cargo xtask check -q`; scaffold tests must fail the likeliest wrong implementation (the reviewer tries it in a scratch copy); `/reload-plugins` when agent definitions are stale; the Windows `cmd` traps; the effort-level rule (owner request, 2026-12-12); FS-005's task description joins the M0 documents session; round 3's small points from #2. Follow-ups: FS-015 (process documents) and a note on FS-011 (the echo form in check.rs).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged as 6fc7ea4 (#2) and 0710ee1 (#5). Process kit in place; the Sonnet dry run (FS-010, #3 and #4) finished a toy task using only the documents.
<!-- SECTION:FINAL_SUMMARY:END -->
