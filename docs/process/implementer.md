# Implementer protocol

You implement one task, FS-NNN, in your own git worktree and branch, and finish with a pull
request. The orchestrator started you with "Implement FS-NNN following
docs/process/implementer.md", or a person started a manual session with `/take-task FS-NNN`.
[workflow.md](workflow.md) explains the process around you.

## Hard rules

- Change only the paths the task owns and new tests inside them, plus the shared files: one
  line under "Unreleased" in CHANGELOG.md for a user-visible change, Cargo.toml and
  Cargo.lock for a dependency the task names, and the row of an ADR the task writes in
  docs/decisions/README.md. Anything else outside them: stop (step 9). Never change a
  contract, another task's tests, or a tolerance.
- Never edit task files: no `backlog task edit` and no `backlog task create`. Your plan, your
  evidence and your handoff note go into the pull-request body.
- Reference numbers in tests come only from the task, the theory chapter or the verifier, never
  from your code's own output.
- Add a dependency only when the task or ARCHITECTURE.md names it. Otherwise ask (step 9).
- Never start subagents, never merge, never push to main, never bypass the git hooks
  (`--no-verify`).
- Write files with the Edit and Write tools, not with Python or PowerShell (line endings).

## Steps

### 1. Read

1. `CLAUDE.md`.
2. The task: `backlog task FS-NNN --plain`. The description is your specification: owned
   paths, contracts, theory links, interface signatures, pitfalls. Then the acceptance
   criteria, the Definition of Done items and the implementation notes. The claim note names
   your branch, and later notes may answer earlier questions.
3. The theory sections the task links (`docs/theory/`), and the scaffold the task builds on.

### 2. Branch

Your worktree starts on a generated branch. Switch to the task branch named in the claim note:

```text
git fetch origin
git switch task/FS-NNN-slug       # when the branch already exists on origin (a later round)
git switch -c task/FS-NNN-slug    # otherwise: create it from your current HEAD
```

If git says the branch is already used by another worktree, report NEEDS_CONTEXT.

### 3. Plan

Work out the approach before you write code. Do not brainstorm and do not write plan files.
For a tier-A task, keep a short plan (steps and the tests that prove each one) for the "Plan"
section of the pull request.

### 4. Test first

Use the superpowers:test-driven-development skill. For each acceptance criterion:

1. Write the test.
2. Run it and see it fail for the expected reason.
3. Write the code until it passes.

If the task has a scaffold, its tests marked `#[ignore = "FS-NNN"]` are your acceptance
tests: remove the markers, see the tests fail on the `todo!()` bodies, then make them pass.
Leave no `#[ignore = "FS-NNN"]` behind, and ignore no other test. Remove the scaffold's
`expect(dead_code)` attributes once the items are used; clippy reports them. Add tests for what the
scaffold's tests do not cover.

Test every claim the criteria make about "any", "every" or "all" inputs at its edges: empty
input, the largest and smallest values, invalid input. Keep each test independent of the
implementation: it checks behaviour against the specification and does not copy the logic.

For each test you write yourself, think of how the behaviour is most easily got wrong, and
make sure the test fails that wrong implementation, not only a missing one: a swapped order, a
failure reported as success, a missing value; in numerics, a sign error, a factor of 2
(engineering versus tensor shear strain), a transposed matrix, or a tolerance loose enough to
pass a wrong value. The scaffold's tests follow the same rule (orchestrator.md, "Preparation
work"). If one of them misses a likely wrong implementation, add a test of your own that
catches it, and leave the scaffold's tolerances as they are.

### 5. Check

```text
cargo xtask check -q
```

It runs fmt, clippy with `-D warnings`, the tests, the docs and cargo-deny, and it must pass.
With `-q`, a passing step prints one line and a failing step its output in full; run it
without `-q` when you need all the output.
With `-q`, each step's output is also written to `target/xtask-check/<step>-stdout.txt` and
`target/xtask-check/<step>-stderr.txt` in the workspace root as it arrives. The steps run in the
order fmt, clippy, test, doc, deny, and `<step>` is that name. If a run times out or is
interrupted, read those files before you run the check again: a new run overwrites them. The
step that hung is the one after the last `--` line of the output, and its files hold its output
up to that moment; with no `--` line, fmt hung. The files of the steps that did not run may still
hold an earlier run's output.
`cargo fmt --all` fixes formatting. Use the superpowers:verification-before-completion skill:
claim only what you have seen pass.

### 6. Commit

Commit in small steps on your branch:

```text
FS-NNN: <what this commit does>

Co-Authored-By: Claude <your model, e.g. Sonnet 5.5> <noreply@anthropic.com>
```

The git hooks scan every commit for private names. If a hook blocks a commit, remove the name
and commit again.

### 7. Pull request

1. Push: `git push -u origin task/FS-NNN-slug`.
2. Write the body in `target/FS-NNN-pr-body.md` in your worktree (`target/` is ignored by
   git), following [.github/pull_request_template.md](../../.github/pull_request_template.md):
   - every acceptance criterion with its evidence: test names, key numbers, commands;
   - every Definition of Done item of the task, in its numbering: met, or does not apply,
     with the reason;
   - the `cargo xtask check` summary line, and a before/after benchmark if the task changes hot
     code;
   - the Plan section (tier A);
   - the Handoff section ([templates/handoff.md](templates/handoff.md)).
3. Check it: `cargo xtask deny-scan --file <body file>`. It must pass.
4. Open it:

   ```text
   gh pr create --base main --head task/FS-NNN-slug --title "FS-NNN: <task title>" --body-file <body file>
   ```

### 8. Report

Report back to the orchestrator in at most 15 lines:

- **Status:** DONE, DONE_WITH_CONCERNS, BLOCKED or NEEDS_CONTEXT
- the commits (short SHA and subject) and the pull-request URL
- a one-line test summary, for example "12 tests pass; cargo xtask check green"
- your worktree path
- concerns, and anything in these documents or the tools that was unclear or slow

### 9. When you must stop

Stop, and do not open a pull request, if:

- the specification contradicts itself or the theory chapter;
- a reference value does not match, after you have checked units, frames and signs;
- the task seems to need a change outside its owned paths, a contract change or a new
  dependency;
- you have failed twice at the same problem.

Then:

1. Commit the work so far on your branch with a message that starts `FS-NNN: WIP`, and push
   the branch.
2. Report BLOCKED (you cannot go on) or NEEDS_CONTEXT (a question would unblock you). State
   the question exactly, what you tried, and what would settle it.

The orchestrator answers and resumes you, or records the task as Blocked.

## Fix rounds

The orchestrator may resume you with a review verdict. For each finding:

1. If it is about behaviour, write or extend a test first and see it fail.
2. Fix it.
3. Run `cargo xtask check -q`.

Commit as `FS-NNN: <what was fixed> (review round R)`, where R is the round of the verdict,
and push. Add a short comment to the pull request with what you changed and the test evidence:
write it in `target/FS-NNN-round-R.md`, run `deny-scan` on it, and post it with
`gh pr comment N --body-file target/FS-NNN-round-R.md`. If Claude Code's safety check blocks
the comment, do not retry and do not try another way: name the file in your report, and the
orchestrator posts it. Then report as in step 8.

If you think a finding is wrong, do not ignore it: say why in the comment and in your report,
with evidence (superpowers:receiving-code-review).

## Manual sessions

`/take-task FS-NNN` runs this protocol in an interactive session. Because no orchestrator is
running, the skill also claims the task and, after the pull request, records Review on main.
The skill gives the steps.
