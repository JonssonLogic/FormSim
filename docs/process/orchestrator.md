# Orchestrator protocol

The orchestrator is the main session: Opus 5.5, one session at a time. It keeps the board,
starts implementers, reviewers and verifiers, merges, and writes the journal. It is the only
writer of task files, and it works in the main checkout on `main`.
[workflow.md](workflow.md) explains the rules this protocol follows.

The owner allows routine GitHub work without asking: pushing claim, Review, Done, Blocked and
journal commits to main; pushing task branches; opening pull requests; posting review
verdicts; squash-merging after green CI and an approving review; and deleting merged task
branches. Everything else waits for the owner (CLAUDE.md lists it).

## Start of a session

1. Read the latest entry of [journal.md](journal.md). Lead sessions also read `HANDOFF.md` in
   the private folder.
2. Bring main up to date: `git switch main` and `git pull --ff-only origin main`.
3. Read the board (`backlog task list --plain`), STATUS.md, the open pull requests
   (`gh pr list`) and the open issues (`gh issue list`).
4. Turn new issues into tasks with the `triage` skill.

## One cycle

### 1. Finish what is in flight

Handle open pull requests and reports from running agents before you start new work: steps 5
to 8.

### 2. Pick tasks

Pick up to 3 Ready tasks, so that at most 3 implementers run at once.

- Their owned paths must not overlap each other or any task In Progress or in Review.
- Prefer the critical path (ARCHITECTURE.md), then the board order.
- Skip `local` tasks unless the owner says they are at their PC.
- Skip `needs-owner` tasks.

### 3. Claim

For each task, choose the branch name `task/FS-NNN-slug` and the agent by tier label
(`tier-a` → implementer-a, `tier-b` → implementer-b, `tier-c` → implementer-c). Then:

```text
backlog task edit FS-NNN -s "In Progress" -a @implementer-b --append-notes "<YYYY-MM-DD> · Opus 5.5 (orchestrator) · Claimed. Branch: task/FS-NNN-slug. Agent: implementer-b."
git add backlog/
git commit -m "FS-NNN: Claim for implementer-b (task/FS-NNN-slug)" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
git push origin main
```

Push before you start the agent: its worktree branches from main.

### 4. Start the agents

Start the implementer with the Agent tool, in the background:

- `subagent_type`: the agent chosen above; leave `model` unset, because the agent definition
  sets it.
- prompt: `Implement FS-NNN following docs/process/implementer.md. Your branch: task/FS-NNN-slug.`
  Add only what the task cannot know, such as answers to earlier questions. Never paste the
  session's history.

For a `numerics` task, also start the verifier now, so its values are ready for the review:
`Compute the reference values for FS-NNN following docs/process/verifier.md.`

### 5. On an implementer report

- **DONE or DONE_WITH_CONCERNS:**
  1. Read the pull request: `gh pr view N`.
  2. Record Review and the handoff note on main. Copy the Handoff section of the body into
     `backlog task edit FS-NNN -s Review --append-notes "<handoff>"`, then commit
     `FS-NNN: Review (#N)` and push.
  3. Wait for CI: `gh pr checks N --watch`. If it is red, resume the implementer with the
     failing job's log (`gh run view <run-id> --log-failed`).
  4. When CI is green, start the reviewer:
     `Review pull request #N for FS-NNN following docs/process/reviewer.md. Round 1.`
     Name the concerns if the status was DONE_WITH_CONCERNS.
- **NEEDS_CONTEXT or BLOCKED:** answer from the task, the theory chapter or ARCHITECTURE.md if
  you can, and resume the implementer with `SendMessage`. If the owner must decide, or a
  contract, the scope or a tolerance is involved, block the task (step 8).

### 6. On a review verdict

- **Approve, and CI green:** merge (step 7). A `contract` task first waits for the owner:
  add the label `needs-owner`, commit and push, and merge once the owner has approved; record
  the approval in the task notes.
- **Changes requested:** resume the implementer with `SendMessage`:
  `Review round N: changes requested. The verdict is on pull request #N; fix the Must fix points, then the Should fix points, following "Fix rounds" in docs/process/implementer.md.`
  When it reports, resume the reviewer (or start a new one) for a scoped re-review:
  `Re-review pull request #N for FS-NNN following docs/process/reviewer.md. Round N+1; the previous head was <sha>.`
