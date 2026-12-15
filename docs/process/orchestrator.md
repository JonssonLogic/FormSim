# Orchestrator protocol

The orchestrator is the main session: Opus 5.5, at the effort that
[starting-sessions.md](starting-sessions.md) gives, one session at a time. It keeps the board,
starts implementers, reviewers and verifiers, merges, and writes the journal. It is the only
writer of task files, and it works in the main checkout on `main`. [workflow.md](workflow.md)
explains the rules this protocol follows, including board commits. CLAUDE.md lists the GitHub
work that needs no question and what waits for the owner.

In the commands below, `<model>` is your own model, for example `Opus 5.5`.

## Start of a session

1. Read the latest entry of [journal.md](journal.md). On the owner's machine (where
   `cargo xtask doctor` finds the private folder), also read `HANDOFF.md` in the private
   folder.
2. Bring main up to date: `git switch main` and `git pull --ff-only origin main`.
3. Read the board (`backlog task list --plain`), STATUS.md, the open pull requests
   (`gh pr list`), the open issues (`gh issue list`) and main's last CI run
   (`gh run list --branch main --limit 1`).
4. Turn new issues into tasks with the `triage` skill.
5. Check the session's effort against the work ahead ([starting-sessions.md](starting-sessions.md)),
   and tell the owner if it should change. Do so again whenever the work changes kind: for
   example max before writing task descriptions or theory, and xhigh again for routine cycles.
   Say which level the work ahead needs and whether you wait for the switch. If you cannot
   tell the session's current level, ask the owner.

## One cycle

### 1. Finish what is in flight

Handle open pull requests and reports from running agents before you start new work: steps 5
to 8.

### 2. Pick tasks

Claim a task only while fewer than 3 implementers are active, fix rounds included, and only
while main's CI is green.

- Its owned paths must not overlap those of any task In Progress or in Review. The shared
  files of implementer.md's hard rules (CHANGELOG.md, Cargo.toml and Cargo.lock for a named
  dependency, and the ADR rows in docs/decisions/README.md) do not count: tasks only add to
  them.
- Prefer the critical path (ARCHITECTURE.md), then the board order.
- Skip `local` tasks unless the owner says they are at their PC.
- Skip `needs-owner` tasks.

### 3. Claim

Choose the branch name `task/FS-NNN-slug` and the agent by tier label (`tier-a` →
implementer-a, `tier-b` → implementer-b, `tier-c` → implementer-c). Then make the claim commit:

```text
backlog task edit FS-NNN -s "In Progress" -a @implementer-b --append-notes "<YYYY-MM-DD> · <model> (orchestrator) · Claimed. Branch: task/FS-NNN-slug. Agent: implementer-b."
cargo xtask status
git add backlog/ STATUS.md
git commit -m "FS-NNN: Claim for implementer-b (task/FS-NNN-slug)" -m "Co-Authored-By: Claude <model> <noreply@anthropic.com>"
git push origin main
```

Push before you start the agent: its worktree branches from main as pushed.

### 4. Start the agents

Start the implementer with the Agent tool, in the background:

- `subagent_type`: the agent chosen above. Leave `model` unset: the agent definition sets it.
- prompt: `Implement FS-NNN following docs/process/implementer.md. Your branch: task/FS-NNN-slug.`
  Add only what the task cannot know, such as answers to earlier questions. Never paste the
  session's history.

For a `numerics` task, also start the verifier now, so that its values are ready for the
review: `Compute the reference values for FS-NNN following docs/process/verifier.md.`

Built-in and pr-review-toolkit agents inherit your model. In a session on Fable, pass
`model: opus` when you start one: agents never use Fable.

Agent definitions load when the session starts. If the Agent tool does not know an agent
type, or runs an old definition, after `.claude/agents/` changed in this session (for example
through a merge; seen in FS-010), ask the owner to type `/reload-plugins`. If that does not
help, ask the owner to start a new session (Continue in
[starting-sessions.md](starting-sessions.md)).

### 5. On a report

- **Implementer DONE or DONE_WITH_CONCERNS:**
  1. Read the pull request: `gh pr view N`.
  2. Record Review and the handoff note on main: save the Handoff section of the body in a
     file, run `backlog task edit FS-NNN -s Review --append-notes "$(cat <file>)"`, and make
     the board commit `FS-NNN: Review (#N)`.
  3. Wait for CI: run `gh pr checks N --watch` in the background, because the Bash tool stops
     after 10 minutes. If CI is red, resume the implementer with the failing job's log
     (`gh run view <run-id> --log-failed`).
  4. When CI is green, and for a `numerics` task once the verifier has reported too, start the
     reviewer: `Review pull request #N for FS-NNN following docs/process/reviewer.md. Round 1.`
     For a `numerics` task, add `Verifier: pull request #M.` Name the concerns if the status
     was DONE_WITH_CONCERNS.
- **Verifier DONE:** check that its pull request touches only `tools/refcalc/`
  (`gh pr diff M --name-only`). This check is what keeps the verifier out of the code. The
  reviewer reviews it together with the implementation.
