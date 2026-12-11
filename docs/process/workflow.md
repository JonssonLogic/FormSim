# Workflow

How work moves through FormSim: who does what, the task board, the life of a task, git, and
the definition of done. The role protocols give the step-by-step commands:

| Role | Protocol | Agent definition | Model and effort |
|---|---|---|---|
| Owner | – | – | – |
| Orchestrator | [orchestrator.md](orchestrator.md) | the main session | Opus 5.5, xhigh (max for preparation) |
| Implementer, tier A | [implementer.md](implementer.md) | `.claude/agents/implementer-a.md` | Opus 5.5, max |
| Implementer, tier B | [implementer.md](implementer.md) | `.claude/agents/implementer-b.md` | Sonnet 5.5, high |
| Implementer, tier C | [implementer.md](implementer.md) | `.claude/agents/implementer-c.md` | Haiku 5.5, high |
| Reviewer | [reviewer.md](reviewer.md) | `.claude/agents/reviewer.md` | Opus 5.5, xhigh |
| Verifier | [verifier.md](verifier.md) | `.claude/agents/verifier.md` | Opus 5.5, max |

Agents never use Fable (owner decision, 2026-12-11).

## Roles

- **Owner.** Sets priorities. Approves contract changes, ADRs marked `needs-owner`, scope and
  tolerances. Runs the milestone demos. Answers what STATUS.md lists under "Waiting for you".
- **Orchestrator.** One session at a time. Details tasks and theory chapters as the work comes
  within reach, and writes scaffolds. Claims tasks, starts implementers, reviewers and
  verifiers, merges, and keeps the board, STATUS.md and the [journal](journal.md). It is the
  only writer of task files.
- **Implementer.** Does one task in its own worktree and branch, test-first, and opens a pull
  request. It never edits task files, never merges and never starts subagents.
- **Reviewer.** Never the task's author. Reviews the pull request against the task, the theory
  chapter and the [review checklist](review-checklist.md), with the pr-review-toolkit agents,
  and posts the verdict on the pull request.
- **Verifier.** For tasks labelled `numerics`. Computes reference values in `tools/refcalc/`
  from the theory chapter, without reading the implementation.

## The task board

Tasks are Backlog.md files in `backlog/tasks/`, one per task. Read them with
`backlog task list --plain` and `backlog task FS-NNN --plain`; the owner's view is
`backlog browser`. Never edit a task file by hand.

**Only the orchestrator edits task files, and it changes existing tasks only on main.**
Implementers and reviewers read tasks but never run `backlog task edit` or
`backlog task create`. An existing task file therefore never changes on a task branch, so
merges never conflict on it, and the board on main is always current. Implementers hand their
plan and handoff note over in the pull-request body; the orchestrator copies the handoff note
into the task. The one exception: a batch of new tasks, such as a milestone's, may be written
on a task branch and reviewed in a pull request, because new files cannot conflict.

**Fields**

| Our field | Backlog.md |
|---|---|
| Tier, lane, flags | labels |
| Depends on | dependencies |
| Owned paths, contracts, theory links, interface signatures, pitfalls | description (from [templates/task.md](templates/task.md)) |
| Acceptance criteria, each with its source and tolerance | acceptance criteria |
| Definition of done | DoD items (the defaults below; items that do not apply are removed) |
| Handoff log | implementation notes, one entry per handoff ([templates/handoff.md](templates/handoff.md)) |
| Milestone | milestone (m-0 … m-7) |

**Labels**

- `tier-a`, `tier-b`, `tier-c`: who implements it (table above).
- `lane-*`: the work lane, roughly one crate or area.
- `numerics`: a verifier computes independent reference values for the review.
- `contract`: touches a contract (below); the merge waits for the owner.
- `needs-owner`: waits for the owner's decision. STATUS.md lists it under "Waiting for you".
- `local`: needs the owner's PC (SolidWorks or the private reference tools). Runs only in a
  "Local tasks" session.

**Statuses**

| Status | Meaning | Set by |
|---|---|---|
| To Do | Written, not yet ready | orchestrator |
| Ready | Meets the readiness rule below | orchestrator |
| In Progress | Claimed: an implementer works on its branch | orchestrator, in the claim commit |
| Review | Pull request open, handoff note recorded | orchestrator |
| Done | Merged | orchestrator |
| Blocked | Cannot go on. A note says `Blocked:` and why ([templates/handoff.md](templates/handoff.md)) | orchestrator |

**A task becomes Ready only when**

1. its dependencies are Done,
2. the theory sections it links exist (for numerics),
3. for tier B and C tasks, its scaffold with failing tests is merged, and
4. its description follows [templates/task.md](templates/task.md): owned paths, acceptance
   criteria with sources and tolerances, and the Definition of Done items that apply.

**Size:** one crate, and at most about 500 changed lines, not counting tests. Split bigger
work into several tasks.

## The life of a task

1. **Claim.** The orchestrator picks a Ready task, sets it In Progress with one commit on
   main that records the branch, and pushes. It pushes before it starts the implementer,
   because agent worktrees branch from main.
2. **Implement.** The implementer (agent by tier) works in its own worktree on
   `task/FS-NNN-slug`, test-first, until `cargo xtask check` passes. It opens a pull request
   whose body holds the acceptance evidence and the handoff note.
3. **Review.** The orchestrator records Review and the handoff note on main, waits for green
   CI, and starts the reviewer, plus the verifier for `numerics` tasks. The reviewer posts its
   verdict on the pull request.
4. **Fix rounds.** On "changes requested", the implementer is resumed with the findings, and
   the reviewer re-reviews the fix. After two rounds that both end in "changes requested", the
   next round goes to the next tier up (C → B → A). If tier A fails two rounds, the task
   becomes Blocked with `needs-owner`.
