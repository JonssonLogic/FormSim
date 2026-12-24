---
id: FS-011
title: >-
  Test the output that cargo xtask check prints, and show a failing step's exit
  status
status: Done
assignee:
  - '@implementer-b'
created_date: '2026-12-12T06:42:33Z'
updated_date: '2026-12-24T22:34:25Z'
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

**Owned paths:** `xtask/src/check.rs`; in `xtask/src/main.rs`, the line that prints `run`'s error.

**Contracts:** none. People and agents read the output of `cargo xtask check`; no program parses it.

**Theory:** none.

**Interface:** the merged scaffold (#24, merged as 2216b65), shared with FS-012. Its doc comments settle the output line by line, and its 9 tests marked `#[ignore = "FS-011"]` are this task's acceptance tests. The handoff in #24 lists the rest: fill in `run_steps` and `step_command`, make `run` call `run_steps`, rewrite `quiet_step_that_fails_shows_stdout_then_stderr` (criterion 7), and change `main.rs`'s `eprintln!`.

```rust
/// Runs `steps` in order, every one even after a failure, and writes xtask's own lines to
/// `out` and `err`. `command` builds each step's process. `logs` is FS-012's folder for the
/// quiet mode's log files; FS-011 does not use it.
fn run_steps(
    steps: &[Step],
    mode: Mode,
    command: impl Fn(&Step) -> Command,
    logs: &Path,
    out: &mut impl Write,
    err: &mut impl Write,
) -> Result;
```

`run` becomes `parse_args`, then `run_steps(STEPS, mode, step_command, &log_folder(), &mut io::stdout(), &mut io::stderr())`. `step_command` builds `cargo` with the step's arguments and environment, standard output and standard error; `log_folder` is the scaffold's, already implemented. `Outcome` gains the step's exit status, `None` when the step could not start.

**The output** stays as it is, except for the exit status and the line of a step that did not run:

- **Stream mode:** before each step, `\n== xtask check: <step> ==\n` on `out`. The step's own output goes straight to the terminal. A step that could not start writes `could not start <program>: <error>` on `err`.
- **Quiet mode:** a failing step's captured output on `out`: its standard output, then its standard error. `could not start …` goes on `out` too, and nothing on `err`.
- **After each step, on `out`:** `-- <step>: ok (<t> s)`, or `-- <step>: FAILED (<t> s, <status>); <fix>`. `<status>` is the step's `std::process::ExitStatus` as its `Display` writes it: `exit code: 3` on Windows; `exit status: 3` or `signal: 9 (SIGKILL)` on Unix. A step that could not start has no status, and its line gives no fix of its own, since nothing ran: `-- <step>: FAILED (<t> s); it did not run: see the reason above` (the owner's decision of 2026-12-24).
- **At the end:** stream mode writes an empty line. If every step passed, `xtask check: all <n> steps passed` follows and the result is `Ok(())`. Otherwise there is no summary line, and the result is `Err("xtask check failed in: <steps>")`, with the failed steps in order, separated by `, `.

**Pitfalls:**

- In stream mode the child writes to the terminal directly, past `out`. Flush `out` and `err` before each step starts, or a header can appear after the step's output.
- The timings vary, so the tests compare the lines with the seconds masked.
- `ExitStatus`'s text differs between Windows and Unix, and CI runs on Windows only. The tests take the expected text from the `ExitStatus` that running the fake step gives, not from a fixed string. One fake step crashes (`exit -1073741819` on Windows, which `Display` writes as `exit code: 0xc0000005`), so that a status written by hand from `code()` fails.
- In `cmd /C` scripts, use the form of workflow.md's Windows notes: `>&2 echo err-text& echo out-text& exit 1`, not `echo err-text 1>&2& …`.
- `main` prints `run`'s error with `let _ = writeln!(io::stderr(), …)`, not `eprintln!`, which panics when standard error is a closed pipe; the exit code stays 1.

