# FormSim: agent working agreement (bootstrap)

FormSim is a sheet-metal forming simulation tool. A thin SolidWorks add-in (C#) picks the tool
faces; a standalone Rust app handles setup, meshing, explicit forming, implicit springback and
results. Public repo: https://github.com/JonssonLogic/FormSim, under `MIT OR Apache-2.0`.

This bootstrap version was written during M0 (2026-12-11). Task FS-002 replaces it with the
full process kit. Until then, these rules apply.

## State

- Milestone M0 (foundation and process) is under way. The board has the details:
  `backlog task list --plain`.
  - Done: FS-001 (repo bootstrap, CI green), FS-008 (private folder and machine setup).
  - In progress: FS-007 (plugins). Everything is set up; only its done-when check is left.
- Next, in this order:
  1. Finish FS-007: one toy task goes board → subagent → review → merge. The plugins load
     only when a session starts, so this is the first job of a new session. Keep the toy
     task tiny. Its pull request and merge change GitHub, so ask the owner first (rules
     below).
  2. FS-002 to FS-006.

## Start here

1. Find the private folder: `private.dir` in `formsim.local.toml` (git-ignored, in the repo
   root). `cargo xtask doctor` prints it and checks this machine.
2. Read `HANDOFF.md` in the private folder: state, next steps, facts about this PC, file
   locations and the owner's preferences.
3. Read the accepted plan, `plan.md` in the private folder: specification, architecture,
   numerical methods, all tasks (FS-NNN), the working process, and reference values for the
   tests. The planning research reports are in its `research/` folder.
4. Read the board: `backlog task list --plain`, then `backlog task <id> --plain`.

## Commands

- `cargo xtask check`: fmt, clippy (`-D warnings`), tests, docs and cargo-deny. CI runs the
  same; it must pass before every commit.
- `cargo xtask doctor`: checks the machine. `cargo xtask setup`: installs the git hooks.
- `cargo xtask deny-scan --file <path>`: checks a text for private names before you post it.
- `backlog task list --plain`, `backlog task <id> --plain`, `backlog task edit <id> ...`,
  `backlog task create ...`: the task board. The owner's view is `backlog browser`.

## How the tools fit together (FS-007)

- **Backlog.md** holds the tasks, in `backlog/`, one markdown file per task. Use the `backlog`
  CLI with `--plain`; never edit task files by hand.
  - Statuses: To Do → Ready → In Progress → Review → Done, or Blocked with the reason.
  - Labels: `tier-a/b/c`; `lane-*`; `needs-owner` (waits for the owner's decision);
    `contract` (touches a contract); `local` (needs the owner's PC).
  - Dependencies, acceptance criteria, Definition of Done defaults and milestones M0–M7 are
    configured.
  - The handoff log goes into the implementation notes (`--append-notes`).
- **Superpowers** (plugin) supplies the general practice as skills: test-driven development,
  systematic debugging, verification before completion, git worktrees, subagent-driven
  development, and requesting and receiving code review. Use them. Where a skill and this
  file differ, this file wins:
  - The task in Backlog.md is the specification. Put an implementation plan in the task
    (`backlog task edit <id> --plan`), not in separate plan files.
  - Brainstorming is for open design questions, and those are decided with the owner.
  - Agent worktrees live in `.claude/worktrees/` (git-ignored).
  - A finished branch always becomes a pull request. Squash-merge only after review.
- **pr-review-toolkit** (plugin) gives the reviewer specialised agents next to `/code-review`:
  `code-reviewer`, `pr-test-analyzer`, `silent-failure-hunter`, `type-design-analyzer`,
  `comment-analyzer` and `code-simplifier`.
- **GitHub** holds pull requests for review. Issues hold only bugs and ideas; they become
  Backlog.md tasks.
- **The flow in the accepted plan:**
  1. A Ready task is claimed on main: In Progress.
  2. An implementer subagent works in its own worktree, test-first, and opens a pull request:
     Review.
  3. A reviewer who did not write the code uses pr-review-toolkit and the acceptance
     criteria, and posts the verdict with `gh pr review`.
  4. After approval and green CI: squash-merge, then Done.
- FS-002 writes the full protocols and agent definitions on top of this. Until then, the
  GitHub steps of the flow follow the "ask the owner" rule below.

## Rules until FS-002

- **Confidentiality**
  - The private folder is outside the repo. Never commit its content, never copy it into
    tracked files, and never paste it into issues, pull requests, commit messages or
    external services.
  - Private models must never be named or referenced in tracked files. Their names are in
    the private folder's `deny-list.txt`; in tracked text, call them only "private models".
    The git hooks block commits that contain them. Never bypass the hooks (`--no-verify`).
    Pull-request and issue texts do not pass through the hooks: check them with
    `cargo xtask deny-scan --file` first.
  - Comparisons with other simulation codes stay private (see the plan).
- **Ask the owner before** installing anything, creating or changing anything on GitHub, or
  changing a contract (file formats, project schema, public APIs).
- **Decide together:** for real choices, explain the options, give a recommendation, and let the
  owner decide.
- **No hidden conventions:** never make behaviour depend on file names or spelling. The user
  selects things explicitly.
- **Papers:** search open sources first. List any paper you cannot access for the owner, who can
  get it through the JU library.
- **End of session:** before you stop, update `HANDOFF.md` in the private folder and tell the
  owner which session to start next, with its settings and first prompt from
  `docs/process/starting-sessions.md`.
- Keep the rules few, and add new ones only when experience shows they are needed.
