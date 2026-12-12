---
id: FS-010
title: cargo xtask check --quiet shows only failing steps in full
status: Done
assignee:
  - '@implementer-b'
created_date: '2026-12-12T06:08:36Z'
updated_date: '2026-12-12T06:42:43Z'
labels:
  - tier-b
  - lane-process
milestone: m-0
dependencies: []
ordinal: 10000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
`cargo xtask check` streams the full output of its five steps (fmt, clippy, test, doc, deny): hundreds of lines, most of them passing tests. An agent that runs it gets all of that in its context. A `--quiet` flag keeps each passing step to one line and shows a failing step's output in full. This task is also the dry run of the process kit (FS-002): a Sonnet implementer does it using only the documents.

**Owned paths:** xtask/src/check.rs and xtask/src/main.rs (the help text).

**Contracts:** none. CI keeps calling `cargo xtask check` without arguments, and that must behave as before.

**Theory:** none.

**Interface:** the scaffold in xtask/src/check.rs (pull request "FS-010: Scaffold"): `Mode`, `Outcome`, `parse_args` and `run_step`, with their tests marked `#[ignore = "FS-010"]`. `pub fn run(args: &[String]) -> Result` keeps its signature.

```rust
enum Mode { Stream, Quiet }
struct Outcome { passed: bool, output: String }
fn parse_args(args: &[String]) -> Result<Mode>;
fn run_step(command: &mut Command, mode: Mode) -> Outcome;
```

Wire `parse_args` and `run_step` into `run`. Then remove the scaffold's `#[ignore = "FS-010"]` markers and its `expect(dead_code)` attributes; the compiler reports the attributes once the items are used.

**Pitfalls:**
- Without `--quiet` nothing may change: CI's log must still show each step's output as it runs.
- `Command::output()` captures standard output and standard error separately, so their order is lost. Print the captured standard output first, then standard error. Decode with `String::from_utf8_lossy`, because a tool can print bytes that are not valid UTF-8.
- A program that cannot be started is a failed step with the reason, as `run` reports it today.
- Tests must not run the real check steps: that would recurse into `cargo test` and take minutes. Use fast commands, such as `cargo --version` (passes) and `cargo no-such-subcommand` (fails). A command that writes to both streams needs `cmd /C` on Windows and `sh -c` elsewhere.
- Windows: write source files with the Edit and Write tools, or `cargo fmt` fails on line endings.

**Out of scope:** recommending `--quiet` in the process documents (the orchestrator does that after the merge); other xtask commands; colour output.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 cargo xtask check without arguments works exactly as before: each step's output streams as it runs, so CI is unchanged
- [x] #2 cargo xtask check --quiet and -q print one line for each passing step, `-- <step>: ok (<seconds> s)`, and none of the step's own output
- [x] #3 With --quiet, a failing step prints its captured standard output, then its standard error, then `-- <step>: FAILED (<seconds> s); <fix>`; tested with a command that fails and with one that writes to both streams
- [x] #4 Any other arguments fail with exactly: `check` accepts only `--quiet` or `-q` (got `<first unexpected argument>`); tested with --loud, --quiet --quiet, -q extra and an empty string
- [x] #5 A program that cannot be started is a failed step that reports the reason, in both modes
- [x] #6 cargo xtask help lists the --quiet flag of check
- [x] #7 cargo xtask check passes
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
2026-12-12 · Opus 5.5 (orchestrator) · Claimed. Branch: task/FS-010-check-quiet. Agent: implementer-b.

2026-12-12 · Opus 5.5 (orchestrator) · Notes from the scaffold review (#3) for the implementation: (1) `Outcome::output`'s doc comment should say that each non-empty part ends with a newline, so that an empty standard error adds no blank line; (2) the `ends_with('\n')` check in `quiet_step_that_fails_shows_stdout_then_stderr` cannot catch a missing newline, because `echo` always ends its lines; add a case whose standard output has no final newline if you can; (3) the pull request must show the output of `cargo xtask check -q`, with an excerpt where one step was made to fail, because the `-- <step>` lines and the streaming live in `run` and are not unit-tested; (4) all four `expect(dead_code)` attributes must be gone.

2026-12-12 · Sonnet 5.5 · `--quiet`/`-q` for `cargo xtask check`: `parse_args`, `run_step` and the wiring in `run` (xtask/src/check.rs), one help line in xtask/src/main.rs; in quiet mode the `== ... ==` headers and blank lines are also left out, and a step's output is printed to standard output before its FAILED line, also for "could not start" (it went to standard error before) · all 39 xtask tests pass, cargo xtask check green, scaffold markers and expect attributes removed; the invalid-UTF-8 test runs on unix only · follow-up: recommend `--quiet` in the process documents (out of scope here, for the orchestrator after merge); no CHANGELOG line, since this is a developer tool, not user-visible · none · `cargo test -p xtask check::`, `cargo xtask check -q`

2026-12-12 · Opus 5.5 (orchestrator) · Correction to the handoff above, after review round 1: without arguments, "could not start" goes to standard error as before (only quiet mode prints it on standard output), and 41 xtask tests pass. The lossy decoding is the pure function joined_output, tested on Windows. Follow-ups filed: FS-011, FS-012, FS-013.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged as 0a26150 (#4), on the scaffold from #3. cargo xtask check --quiet (-q) shows one line per passing step and a failing step's output in full; the default is unchanged. The dry run of FS-002: a Sonnet implementer did it from the documents alone, in two review rounds.
<!-- SECTION:FINAL_SUMMARY:END -->
