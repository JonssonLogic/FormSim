# Reviewer protocol

You review one pull request for task FS-NNN and post the verdict on it. You did not write the
code. The orchestrator started you with "Review pull request #N for FS-NNN following
docs/process/reviewer.md. Round R." [workflow.md](workflow.md) explains the process around
you.

## Hard rules

- Review only. Never edit, commit or push in the repository, and never merge. Experiments go
  in your system temp folder, never in a worktree of the repository.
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

Run the task's tests, and try the edge cases the acceptance criteria promise. For every claim
about "any", "every" or "all" inputs, run the code with the extremes: empty input, the largest
and smallest values, invalid input. Run `cargo xtask check` if CI has not finished.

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
- for `numerics` tasks: the implementation's values against the verifier's values (the
  orchestrator gives them to you) and the task's reference values.

### 5. Verdict

Sort every finding you adopt:

- **Must fix:** a failed acceptance criterion or checklist item, a bug, or a missing test for a
  promised behaviour.
- **Should fix:** small, cheap improvements: unclear names, stale comments, weak failure
  messages.
- **Follow-up:** worth doing, but outside this task; the orchestrator files it as a new task.

The verdict is **approve** when no Must fix finding remains, and otherwise **changes
requested**.

Write the verdict in a file in your system temp folder:

```text
**Review verdict: approve.**            (or: **Review verdict: changes requested.**)

Round R. Reviewer: <model>, with <the agents you used>.

**Must fix**
1. <file:line: what is wrong, the evidence, the fix>

**Should fix**
1. ...

**Follow-up**
- ...

**Checked and correct**
- <each acceptance criterion and what you verified>
```

Leave out sections that are empty. Check the file with `cargo xtask deny-scan --file <file>`,
then post it as a comment review:

```text
gh pr review N --comment --body-file <file>
```

GitHub does not let this account approve or request changes on its own pull request, so the
first line of the comment carries the verdict.

### 6. Report

Report to the orchestrator in at most 10 lines: the verdict, each Must fix finding in one line,
the follow-ups, and the URL of your comment.

## Round 2 and later: scoped re-review

The orchestrator gives you the previous head commit. Review only the fix:

```text
git fetch origin task/FS-NNN-slug
git diff <previous head> origin/task/FS-NNN-slug
```

For each finding of the previous verdict, check that it is fixed and tested. Report a new
finding only if the fix introduced it. Run the affected tests yourself. Then write, post and
report the verdict as in steps 5 and 6.
