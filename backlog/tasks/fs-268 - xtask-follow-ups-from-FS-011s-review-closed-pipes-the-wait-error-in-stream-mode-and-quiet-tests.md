---
id: FS-268
title: >-
  xtask follow-ups from FS-011's review: closed pipes, the wait error in stream
  mode, and quiet tests
status: To Do
assignee: []
created_date: '2026-12-24T22:34:19Z'
updated_date: '2026-12-24T23:18:02Z'
labels:
  - tier-c
  - lane-process
dependencies:
  - FS-012
ordinal: 268000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from the review of FS-011 (#30, merged as 4383d6e).

- `cargo xtask check` no longer panics on a closed pipe, but the help (xtask/src/main.rs, about lines 46 and 56) and the doctor, status, deny-scan and setup commands still print with println! and eprintln!, so a closed pipe makes them panic with exit code 101. Write through a writer and report the error, as run_steps does.
- In stream mode, run_step reports a failed wait or read of a step that did start as "could not start", so its FAILED line says "it did not run". FS-012 handles this for quiet mode in run_logged_step; this task does it for stream mode.
- The stream-mode tests of run_steps let the fake steps' output reach the test log, since the child writes to the terminal directly. Give the fake steps' command null or captured output in those tests, or document why not.

Depends on FS-012, which owns xtask/src/check.rs first. Owned paths, criteria and tests come with the detailing.
<!-- SECTION:DESCRIPTION:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-24 · Opus 5.5 (orchestrator) · From FS-012 (#32, reported with a concern): in quiet mode too, run_logged_step reports a failed child.wait() as "could not wait for <program>: <error>" with no status, so its FAILED line says "it did not run" although the step started. The FAILED line has no form for a step that started but has no exit status. This task defines that line once for both modes (the orchestrator's call, 2026-12-24), and its owned paths include run_logged_step.

2026-12-25 · Opus 5.5 (orchestrator) · From FS-012 (#32, merged as 63fa01f) and its two review rounds. The description's second bullet is out of date: FS-012 did not handle the failed wait in quiet mode either, so this task defines one FAILED line for a step that started but has no exit status, in both modes, and in quiet mode that line points to the step's log files. The doc bullet of that case in xtask/src/check.rs (about lines 106 to 110) says the step "did start" but ends "with no fix of its own, as nothing ran": fix it with the line. Also: (a) move FS-010's quiet-mode tests to run_logged_step and remove run_step's quiet arm, which nothing else uses now; (b) the help line for check -q in xtask/src/main.rs does not mention the log files; (c) two quiet runs in one worktree empty each other's log files: document it in the help and in implementer.md, or give each run its own folder.
<!-- SECTION:NOTES:END -->
