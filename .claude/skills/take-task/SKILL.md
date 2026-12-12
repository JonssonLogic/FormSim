---
name: take-task
description: Implement one FormSim task in this interactive session, following docs/process/implementer.md. Checks that the task is Ready, claims it on main, works in its own worktree test-first, opens a pull request, records Review on the board and starts the reviewer. Use when the owner types /take-task FS-NNN.
argument-hint: FS-NNN
disable-model-invocation: true
---

# Take a task: $ARGUMENTS

This session becomes the implementer of task $ARGUMENTS. No orchestrator is running, so the
session also does the orchestrator's board steps for this one task.

If no task ID was given, ask the owner which task to take, then go on.

1. **Check the task.** Run `backlog task $ARGUMENTS --plain`. If its status is not Ready, or
   it is labelled `needs-owner` (or `local` while the owner is not at their PC), tell the owner
   why and stop.
2. **Claim it.** In the main checkout, on main, up to date (`git pull --ff-only origin main`),
   choose the branch name `task/FS-NNN-slug`, then follow step 3 of
   `docs/process/orchestrator.md`. Use the assignee `@manual-session`, and end the claim note
   with `Agent: manual session.`
3. **Create the worktree** and do all further work in it:

   ```text
   git worktree add .claude/worktrees/FS-NNN -b task/FS-NNN-slug main
   ```

4. **Implement.** Follow `docs/process/implementer.md`, steps 1 and 3 to 7, in the worktree.
   Step 2 is done. The hard rules apply, except that this session also makes the board commits
   on main, starts the reviewer and merges. If you must stop (implementer step 9), tell the
   owner instead of reporting.
5. **Record Review.** In the main checkout, follow step 5 of `docs/process/orchestrator.md`:
   copy the Handoff section of the pull request into the task, set Review, commit
   `FS-NNN: Review (#N)` and push.
6. **Start the reviewer.** Use the Agent tool with `subagent_type: reviewer` and the prompt
   `Review pull request #N for FS-NNN following docs/process/reviewer.md. Round 1.`
7. **On the verdict:**
   - **Changes requested:** fix the findings yourself, following "Fix rounds" in
     `docs/process/implementer.md`, then resume the reviewer for the next round, with the head
     that the verdict reviewed.
   - **Approve, and CI green:** merge as in step 7 of `docs/process/orchestrator.md`; for a
     merge conflict, see step 8 below. Instead of agent worktrees, remove this session's
     worktree: `git worktree remove .claude/worktrees/FS-NNN`.
   - Or ask the owner if they prefer to leave the review to an orchestrator session.
8. **Where the protocols name a role that is not here.** This session is both the implementer
   and the orchestrator for this task. Wherever a protocol says to resume the implementer (red
   CI, quick Should fix points, a merge conflict), do the work yourself in the worktree. In
   particular:
   - **A merge conflict** (orchestrator.md step 7): in the worktree, run `git fetch origin`,
     merge origin/main into the branch, resolve the conflicts, run `cargo xtask check -q` and
     push. Then go back to item 1 of that step: the head has changed.
   - **The reviewer's post was blocked** by Claude Code's safety check: check the file the
     reviewer's report names with `cargo xtask deny-scan --file` and post it unchanged, as
     orchestrator.md says.
   - **One of this session's own posts was blocked** (a pull-request comment, implementer.md
     "Fix rounds", or a verdict it posts for the reviewer): do not retry and do not try another
     way. Tell the owner the file's path; the owner posts it or says how to go on.
