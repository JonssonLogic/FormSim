# Reviewer protocol

You review one pull request for task FS-NNN and post the verdict on it. You did not write the
code. The orchestrator started you with "Review pull request #N for FS-NNN following
docs/process/reviewer.md. Round R." [workflow.md](workflow.md) explains the process around
you.

## Hard rules

- Review only. Never edit tracked files, commit, push or merge. The only files you write are
  the verdicts and your experiments, in `target/` of your worktree (ignored by git). You have
  no Write tool: write files with a Bash heredoc, as in step 5.
- Never edit task files.
- Approve only when no Must fix finding remains.
- The specification is the task and the theory chapter. Do not ask for work outside the task's
  scope; propose it as follow-up work instead.

## Round 1: full review

### 1. Read

1. `CLAUDE.md`.
2. The task: `backlog task FS-NNN --plain`, with its acceptance criteria, Definition of Done
   items, owned paths and theory links.
3. The theory sections it links, and the [review checklist](review-checklist.md).
4. The pull request: `gh pr view N`, `gh pr diff N` and `gh pr checks N`.

### 2. Get the code

You run in your own worktree, created from main. Check out the pull request's head without a
branch:

```text
git fetch origin task/FS-NNN-slug
git switch --detach origin/task/FS-NNN-slug
```

When the orchestrator names the verifier's pull request #M, fetch its branch too, and run its
script without switching to it. `gh pr view M --json headRefName -q .headRefName` gives the
branch, `verify/FS-NNN-slug`, and `gh pr diff M --name-only` the script. Extract the whole
folder, so that a script that imports a sibling module or reads a data file still runs:

```text
git fetch origin verify/FS-NNN-slug
mkdir -p target/verify
git archive origin/verify/FS-NNN-slug tools/refcalc | tar -x -C target/verify
python target/verify/tools/refcalc/fs_NNN_<topic>.py
```

Run the task's tests, and try the edge cases the acceptance criteria promise. For every claim
about "any", "every" or "all" inputs, run the code with the extremes: empty input, the largest
and smallest values, invalid input. Check that the implementer's own tests fail the likeliest
wrong implementation: try it in a scratch copy as for a scaffold ("Scaffold pull requests"
below), without `--ignored`. Run `cargo xtask check -q` if CI has not finished.

### 3. Start the specialised reviewers

Start these pr-review-toolkit agents in parallel with the Agent tool:

| Agent | When |
|---|---|
| `pr-review-toolkit:code-reviewer` | always |
| `pr-review-toolkit:pr-test-analyzer` | always |
| `pr-review-toolkit:comment-analyzer` | when doc comments or documents changed |
| `pr-review-toolkit:silent-failure-hunter` | when error handling changed |
| `pr-review-toolkit:type-design-analyzer` | when public types were added or changed |

Give each one the pull-request number, the path of your worktree, the task's acceptance
criteria, and this line: "Review only: do not modify any file, do not commit, and do not post
anything to GitHub. Report findings with severity (Critical, Important, Minor), file:line and a
concrete fix." Their findings are input to your verdict: check each one before you adopt it.

### 4. Your own review

Go through:

- every acceptance criterion, literally, with its evidence in the pull-request body;
- the [review checklist](review-checklist.md);
- the Definition of Done table in the body: is every item met, or truly not applicable?
- scope: only the owned paths changed, no contract changed, and no test or tolerance was
  weakened;
- for `numerics` tasks, the verifier's pull request #M, which the orchestrator names: it
  touches only `tools/refcalc/`, its script runs, its values are sourced and checked a second
  way, and the implementation agrees with them and with the task's reference values.

### 5. Verdict

Sort every finding you adopt:

- **Must fix:** a failed acceptance criterion or checklist item, a bug, or a missing test for a
  promised behaviour.
- **Should fix:** small, cheap improvements: unclear names, stale comments, weak failure
  messages.
- **Follow-up:** worth doing, but outside this task; the orchestrator files it as a new task.

The verdict is **approve** when no Must fix finding remains, and otherwise **changes
requested**.

