---
id: FS-002
title: Process kit
status: Review
assignee:
  - '@orchestrator'
created_date: '2026-12-11T20:00:17Z'
updated_date: '2026-12-11T20:57:29Z'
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
- [ ] #1 A Sonnet dry run finishes a toy task using only the docs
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
<!-- SECTION:NOTES:END -->
