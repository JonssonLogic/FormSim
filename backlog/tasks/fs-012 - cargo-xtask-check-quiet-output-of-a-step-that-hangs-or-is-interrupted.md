---
id: FS-012
title: 'cargo xtask check --quiet: output of a step that hangs or is interrupted'
status: To Do
assignee: []
created_date: '2026-12-12T06:42:33Z'
labels:
  - lane-process
  - needs-owner
dependencies: []
ordinal: 12000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from the review of FS-010 (#4). In quiet mode a step's output is captured until the step ends, so a step that hangs, or a run stopped with Ctrl+C, shows nothing of it. The owner chooses: accept it (quiet is for agents, which can rerun without `-q`), add a timeout, or write the captured output to a file as it arrives.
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
