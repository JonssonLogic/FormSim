---
id: FS-014
title: >-
  Stop force pushes outside Claude Code: pre-push hook or a ruleset that binds
  admins
status: Done
assignee: []
created_date: '2026-12-12T06:42:35Z'
updated_date: '2026-12-12T23:16:39Z'
labels:
  - lane-process
dependencies: []
ordinal: 14000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from the review of FS-002 (#2). Every agent uses the owner's GitHub account, which bypasses the ruleset on main, so today only the deny rules in .claude/settings.json stop a force push, and only for the spellings they list (not `git push -uf`, not `git -C <dir> push +<ref>`). Options: (a) a pre-push hook, installed by `cargo xtask setup`, that rejects a ref update whose remote commit is not an ancestor of the local one and allows deletions of task branches; (b) split the ruleset so that "no force push, no deletion" binds admins too (a repository-settings change for the owner). Both can be done.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-13 · Opus 5.5 (orchestrator) · Owner decision: option (b) only. Added the ruleset 'main: no force push or deletion' (id 29386021): deletion and non_fast_forward on the default branch, with no bypass, so GitHub rejects a force push or deletion of main from any account and any spelling. 'main: light safety net' is unchanged, so board commits still go straight to main. Option (a), the pre-push hook, is skipped. workflow.md's Git section is updated in FS-016.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
The owner chose a second ruleset on main without bypass (id 29386021, 'main: no force push or deletion'); no pre-push hook. Task branches stay protected by the deny rules in .claude/settings.json.
<!-- SECTION:FINAL_SUMMARY:END -->