**Out of scope:** log files for steps that hang (FS-012, which builds on `run_steps`).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 run_steps in stream mode, with fake steps that pass, fail with exit code 3 and cannot start: out holds exactly the headers, the -- lines and the final empty line, with the seconds masked; err holds could not start <program>: <error> for the step that could not start; the result is the error that names the failed steps
- [x] #2 run_steps in quiet mode, with the same fake steps: a passing step writes only its -- <step>: ok (<t> s) line, even when it printed output; a failing step writes its standard output, then its standard error, then its FAILED line; the reason a step could not start goes on out; err stays empty
- [x] #3 When every step passes, run_steps writes xtask check: all <n> steps passed last and returns Ok(()), in both modes
- [x] #4 The FAILED line of a step that ran gives its exit status, -- <step>: FAILED (<t> s, <status>); <fix>, with <status> the step's ExitStatus as Display writes it, in both modes (FS-013); a step that could not start gives -- <step>: FAILED (<t> s); it did not run: see the reason above, in both modes (the owner's decision of 2026-12-24)
- [x] #5 Every step runs after a failure, in the given order, and the error names the failed steps in that order: xtask check failed in: <a>, <b>
- [x] #6 run calls run_steps, so cargo xtask check and cargo xtask check -q print what they printed before, apart from the exit status and the line of a step that did not run; the pull request shows the output of both on a run with a failing step (for example a file left unformatted on purpose)
- [x] #7 The test quiet_step_that_fails_shows_stdout_then_stderr uses the form of workflow.md's Windows notes (>&2 echo err-text& echo out-text& exit 1); FS-010's other tests pass unchanged
- [x] #8 cargo xtask check passes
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
2026-12-12 · Opus 5.5 (orchestrator) · Added from the review of #5: `xtask/src/check.rs:273` (test `quiet_step_that_fails_shows_stdout_then_stderr`) still uses `echo err-text 1>&2& …`, the form the Windows note in workflow.md warns against. It passes only because the test searches with `find`, and agents copy existing tests. Rewrite it in the note's form (`>&2 echo err-text& echo out-text& exit 1`) while this task changes the output tests.

2026-12-23 · Opus 5.5 (orchestrator) · Detailed, with FS-013 merged in (the owner's decision of 2026-12-23). Ready once the scaffold it shares with FS-012 is merged.

2026-12-24 · Opus 5.5 (orchestrator) · From the scaffold's round-1 review (#24): run_steps takes the log folder, logs: &Path, after command (the Interface block shows it), a crashing fake step tells ExitStatus's Display from a status written by hand, and main prints run's error without eprintln!. The owner decided on 2026-12-24 that a step that did not run ends its FAILED line with 'it did not run: see the reason above', not with the step's fix; the scaffold's fix round settles it with its tests.

2026-12-24 · Opus 5.5 (orchestrator) · Scaffold merged as 2216b65 (#24), shared with FS-012, approved in round 3. Round 1 added a crashing fake step, the write-error and read-back tests, and a guard that ends the hang test's helper.

2026-12-24 · Opus 5.5 (orchestrator) · Claimed. Branch: task/FS-011-check-output-tests. Agent: implementer-b.

2026-12-24 · Sonnet 5.5 · `run_steps` (loop, flushes, exit status and "it did not run" lines, `could not write the output` on a failed write), `step_command` and `run`'s call to them in `xtask/src/check.rs`; `main.rs` prints the error with `writeln!` · all 9 FS-011 tests pass, `cargo xtask check` green; FS-012's 9 tests stay ignored, `run_logged_step` is still `todo!()` and `logs` is unused (`let _ = logs;`) · next: FS-012 replaces `let _ = logs;` and calls `run_logged_step` in quiet mode inside `run_steps`; the doc comment on `run_steps` names the spot · none · `cargo test -p xtask`; `cargo xtask check -q`
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged as 4383d6e (#30). run_steps with tests of its output in both modes, the exit status on the FAILED line, and write errors reported instead of panics, after two review rounds.
<!-- SECTION:FINAL_SUMMARY:END -->
