---
id: FS-014
title: >-
  Stop force pushes outside Claude Code: pre-push hook or a ruleset that binds
  admins
status: To Do
assignee: []
created_date: '2026-12-12T06:42:35Z'
labels:
  - lane-process
  - needs-owner
dependencies: []
ordinal: 14000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from the review of FS-002 (#2). Every agent uses the owner's GitHub account, which bypasses the ruleset on main, so today only the deny rules in .claude/settings.json stop a force push, and only for the spellings they list (not `git push -uf`, not `git -C <dir> push +<ref>`). Options: (a) a pre-push hook, installed by `cargo xtask setup`, that rejects a ref update whose remote commit is not an ancestor of the local one and allows deletions of task branches; (b) split the ruleset so that "no force push, no deletion" binds admins too (a repository-settings change for the owner). Both can be done.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Public items documented; the theory chapter updated if a formula changed
- [ ] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [ ] #6 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
- [ ] #7 Student-facing errors are dialogs with cause and fix; UI strings are in the string table
<!-- DOD:END -->