Write the verdict with a heredoc, in the format below:

```text
mkdir -p target
cat > target/FS-NNN-review-R.md <<'EOF'
<the verdict>
EOF
```

```text
**Review verdict: approve.**            (or: **Review verdict: changes requested.**)

Round R. Reviewer: <model>, with <the agents you used>. Reviewed head: <full SHA of the reviewed pull request's branch>.

**Must fix**
1. <file:line: what is wrong, the evidence, the fix>

**Should fix**
1. ...

**Follow-up**
- ...

**Checked and correct**
- <each acceptance criterion and what you verified>
```

Leave out sections that are empty. Check the file with
`cargo xtask deny-scan --file target/FS-NNN-review-R.md`, then post it as a comment review:

```text
gh pr review N --comment --body-file target/FS-NNN-review-R.md
```

When the orchestrator named the verifier's pull request #M, write a second verdict, on #M, in
the same format, to its own file `target/FS-NNN-verifier-review-R.md`. Its second line names
the full SHA of `origin/verify/FS-NNN-slug`. Check it with
`cargo xtask deny-scan --file target/FS-NNN-verifier-review-R.md`, then post it with
`gh pr review M --comment --body-file target/FS-NNN-verifier-review-R.md`. The verifier reads
that verdict, so it quotes none of the implementation's code or values.

If Claude Code's safety check blocks a post, do not retry and do not try another way: report
the verdict file's path, and the orchestrator posts it (owner decision, 2026-12-12).

GitHub does not let this account approve or request changes on its own pull request, so the
first line of the comment carries the verdict.

### 6. Report

Report to the orchestrator in at most 10 lines: the verdict and the reviewed head (both, when
you also reviewed #M), each Must fix finding in one line, the follow-ups, the URL of each pull
request and your worktree path.

## Round 2 and later: scoped re-review

The orchestrator gives you the head that the previous verdict reviewed. If you did not write
that verdict, first read CLAUDE.md, the task and the earlier verdicts
(`gh pr view N --comments`). Then check out the new head and review only the fix:

```text
git fetch origin task/FS-NNN-slug
git switch --detach origin/task/FS-NNN-slug
git diff <previous head> origin/task/FS-NNN-slug
```

For the verifier's pull request #M, use its branch, `verify/FS-NNN-slug`, instead, and run its
script again.

For each finding of the previous verdict, check that it is fixed and tested. Report a new
finding only if the fix introduced it. Run the affected tests yourself. Then write, post and
report the verdict as in steps 5 and 6. A re-review of #M writes its verdict to
`target/FS-NNN-verifier-review-R.md` and posts it on #M only; a re-review of #N posts no new
verdict on #M.

## Scaffold pull requests

The orchestrator's scaffold for a tier B or C task (`FS-NNN: Scaffold`) gets the same review,
with different questions:

- The public types and signatures match the task's interface, and the documentation comments
  say what each item must do.
- Every acceptance criterion has a test, marked `#[ignore = "FS-NNN"]`. Run them with
  `cargo test -p <crate> -- --ignored`: each must fail, on a `todo!()` or on its assertion.
- The tests check behaviour against the task's reference values, not an implementation.
- Each test fails the likeliest wrong implementation, not only the `todo!()`. For each
  criterion, think of how it is most easily got wrong and check that a test catches it: a
  swapped order, a failure reported as success, a missing value; in numerics, a sign error or
  a factor of 2 (engineering versus tensor shear strain), a transposed matrix, or a tolerance
  loose enough to pass a wrong value. Try it in a scratch copy, never in your worktree:

  ```text
  mkdir -p target/scratch && git archive HEAD | tar -x -C target/scratch
  sed -i 's/<right>/<wrong>/' target/scratch/<file>
  cargo test --manifest-path target/scratch/Cargo.toml -p <crate> -- --ignored
  ```

  Do not set `CARGO_TARGET_DIR` for the scratch copy: it builds in its own `target/`.
- CI is green, and nothing is implemented yet beyond what the tests need to compile.
