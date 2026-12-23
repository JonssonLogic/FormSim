---
id: FS-012
title: 'cargo xtask check --quiet: output of a step that hangs or is interrupted'
status: To Do
assignee: []
created_date: '2026-12-12T06:42:33Z'
updated_date: '2026-12-23T22:52:35Z'
labels:
  - lane-process
  - tier-c
dependencies:
  - FS-011
ordinal: 12000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from the review of FS-010 (#4). In quiet mode a step's output is captured until the step ends, so a step that hangs, or a run stopped with Ctrl+C, shows nothing of it. An agent whose Bash tool stops the run after 10 minutes sees no sign of which test hung.

**Owner decision (2026-12-13):** quiet mode also writes each step's output to files under `target/` as it arrives, and the process documents tell agents to read them after a timeout or an interruption. Rejected: accepting it as is (each hang costs a second 10-minute run without `-q`), and a timeout per step (any limit is a guess as the test suites grow).

**How:** in quiet mode, give the step's process two files as its standard output and standard error, so that the operating system writes them as the output arrives. Read them back when the step ends; what quiet mode prints does not change. This comes after FS-011, which moves the loop into `run_steps`. The two tasks share `xtask/src/check.rs` and one scaffold.

**Requirements:** none (the development process).

**Owned paths:**

- `xtask/src/check.rs`;
- in `docs/process/implementer.md`, the paragraph on `cargo xtask check -q`. That is where agents read about quiet mode; workflow.md, which the owner's decision names, has no such paragraph.

**Contracts:** none.

**Theory:** none.

**The files:** `target/xtask-check/<step>-stdout.txt` and `target/xtask-check/<step>-stderr.txt`, in the workspace root (`util::workspace_root()`):

- The paths are the same whatever `CARGO_TARGET_DIR` says, so each worktree has its own files.
- The folder is created when it is missing.
- Each file is created empty when its step starts, so after a run the files hold that run's output.
- Stream mode writes no files: there the output already reaches the terminal as it arrives.

**Interface:** the scaffold, merged before this task is Ready (names as merged).

**Pitfalls:**

- Read the files back only after the child has exited. Decode them as before (`joined_output`), so the printed output stays the same byte for byte.
- A file that cannot be created fails the step with the reason, like a program that cannot start; the run goes on with the next step.
- The folder is a parameter, so tests can use folders of their own, not `target/xtask-check`. `cargo xtask check -q` runs xtask's tests in its test step, while it writes that step's output to `target/xtask-check/test-stdout.txt`. A test that wrote there would overwrite it, and the tests run in parallel.
- The test of a hanging step must not hang. The fake step waits, with a time limit, for a signal from the test, such as a file that the test creates. The test reads the step's output from its file while the step still runs.

**Out of scope:** a time limit per step (rejected above); stream mode.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In quiet mode, each step's standard output and standard error go to target/xtask-check/<step>-stdout.txt and <step>-stderr.txt in the workspace root while the step runs, so after a hang or Ctrl+C they hold its output up to that moment: a test reads a step's first line from its file while the step is still running
- [ ] #2 The folder is created when missing, and each file is created empty when its step starts; a file that cannot be created fails that step with the reason, and the later steps still run
- [ ] #3 What quiet mode prints for passing and failing steps is unchanged, byte for byte: FS-010's and FS-011's tests still pass; stream mode writes no files
- [ ] #4 implementer.md's paragraph on cargo xtask check -q tells agents to read target/xtask-check/<step>-stdout.txt and <step>-stderr.txt after a timeout or an interruption
- [ ] #5 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Public items documented; the theory chapter updated if a formula changed
- [ ] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-13 · Opus 5.5 (orchestrator) · Owner decision: log files written as the output arrives (see the description). Tier C; needs a scaffold.

2026-12-23 · Opus 5.5 (orchestrator) · Detailed: the files' paths, the folder as a parameter for the tests, and implementer.md as the place for the note. After FS-011 (new dependency); Ready once the shared scaffold is merged.
<!-- SECTION:NOTES:END -->