5. **Merge.** On "approve" and green CI, the orchestrator squash-merges, sets the task Done,
   regenerates STATUS.md and pushes. A `contract` task waits for the owner's approval first.
6. **Blocked.** An implementer that cannot go on reports BLOCKED with its question. The
   orchestrator answers it from the task or the theory chapter and resumes the implementer, or
   sets the task Blocked (with `needs-owner` when the owner must decide).

At most **3 implementers run in parallel**, and their owned paths must not overlap.

## Definition of done

The default DoD items of every task:

1. Acceptance tests pass, with the evidence in the pull request.
2. `cargo xtask check` is green.
3. No test deleted or weakened and no tolerance loosened without an ADR.
4. Public items documented; the theory chapter updated if a formula changed.
5. Handoff entry written in the implementation notes; follow-up work filed as new tasks.
6. CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes.
7. Student-facing errors are dialogs with cause and fix; UI strings are in the string table.

**A ticked item means it is met.** The orchestrator removes items that do not apply when it
writes the task (`backlog task edit FS-NNN --remove-dod <n>`). If the implementer finds another
item that does not apply, it says so in the pull-request body with the reason, and the
orchestrator removes it at merge time. Never tick an item that does not apply.

## Contracts and decisions

These are contracts. They change only through an ADR, a review and the owner's approval:

- the `.fsgeo` format;
- the `formsim-project.json` schema;
- the `.fsres` and `.fsstate` formats;
- the public APIs listed in ARCHITECTURE.md: `formsim-api` and, once released, the Python
  package.

Anything that changes a contract, the scope or a tolerance becomes an ADR in `docs/decisions/`
([templates/adr.md](templates/adr.md)) with "Needs owner: yes", and its task waits with
`needs-owner`. The owner's approval is recorded in the ADR and the task notes.

## Git

- **main** is protected by the ruleset "main: light safety net": no force pushes, no
  deletion, and a pull request merges only when the CI check "cargo xtask check" is green. The
  owner's account bypasses the ruleset, so the orchestrator can push board commits directly.
- **Direct pushes to main** are only for board bookkeeping: claim, Review, Done, Blocked and
  journal commits (task files, STATUS.md, the journal). Everything else goes through a pull
  request.
- **Branches:** `task/FS-NNN-slug` for tasks, `verify/FS-NNN-slug` for verifier reference
  values. The slug is two to four lowercase words.
- **Commit messages:** `FS-NNN: summary`, or `Journal: YYYY-MM-DD` for journal commits. Each
  ends with a trailer naming the model that wrote it, for example
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
- **Pull requests** use [the template](../../.github/pull_request_template.md). The body ends
  with `🤖 Generated with [Claude Code](https://claude.com/claude-code)`. Check it with
  `cargo xtask deny-scan --file <body file>` before posting.
- **Merges:** squash-merge only, with the subject `FS-NNN: <task title> (#N)` and a
  `Co-Authored-By` trailer for every model that wrote code in the branch.
- **Never** force-push, bypass the git hooks (`--no-verify`), merge with `gh pr merge --admin`,
  or rewrite main's history.
- **After a merge:** delete the remote branch, remove the worktree, and delete the local
  branches.

Every agent works through the owner's GitHub account. GitHub does not let an account approve
or request changes on its own pull request, so a review verdict is a comment review
(`gh pr review N --comment`) whose first line is `**Review verdict: approve.**` or
`**Review verdict: changes requested.**`.

## Worktrees

- Agents started with `isolation: worktree` get `.claude/worktrees/agent-<id>`, on a branch
  named `worktree-agent-<id>`, created from main. The implementer creates its task branch
  there.
- The orchestrator's own task work (M0 tasks, scaffolds, theory chapters) uses
  `git worktree add .claude/worktrees/FS-NNN -b task/FS-NNN-slug main`.
- Each worktree has its own `target/`; the first build in a new worktree takes a minute or
  two.
- The git hooks work in worktrees: they fall back to the main working tree's
  `formsim.local.toml`.

## Status, journal and issues

- **STATUS.md** is generated by `cargo xtask status` from the task files, the ADRs and
  `docs/research/papers-needed.md`. Its sections are Waiting for you, Blocked, In progress,
  Ready queue, Milestone progress and Recently done. The orchestrator commits it with every
  Done and journal commit; never edit it by hand.
- **[journal.md](journal.md)** has one dated entry per orchestrator session, newest first:
  what was started, merged and decided, problems, and next steps.
- **GitHub Issues** hold only bugs, ideas and numerics questions, from the issue templates.
  The orchestrator turns them into tasks with the `triage` skill. A pull request that fixes one
  says `Closes #N`.

## Windows notes

- Write and edit files with the Edit and Write tools. Python text mode and PowerShell
  `Set-Content` write CRLF or the ANSI code page, and `cargo xtask check` then fails on
  formatting.
- Run git, gh, cargo and backlog in the Bash tool (Git Bash), with POSIX syntax.

## Superpowers and FormSim

The Superpowers skills supply the general practice. Use test-driven-development,
systematic-debugging, verification-before-completion and receiving-code-review. Where a skill
and these documents differ, these documents win:

- The task is the specification. Do not brainstorm or write plan files: an implementer's plan
  goes into the pull-request body. Open design questions go to the owner.
- The orchestrator protocol is FormSim's version of subagent-driven-development: the board and
  the journal replace its ledger, and the reviewer protocol replaces its task review.
- A finished branch always becomes a pull request (never a local merge), and only the
  orchestrator merges, after review.