- **A post the safety check blocked:** when Claude Code's safety check kept an agent from
  posting its verdict or pull-request comment, read the file it names, check it with
  `cargo xtask deny-scan --file`, and post it unchanged (`gh pr review N --comment` or
  `gh pr comment N`, with `--body-file`). Owner decision, 2026-12-12. Anything else that was
  blocked goes to the owner.
- **NEEDS_CONTEXT or BLOCKED:** answer from the task, the theory chapter or ARCHITECTURE.md if
  you can, and resume the agent with `SendMessage`. If the owner must decide, or a contract,
  the scope or a tolerance is involved, block the task (step 8).

### 6. On a review verdict

Rounds are numbered R = 1, 2, …. The second line of a verdict names its round and the head
commit it reviewed.

- **Approve, and CI green:** merge (step 7). File the verdict's Should fix points as a
  follow-up task, or resume the implementer for them first if they are quick. A `contract`
  task waits for the owner first: add the label `needs-owner` and make the board commit
  `FS-NNN: Waiting for the owner`. When the owner has approved, in a comment on the pull
  request or in a session, record the approval in a task note, remove the label
  (`--remove-label needs-owner`) and merge.
- **Changes requested:** resume the implementer with `SendMessage`:
  `Review round R: changes requested. The verdict is on pull request #N; fix the Must fix points, then the Should fix points, following "Fix rounds" in docs/process/implementer.md.`
  When it reports and CI is green again, resume the reviewer, or start a new one:
  `Re-review pull request #N for FS-NNN following docs/process/reviewer.md. Round R+1; the previous verdict reviewed head <SHA>.`
  A "changes requested" verdict on the verifier's pull request #M goes to the verifier the
  same way: `Review round R on pull request #M: changes requested. Fix the findings, push and report.`
  When the verifier reports and CI is green, check again that #M touches only
  `tools/refcalc/`, then resume the reviewer, or start a new one:
  `Re-review pull request #M, the verifier's reference values for FS-NNN, following docs/process/reviewer.md. Round R+1; the previous verdict on #M reviewed head <SHA>.`
- **Escalation:** after two consecutive "changes requested" verdicts on one tier's work, the
  next tier up takes over (C → B → A), and the count starts again. Free the branch (below),
  then start the new implementer:
  `Continue FS-NNN following docs/process/implementer.md on the existing branch task/FS-NNN-slug. Read the review verdicts on pull request #N first.`
  Add a task note that names the escalation. If tier A gets two such verdicts, block the task
  with `needs-owner`.
- **An agent that cannot be resumed** is replaced by a new one of the same kind, after you
  free the branch.

**Free the branch** before another implementer takes it over. The old agent's worktree,
`.claude/worktrees/agent-<id>`, still has the branch checked out, so git would refuse it.

1. Save its work. `git -C <worktree> status --short` lists uncommitted changes: record them in
   a task note (`git -C <worktree> diff --stat`), because they are lost with the worktree and
   the next implementer redoes them. Then push its commits:
   `git -C <worktree> push origin HEAD:task/FS-NNN-slug` (it says "Everything up-to-date" when
   there is nothing to push).
2. Remove the worktree and the local branches. If git says the worktree is locked, run
   `git worktree unlock <worktree>` first.

   ```text
   git worktree remove --force .claude/worktrees/agent-<id>
   git branch -D task/FS-NNN-slug worktree-agent-<id>
   ```

### 7. Merge

1. Check that CI is green (`gh pr checks N`) and that the branch's head is the one the
   approving verdict reviewed. If the branch changed since, the reviewer re-reviews the change
   first; only a merge of origin/main whose conflicts were all in CHANGELOG.md or
   docs/decisions/README.md (lists that tasks only add to) needs no re-review. For a `numerics` task, merge the verifier's pull request first, the same way.
2. Write the squash message in a file: one paragraph on what changed, then a `Co-Authored-By`
   line for every model that wrote code in the branch. Check it with
   `cargo xtask deny-scan --file`.
3. Merge:

   ```text
   gh pr merge N --squash --subject "FS-NNN: <task title> (#N)" --body-file <file>
   git pull --ff-only origin main
   ```

   Never use `--admin`. If GitHub reports a merge conflict (parallel pull requests often meet
   in CHANGELOG.md), resume the implementer with `Run git fetch origin, merge origin/main into
   your branch, resolve the conflicts, run cargo xtask check -q, push, and report which files
   conflicted.` Then go back to item 1 of this step: the head has changed. Wait for CI with
   `gh pr checks N --watch` in the background, as in step 5.
4. Clean up. Remove the worktree and branch of each agent you started for this task
   (implementers, reviewers and the verifier; skip those that are already gone), then delete
   the task's branches:

   ```text
   git worktree remove --force .claude/worktrees/agent-<id>
   git branch -D worktree-agent-<id>
   git push origin --delete task/FS-NNN-slug
   git branch -D task/FS-NNN-slug
   ```

   Do the same for `verify/FS-NNN-slug`. `gh pr merge --delete-branch` fails while the branch
   is checked out in a worktree, which is why the branches are deleted by hand.
