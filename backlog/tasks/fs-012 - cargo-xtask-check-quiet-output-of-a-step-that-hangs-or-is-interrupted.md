---
id: FS-012
title: 'cargo xtask check --quiet: output of a step that hangs or is interrupted'
status: Done
assignee:
  - '@implementer-c'
created_date: '2026-12-12T06:42:33Z'
updated_date: '2026-12-24T23:18:02Z'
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

**Interface:** the merged scaffold (#24, merged as 2216b65), shared with FS-011. Its 9 tests marked `#[ignore = "FS-012"]` are this task's acceptance tests.

```rust
/// FS-012's quiet runner: runs `command` with its standard output and standard error going
/// straight to `<logs>/<step>-stdout.txt` and `<logs>/<step>-stderr.txt`. Its doc comment gives
/// the four steps and the three failures (could not create, could not start, could not read).
fn run_logged_step(command: &mut Command, logs: &Path, step: &str) -> Outcome;

/// `target/xtask-check` in the workspace root (implemented in the scaffold).
fn log_folder() -> PathBuf;
```

`run_steps` (FS-011) already takes the folder as `logs: &Path` and passes it on. `run_step` keeps its signature and its capture through pipes, which FS-010's tests use.

**Pitfalls:**

- Read the files back only after the child has exited, as bytes. Decode them as before (`joined_output`), so the printed output stays the same byte for byte, and output that is not UTF-8 is printed lossily instead of failing the step (`fs::read_to_string` would fail it).
- A file that cannot be created fails the step with the reason, like a program that cannot start, and its FAILED line says that it did not run (FS-011, the owner's decision of 2026-12-24); the run goes on with the next step.
- A file that cannot be read back fails the step with `could not read <path>: <error>`, even when the step exited with 0. The step ran, so its FAILED line gives its exit status and its fix. Never read such a file as empty: that would report the step as passed.
- The folder is a parameter, so tests can use folders of their own, not `target/xtask-check`. `cargo xtask check -q` runs xtask's tests in its test step, while it writes that step's output to `target/xtask-check/test-stdout.txt`. A test that wrote there would overwrite it, and the tests run in parallel.
- The test of a hanging step must not hang. The fake step waits, with a time limit, for a signal from the test, such as a file that the test creates. The test reads the step's output from its file while the step still runs.

**Out of scope:** a time limit per step (rejected above); stream mode.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In quiet mode, each step's standard output and standard error go to target/xtask-check/<step>-stdout.txt and <step>-stderr.txt in the workspace root while the step runs, so after a hang or Ctrl+C they hold its output up to that moment: a test reads a step's first line from its file while the step is still running
- [x] #2 The folder is created when missing, and each file is created empty when its step starts; a file that cannot be created fails that step with the reason, and the later steps still run
- [x] #3 What quiet mode prints for passing and failing steps is unchanged, byte for byte: FS-010's and FS-011's tests still pass; stream mode writes no files
- [x] #4 implementer.md's paragraph on cargo xtask check -q tells agents to read target/xtask-check/<step>-stdout.txt and <step>-stderr.txt after a timeout or an interruption, that the step that hung is the one after the last -- line, and that the files of the steps that did not run may still hold an earlier run's output
- [x] #5 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance tests pass, with the evidence in the pull request
- [x] #2 cargo xtask check is green
- [x] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [x] #4 Public items documented; the theory chapter updated if a formula changed
- [x] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-13 · Opus 5.5 (orchestrator) · Owner decision: log files written as the output arrives (see the description). Tier C; needs a scaffold.

2026-12-23 · Opus 5.5 (orchestrator) · Detailed: the files' paths, the folder as a parameter for the tests, and implementer.md as the place for the note. After FS-011 (new dependency); Ready once the shared scaffold is merged.

2026-12-24 · Opus 5.5 (orchestrator) · From the scaffold's round-1 review (#24): the files are read back as bytes, a file that cannot be read back fails the step, a step whose log file cannot be created gets the FAILED line of a step that did not run (the owner's decision, FS-011), and criterion 4 names the step that hung and the stale files. Possible follow-up after this task: point FS-010's quiet tests at run_logged_step and remove run_step's quiet arm, which then serves only those tests.

2026-12-24 · Opus 5.5 (orchestrator) · Scaffold merged as 2216b65 (#24), with FS-011's. Ready once FS-011 is Done.

2026-12-24 · Opus 5.5 (orchestrator) · From FS-011 (#30, merged as 4383d6e) and its review: run_steps ignores logs for now (`let _ = logs;`); replace that and call run_logged_step in quiet mode inside run_steps, at the spot its doc comment names. run_step reports a failed wait or read as "could not start", which now ends the FAILED line with "it did not run"; run_logged_step should report a failed wait itself, with the step's own failure line, since the step did start.

2026-12-24 · Opus 5.5 (orchestrator) · Claimed. Branch: task/FS-012-quiet-logs. Agent: implementer-c.

2026-12-24 · Haiku 5.5 (implementer-c) · `run_logged_step` in xtask/src/check.rs writes the two log files per step, `run_steps` calls it in quiet mode, and the nine FS-012 tests are unignored · all 9 FS-012 tests pass, the 66 xtask tests pass, cargo xtask check green; `implementer.md` step 5 documents the files · follow-ups: (a) FS-010's quiet tests can call `run_logged_step` and `run_step`'s quiet arm can then go (the orchestrator's note of 2026-12-24; FS-268 already covers the closed-pipe and quiet-test cleanup); (b) the failed-`wait` case: see open questions · open question: `run_logged_step` reports a failed `child.wait()` as `could not wait for <program>: <error>` with no status, so its FAILED line says "it did not run". The orchestrator's note of 2026-12-24 asked for the step's own failure line there, but the FAILED line format has no form without a status. Decide whether to keep this, or add a status-less FAILED line (a new format, which the scaffold's docs do not define) · commands: `cargo test -p xtask`, `cargo xtask check -q`, and to see the files after a run: `ls target/xtask-check`
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged as 63fa01f (#32). Quiet mode writes each step's output to target/xtask-check/<step>-stdout.txt and -stderr.txt as it arrives, and implementer.md tells agents to read them after a timeout, after two review rounds.
<!-- SECTION:FINAL_SUMMARY:END -->
