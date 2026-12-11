---
id: FS-002
title: Process kit
status: To Do
assignee: []
created_date: '2026-12-11T20:00:17Z'
labels:
  - tier-a
  - lane-process
milestone: m-0
dependencies:
  - FS-001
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
