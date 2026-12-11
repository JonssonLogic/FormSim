---
id: FS-009
title: formsim --version prints the version
status: Done
assignee:
  - '@implementer-b'
created_date: '2026-12-11T20:26:18Z'
updated_date: '2026-12-11T20:42:05Z'
labels:
  - tier-b
  - lane-core
milestone: m-0
dependencies:
  - FS-001
ordinal: 9000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Toy task for FS-007's done-when check: one tiny task goes board -> subagent -> review -> merge, so the workflow is tested before the process kit (FS-002) is written.

**Owned paths:** crates/formsim-cli/ only. The task file changes only through the backlog CLI.

**Today:** `formsim` (crates/formsim-cli/src/main.rs) prints "formsim-cli 0.0.0: not implemented yet" to stderr and exits with code 1, whatever the arguments.

**Change:**
- `formsim --version` and `formsim -V` print `formsim <version>` and a newline to stdout, where <version> is the crate version (`env!("CARGO_PKG_VERSION")`, 0.0.0 today), and exit with code 0. This applies only when that flag is the one and only argument.
- Every other invocation, including no arguments, keeps today's behaviour exactly.
- No new dependencies: read `std::env::args` by hand. FS-108 (CLI v0) brings clap later and replaces this parsing.

**Pitfalls:**
- Test the built binary through `env!("CARGO_BIN_EXE_formsim")`, not a copy of the logic.
- There is no CHANGELOG.md yet (FS-002 adds it). Leave it out; the CHANGELOG item of the Definition of Done does not apply to this task.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 formsim --version and formsim -V print exactly 'formsim <crate version>' and a newline to stdout, nothing to stderr, and exit with code 0
- [x] #2 formsim with no arguments, or with any other arguments, still prints the not-implemented message to stderr and exits with code 1
- [x] #3 Integration tests in crates/formsim-cli/tests/ run the built binary and check stdout, stderr and the exit code for both cases
- [x] #4 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance tests pass, with the evidence in the pull request
- [x] #2 cargo xtask check is green
- [x] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [x] #4 Public items documented; the theory chapter updated if a formula changed
- [x] #5 Handoff entry written in the implementation notes; follow-up work filed as new tasks
- [x] #6 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
- [x] #7 Student-facing errors are dialogs with cause and fix; UI strings are in the string table
<!-- DOD:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Write integration tests in crates/formsim-cli/tests/version.rs running the built binary (CARGO_BIN_EXE_formsim): --version, -V, no args, other args (incl. --version plus extra arg). 2. See them fail. 3. Match std::env::args().skip(1) as a single --version/-V in main.rs, print 'formsim <version>' to stdout, exit 0; else unchanged. 4. cargo xtask check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-11 · Opus 5.5 (orchestrator) · Claimed. Branch: task/FS-009-cli-version. Implementer: a Sonnet 5.5 subagent in its own worktree (implementer-b; the agent definitions come with FS-002).

2026-12-11 · Sonnet 5.5 · Implemented --version/-V (only when sole argument) in crates/formsim-cli/src/main.rs by hand-parsing std::env::args. Tests in crates/formsim-cli/tests/version.rs run the built binary: long_flag_prints_version, short_flag_prints_version, no_arguments_is_not_implemented, other_argument_is_not_implemented, version_flag_with_extra_arguments_is_not_implemented; all 5 pass (seen failing first: the two version tests). cargo xtask check green. Reproduce: cargo test -p formsim-cli; cargo xtask check. Open questions: none. DoD 6 (CHANGELOG) n/a as the task says; DoD 4: no public items added, no formula changed; DoD 7: no UI/student-facing errors.

2026-12-11 · Sonnet 5.5 · Review round 1 fixes: main.rs now reads std::env::args_os() so a non-Unicode argument no longer panics (exit 101) but keeps the not-implemented path (exit 1); crate doc comment updated; test helpers got #[track_caller], are generic over AsRef<OsStr>, and the is_empty assertions print the unexpected output. New test non_unicode_argument_is_not_implemented (alone and after --version) failed first with the panic, now passes. cargo xtask check green.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Done. PR #1 squash-merged as de64925 after one fix round: std::env::args panicked on an argument that is not valid Unicode, so AC #2 failed for it; now args_os plus a regression test. CI green (run 48871169000).
<!-- SECTION:FINAL_SUMMARY:END -->
