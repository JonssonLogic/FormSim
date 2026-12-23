---
id: FS-011
title: >-
  Test the output that cargo xtask check prints, and show a failing step's exit
  status
status: To Do
assignee: []
created_date: '2026-12-12T06:42:33Z'
updated_date: '2026-12-23T22:52:26Z'
labels:
  - tier-b
  - lane-process
dependencies: []
ordinal: 11000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from the review of FS-010 (#4), with FS-013 merged in (the owner's decision of 2026-12-23: both change the same lines). `run` in `xtask/src/check.rs` prints the `== xtask check: <step> ==` headers, the `-- <step>: ok/FAILED` lines and the summary, and none of that has an automated test. A step that fails without printing anything shows only `-- <step>: FAILED`, with no sign of why.

Move the loop of `run` into a function that takes the steps, the mode, a function that builds each step's command, and the writers for xtask's own output. Test it with fake steps that pass, fail and cannot start, in both modes. Add the step's exit status to the FAILED line.

**Requirements:** none (the development process).

**Owned paths:** `xtask/src/check.rs`.

**Contracts:** none. People and agents read the output of `cargo xtask check`; no program parses it.

**Theory:** none.

**Interface:** the scaffold, shared with FS-012 and merged before this task is Ready (names as merged):

```rust
/// Runs `steps` in order, every one even after a failure, and writes xtask's own lines to
/// `out` and `err`. `command` builds each step's process.
fn run_steps(
    steps: &[Step],
    mode: Mode,
    command: impl Fn(&Step) -> Command,
    out: &mut impl Write,
    err: &mut impl Write,
) -> Result;
```

`run` becomes `parse_args`, then `run_steps` with `STEPS`, a function that builds `cargo` with the step's arguments and environment, standard output and standard error. `Outcome` gains the step's exit status, `None` when the step could not start.

**The output** stays as it is, except for the exit status:

- **Stream mode:** before each step, `\n== xtask check: <step> ==\n` on `out`. The step's own output goes straight to the terminal. A step that could not start writes `could not start <program>: <error>` on `err`.
- **Quiet mode:** a failing step's captured output on `out`: its standard output, then its standard error. `could not start …` goes on `out` too, and nothing on `err`.
- **After each step, on `out`:** `-- <step>: ok (<t> s)`, or `-- <step>: FAILED (<t> s, <status>); <fix>`. `<status>` is the step's `std::process::ExitStatus` as its `Display` writes it: `exit code: 3` on Windows; `exit status: 3` or `signal: 9 (SIGKILL)` on Unix. A step that could not start has no status: `-- <step>: FAILED (<t> s); <fix>`.
- **At the end:** stream mode writes an empty line. If every step passed, `xtask check: all <n> steps passed` follows and the result is `Ok(())`. Otherwise there is no summary line, and the result is `Err("xtask check failed in: <steps>")`, with the failed steps in order, separated by `, `.

**Pitfalls:**

- In stream mode the child writes to the terminal directly, past `out`. Flush `out` and `err` before each step starts, or a header can appear after the step's output.
- The timings vary, so the tests compare the lines with the seconds masked.
- `ExitStatus`'s text differs between Windows and Unix, and CI runs on Windows only. The tests take the expected text from the `ExitStatus` that running the fake step gives, not from a fixed string.
- In `cmd /C` scripts, use the form of workflow.md's Windows notes: `>&2 echo err-text& echo out-text& exit 1`, not `echo err-text 1>&2& …`.

**Out of scope:** log files for steps that hang (FS-012, which builds on `run_steps`).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 run_steps in stream mode, with fake steps that pass, fail with exit code 3 and cannot start: out holds exactly the headers, the -- lines and the final empty line, with the seconds masked; err holds could not start <program>: <error> for the step that could not start; the result is the error that names the failed steps
- [ ] #2 run_steps in quiet mode, with the same fake steps: a passing step writes only its -- <step>: ok (<t> s) line, even when it printed output; a failing step writes its standard output, then its standard error, then its FAILED line; the reason a step could not start goes on out; err stays empty
- [ ] #3 When every step passes, run_steps writes xtask check: all <n> steps passed last and returns Ok(()), in both modes
- [ ] #4 The FAILED line of a step that ran gives its exit status, -- <step>: FAILED (<t> s, <status>); <fix>, with <status> the step's ExitStatus as Display writes it, in both modes (FS-013); a step that could not start keeps -- <step>: FAILED (<t> s); <fix>
- [ ] #5 Every step runs after a failure, in the given order, and the error names the failed steps in that order: xtask check failed in: <a>, <b>
- [ ] #6 run calls run_steps, so cargo xtask check and cargo xtask check -q print what they printed before, apart from the exit status; the pull request shows the output of both on a run with a failing step (for example a file left unformatted on purpose)
- [ ] #7 The test quiet_step_that_fails_shows_stdout_then_stderr uses the form of workflow.md's Windows notes (>&2 echo err-text& echo out-text& exit 1); FS-010's other tests pass unchanged
- [ ] #8 cargo xtask check passes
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
2026-12-12 · Opus 5.5 (orchestrator) · Added from the review of #5: `xtask/src/check.rs:273` (test `quiet_step_that_fails_shows_stdout_then_stderr`) still uses `echo err-text 1>&2& …`, the form the Windows note in workflow.md warns against. It passes only because the test searches with `find`, and agents copy existing tests. Rewrite it in the note's form (`>&2 echo err-text& echo out-text& exit 1`) while this task changes the output tests.

2026-12-23 · Opus 5.5 (orchestrator) · Detailed, with FS-013 merged in (the owner's decision of 2026-12-23). Ready once the scaffold it shares with FS-012 is merged.
<!-- SECTION:NOTES:END -->
