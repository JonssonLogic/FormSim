---
id: FS-007
title: 'Plugins: Superpowers, Backlog.md and pr-review-toolkit'
status: In Progress
assignee: []
created_date: '2026-12-11T20:00:21Z'
updated_date: '2026-12-11T20:23:21Z'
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
- [ ] #1 A toy task goes board -> subagent -> review -> merge
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-11 · Opus 5.5 · Tried in a scratch folder: Backlog.md 1.57.4 (init, statuses, labels, DoD defaults, milestones, dependencies, notes, hand-made IDs) and both plugins (installed at project scope from claude-plugins-official; a headless session loaded 15 Superpowers skills, 6 pr-review-toolkit agents and the Superpowers SessionStart hook). Enabled in .claude/settings.json; Backlog.md configured in backlog/; CLAUDE.md says how they fit together.
Remaining: the done-when check (toy task board -> subagent -> review -> merge). Plugins load only when a session starts, so it runs at the start of the next session.

2026-12-11 · Opus 5.5 · Second session: the plugins had not loaded. The trial installed both at project scope for its scratch folder, and a project-scope install is tied to that folder's path (~/.claude/plugins/installed_plugins.json, projectPath); this repo only enabled them. In VS Code this fails silently; `claude plugin list` shows it. Fix, approved by the owner: `claude plugin install superpowers@claude-plugins-official --scope project` and the same for pr-review-toolkit, run in the repo. A headless check then loaded 15 Superpowers skills, the SessionStart hook, 6 pr-review-toolkit agents and its review-pr skill. For FS-002: put this step in dev-setup.md and let `cargo xtask doctor` check the install records.
<!-- SECTION:NOTES:END -->
