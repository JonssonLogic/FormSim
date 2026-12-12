---
id: FS-012
title: 'cargo xtask check --quiet: output of a step that hangs or is interrupted'
status: To Do
assignee: []
created_date: '2026-12-12T06:42:33Z'
updated_date: '2026-12-12T23:16:30Z'
labels:
  - lane-process
  - tier-c
dependencies: []
ordinal: 12000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from the review of FS-010 (#4). In quiet mode a step's output is captured until the step ends, so a step that hangs, or a run stopped with Ctrl+C, shows nothing of it. An agent whose Bash tool stops the run after 10 minutes sees no sign of which test hung.

**Owner decision (2026-12-13):** quiet mode also writes each step's output to files under `target/` as it arrives, and workflow.md tells agents to read them after a timeout or an interruption. Rejected: accepting it as is (each hang costs a second 10-minute run without `-q`), and a timeout per step (any limit is a guess as the test suites grow).

A simple way: give the step's process files as its standard output and standard error, so that the operating system writes them as the output arrives, and read them back when the step ends. Needs a scaffold before it is Ready; after FS-005.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In quiet mode, each step's standard output and standard error are written to files under target/ while the step runs, at fixed paths that workflow.md names
- [ ] #2 When a step hangs and the run is stopped, or the run is interrupted with Ctrl+C, the files hold the step's output up to that moment
- [ ] #3 What quiet mode prints for passing and failing steps is unchanged: FS-010's tests still pass
- [ ] #4 workflow.md tells agents where to read a step's output after a timeout or an interruption
<!-- AC:END -->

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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-13 · Opus 5.5 (orchestrator) · Owner decision: log files written as the output arrives (see the description). Tier C; needs a scaffold.
<!-- SECTION:NOTES:END -->
