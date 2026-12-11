---
id: FS-007
title: 'Plugins: Superpowers, Backlog.md and pr-review-toolkit'
status: Done
assignee: []
created_date: '2026-12-11T20:00:21Z'
updated_date: '2026-12-11T20:42:05Z'
labels:
  - tier-a
  - lane-process
milestone: m-0
dependencies:
  - FS-001
ordinal: 7000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Try Superpowers, Backlog.md and pr-review-toolkit in a scratch folder, then enable them in the committed .claude/settings.json. Configure Backlog.md (labels, statuses, milestones, definition-of-done defaults) and write in CLAUDE.md how they fit together.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A toy task goes board -> subagent -> review -> merge
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-11 · Opus 5.5 · Tried in a scratch folder: Backlog.md 1.57.4 (init, statuses, labels, DoD defaults, milestones, dependencies, notes, hand-made IDs) and both plugins (installed at project scope from claude-plugins-official; a headless session loaded 15 Superpowers skills, 6 pr-review-toolkit agents and the Superpowers SessionStart hook). Enabled in .claude/settings.json; Backlog.md configured in backlog/; CLAUDE.md says how they fit together.
Remaining: the done-when check (toy task board -> subagent -> review -> merge). Plugins load only when a session starts, so it runs at the start of the next session.

2026-12-11 · Opus 5.5 · Second session: the plugins had not loaded. The trial installed both at project scope for its scratch folder, and a project-scope install is tied to that folder's path (~/.claude/plugins/installed_plugins.json, projectPath); this repo only enabled them. In VS Code this fails silently; `claude plugin list` shows it. Fix, approved by the owner: `claude plugin install superpowers@claude-plugins-official --scope project` and the same for pr-review-toolkit, run in the repo. A headless check then loaded 15 Superpowers skills, the SessionStart hook, 6 pr-review-toolkit agents and its review-pr skill. For FS-002: put this step in dev-setup.md and let `cargo xtask doctor` check the install records.

2026-12-11 · Opus 5.5 · Done-when met: FS-009 went board -> Sonnet implementer in a worktree -> PR #1 -> review (pr-review-toolkit code-reviewer, pr-test-analyzer, comment-analyzer; /code-review) -> one fix round -> squash-merge -> Done. Lessons for FS-002:
1. Worktrees: the Agent tool's isolation: worktree created the worktree from main at the claim commit (the docs: from the default branch, not the session HEAD), so push the claim before dispatching. The harness names the branch worktree-agent-<id>; the implementer creates task/FS-NNN-slug from it. After the merge, remove the worktree and delete both local branches and the remote task branch. gh pr merge --delete-branch fails on a branch checked out in a worktree.
2. Subagents can start subagents (three levels by default), so a reviewer agent can run the pr-review-toolkit agents itself. review-pr assumes a local diff, so give the agents the PR number. code-reviewer is pinned to Opus; the others inherit the session model (override with model). /code-review at low effort returned nothing: use medium and quote its result.
3. Review was worth it: the toolkit found a real acceptance-criterion failure (non-Unicode arguments panicked) that the implementer's tests missed. The Opus code-reviewer proved it by running the binary. The reviewer protocol should test claims such as 'any input' empirically.
4. Every agent uses the owner's GitHub account, and GitHub refuses --approve and --request-changes on your own pull request. Verdicts are --comment reviews that start 'Review verdict: approve' or 'Review verdict: changes requested'.
5. Definition of Done: the implementer ticked items that do not apply, and all three reviewers read the ticks as 'done'. FS-002 must define a convention.
6. Windows: a Python text-mode write produced CRLF and failed fmt. Use the Edit and Write tools.
7. Task file: the plan, the notes and the Review status are edited on the branch and arrive with the merge; Done is set on main afterwards. Rule: while a task branch is open, its task file changes only on that branch.
8. cargo xtask check prints long output, which costs agent context. Consider a quiet mode.
9. Cost and time: implementer about 1.5 min per round (Sonnet); code-reviewer 6.5 min (Opus, 31 tool calls); the other analysers about 30 s each (Sonnet).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Done. The plugins are enabled in .claude/settings.json and installed at project scope for the repo; Backlog.md is configured; CLAUDE.md says how they fit together. Done-when met with toy task FS-009 (PR #1, de64925). The lessons are in the notes.
<!-- SECTION:FINAL_SUMMARY:END -->
