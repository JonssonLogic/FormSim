---
name: triage
description: Turn new FormSim GitHub issues (bug reports, ideas, numerics questions) into Backlog.md tasks. The orchestrator runs it at the start of a session; also use it when the owner asks to go through the issues.
---

# Triage the GitHub issues

1. **List the open issues:**

   ```text
   gh issue list --state open --limit 50 --json number,title,labels,url
   ```

2. **Find the new ones.** An issue already has a task if a task file mentions its URL:

   ```text
   grep -rlE "FormSim/issues/<N>([^0-9]|$)" backlog/
   ```

3. **Read each new issue** (`gh issue view <N>`). If it contains a private name, private model
   data or a comparison with another simulation code, copy nothing from it. Tell the owner
   instead, because the issue itself may need editing.
4. **Create a task** on main for each new issue, following `docs/process/templates/task.md` as
   far as the issue allows. The first line of the description is
   `**Issue:** <the issue URL>`.
   - **Bug** (GitHub label `bug`): status To Do, a tier and a lane. The first acceptance
     criterion is a test that reproduces the bug.
   - **Idea** (label `enhancement`): status To Do with `needs-owner`. The owner decides whether
     it enters the scope.
   - **Numerics question** (label `question`): status To Do with `tier-a`, `numerics` and the
     lane. The answer goes into the theory chapter, through a pull request.
5. **Commit** the new task files with the session's next board commit.
   Do not comment on, label or close issues: a pull request that fixes one closes it with
   `Closes #N`.
6. **Report** the new tasks to the owner in the session summary.