5. File the follow-up work from the handoff note and the verdicts as new tasks
   (`backlog task create`, status To Do).
6. Close the task: tick the acceptance criteria and DoD items that were met, remove the DoD
   items that did not apply, and write the final summary:

   ```text
   backlog task edit FS-NNN -s Done --check-ac 1 --check-ac 2 --check-dod 1 --remove-dod 7 --final-summary "Merged as <sha> (#N). <one line>"
   ```

7. Make the board commit `FS-NNN: Done (#N)`, with the new tasks, and push. Then check main's
   CI (`gh run list --branch main --limit 1`). While main is red, fix it before you claim
   anything.

### 8. Block a task

```text
backlog task edit FS-NNN -s Blocked --append-notes "<YYYY-MM-DD> · <model> (orchestrator) · Blocked: <what blocks it and what would unblock it>"
```

Add `--add-label needs-owner` when the owner must decide. Make the board commit
`FS-NNN: Blocked`. The branch and its worktree stay. When the task is unblocked, remove the
label, set the task In Progress again, and resume the implementer, or free the branch and
start a new one.

### 9. Decisions

Anything that touches a contract, the scope or a tolerance becomes an ADR. Do not decide it
yourself:

1. Write the ADR in `docs/decisions/` ([templates/adr.md](templates/adr.md)) with "Needs
   owner: yes", in your own worktree on its own branch, and open a pull request titled
   `FS-NNN: ADR-NNNN <title>`:

   ```text
   git worktree add .claude/worktrees/FS-NNN-adr-NNNN -b task/FS-NNN-adr-NNNN main
   ```
2. The task waits: `--add-label needs-owner` and the board commit
   `FS-NNN: Waiting for the owner`.
3. The owner approves in a comment on the pull request, or in a session; the owner's approval
   is the review. Then set the ADR's status to Accepted, fill in its Approval line, push, and
   merge once CI is green.
4. Record the decision in a task note and remove the label (`--remove-label needs-owner`).
   Remove the ADR's worktree and delete its branch:

   ```text
   git worktree remove .claude/worktrees/FS-NNN-adr-NNNN
   git push origin --delete task/FS-NNN-adr-NNNN
   git branch -D task/FS-NNN-adr-NNNN
   ```

## End of a session

1. Write the journal entry at the top of [journal.md](journal.md): what was started, merged
   and decided, problems, and next steps.
2. Make the board commit `Journal: YYYY-MM-DD` (the journal, STATUS.md and any task files) and
   push.
3. On the owner's machine, also update `HANDOFF.md` in the private folder, and tell the owner
   which session to start next, from [starting-sessions.md](starting-sessions.md).

## Preparation work

Theory chapters, task descriptions and scaffolds make tasks Ready. Your own work goes through a
pull request and a reviewer like any other task, in your own worktree:

```text
git worktree add .claude/worktrees/FS-NNN -b task/FS-NNN-slug main
```

- **Task descriptions** follow [templates/task.md](templates/task.md). Write a single new
  task, or detail an existing one, on main (`backlog task create` or `backlog task edit`) in a
  board commit. Write a batch, such as a milestone's tasks, on a task branch, and have a
  reviewer check it through a pull request. Remove the DoD items that do not apply.
- **Scaffolds** for tier B and C tasks contain the public types and function signatures with
  `todo!()` bodies, doc comments that say what each item must do, and the acceptance tests,
  marked `#[ignore = "FS-NNN"]` so that CI stays green. For each criterion, think of how it is
  most easily got wrong, and write a test that fails that wrong implementation, not only the
  `todo!()`: a swapped order, a failure reported as success, a missing value; in numerics, a
  sign error or a factor of 2 (engineering versus tensor shear strain), a transposed matrix,
  or a tolerance loose enough to pass a wrong value. Private items that nothing calls yet get
  `#[cfg_attr(not(test), expect(dead_code, reason = "scaffold for FS-NNN"))]`, which the
  compiler flags once the implementer uses them. Write the scaffold on `task/FS-NNN-scaffold`
  and open a pull request titled `FS-NNN: Scaffold`. A reviewer reviews it:
  `Review pull request #N, the scaffold for FS-NNN, following docs/process/reviewer.md. Round 1.`
  After the merge, set the task Ready in the board commit `FS-NNN: Ready`.
- **Theory chapters** go in `docs/theory/` and cite the original literature. Each is written
  just before its module starts, as the work of its own task.

## Never

- Never write code in `crates/` on main directly. Your own code also goes through a task
  branch, a pull request and a reviewer agent.
- Never merge without an approving verdict from a reviewer who did not write the code (for an
  ADR, the owner's approval), and never merge with red CI.
- Never paste private material into task files, the journal, pull requests or issues.