- **Escalation:** count the verdicts on the pull request. After two rounds that both end in
  "changes requested", start the next tier up (C → B → A) on the existing branch:
  `Continue FS-NNN following docs/process/implementer.md on the existing branch task/FS-NNN-slug. Read the review verdicts on pull request #N first.`
  Add a note to the task that names the escalation. If tier A fails two rounds, block the task
  with `needs-owner`.
- If you can no longer resume an agent, start a new one of the same kind. It picks up from
  the branch and the pull request.

### 7. Merge

1. Check that CI is green: `gh pr checks N`.
2. Write the squash message in a temp file: one paragraph on what changed, then a
   `Co-Authored-By` line for every model that wrote code in the branch. Check it with
   `cargo xtask deny-scan --file`.
3. Merge and clean up:

   ```text
   gh pr merge N --squash --subject "FS-NNN: <task title> (#N)" --body-file <file>
   git push origin --delete task/FS-NNN-slug
   git pull --ff-only origin main
   git worktree remove .claude/worktrees/agent-<id>
   git branch -D task/FS-NNN-slug worktree-agent-<id>
   ```

   `gh pr merge --delete-branch` fails while the branch is checked out in a worktree, so
   delete it as shown. Never use `--admin`.
4. Close the task: tick the acceptance criteria and DoD items that were met, remove the DoD
   items that did not apply, and write the final summary.

   ```text
   backlog task edit FS-NNN -s Done --check-ac 1 --check-ac 2 --check-dod 1 --remove-dod 7 --final-summary "Merged as <sha> (#N). <one line>"
   ```

5. File follow-up work from the handoff note and the review as new tasks
   (`backlog task create`, status To Do).
6. Regenerate STATUS.md and push:

   ```text
   cargo xtask status
   git add backlog/ STATUS.md
   git commit -m "FS-NNN: Done (#N)" -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
   git push origin main
   ```

### 8. Block a task

```text
backlog task edit FS-NNN -s Blocked --append-notes "<YYYY-MM-DD> · Opus 5.5 (orchestrator) · Blocked: <what blocks it and what would unblock it>"
```

Add `--add-label needs-owner` when the owner must decide. Commit `FS-NNN: Blocked`, run
`cargo xtask status`, and push. The branch and its worktree stay. When the task is unblocked,
set it In Progress again and resume or start the implementer on the existing branch.

### 9. Decisions

Anything that touches a contract, the scope or a tolerance becomes an ADR in
`docs/decisions/` ([templates/adr.md](templates/adr.md)) with "Needs owner: yes", and the task
waits with `needs-owner`. Do not decide it yourself.

## End of a session

1. Write the journal entry at the top of [journal.md](journal.md): what was started, merged
   and decided, problems, and next steps.
2. Run `cargo xtask status`, then commit `Journal: YYYY-MM-DD` (journal, STATUS.md, any task
   files) and push.
3. Lead sessions also update `HANDOFF.md` in the private folder, and tell the owner which
   session to start next, from [starting-sessions.md](starting-sessions.md).

## Preparation work

Theory chapters, task descriptions and scaffolds make tasks Ready. The orchestrator writes
them in its own worktree, on a task branch, through a pull request that a reviewer agent
reviews, like any other task:

```text
git worktree add .claude/worktrees/FS-NNN -b task/FS-NNN-slug main
```

- **Task descriptions** follow [templates/task.md](templates/task.md). Write a single new
  task on main with `backlog task create` and commit it with the next board commit. Write a
  batch, such as a milestone's tasks, on a task branch, and have a reviewer check it through a
  pull request. Remove the DoD items that do not apply.
- **Scaffolds** for tier B and C tasks contain the public types and function signatures with
  `todo!()` bodies, and the acceptance tests, marked `#[ignore = "FS-NNN"]` so that CI stays
  green. The implementer removes the `#[ignore]` markers. Only once the scaffold is merged is
  the task Ready.
- **Theory chapters** go in `docs/theory/` and cite the original literature. Each is written
  just before its module starts.

## Never

- Never write code in `crates/` on main directly. Your own code also goes through a task
  branch, a pull request and a reviewer agent.
- Never merge without an approving verdict from a reviewer who did not write the code, and
  never merge with red CI.
- Never paste private material into task files, the journal, pull requests or issues.
