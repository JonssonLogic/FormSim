# FormSim: working agreement

FormSim is a sheet-metal forming simulation tool. A thin SolidWorks add-in (C#) picks the tool
faces; a standalone Rust app does setup, meshing, explicit forming, implicit springback and
results. Public repository: https://github.com/JonssonLogic/FormSim, licensed
`MIT OR Apache-2.0`.

Every session and every agent reads this file. The details are in `docs/process/`, starting
with [workflow.md](docs/process/workflow.md).

## Confidentiality: read first

- **The private folder** holds what must never enter the repository. Its path is `private.dir`
  in the git-ignored `formsim.local.toml`, and `cargo xtask doctor` prints it. Never commit
  its content, never copy it into tracked files, and never paste it into issues, pull
  requests, commit messages or external services.
- **Private models** are never named or referenced in tracked files; in tracked text, call
  them "private models". Their names are in the private folder's `deny-list.txt`, and the git
  hooks block commits that contain them. Never bypass the hooks (`--no-verify`).
- **Texts that skip the hooks:** pull-request bodies, review comments and issue texts do not
  pass through git. Check them first with `cargo xtask deny-scan --file <file>`.
- **Comparisons with other simulation codes** stay in the private folder. Public validation
  uses published benchmarks and analytical solutions only.

## Roles

| Role | Protocol | Agent | Model, effort |
|---|---|---|---|
| Orchestrator (the main session) | [orchestrator.md](docs/process/orchestrator.md) | – | Opus 5.5, effort per [starting-sessions.md](docs/process/starting-sessions.md) |
| Implementer, by tier label | [implementer.md](docs/process/implementer.md) | `implementer-a`, `-b`, `-c` | Opus max, Sonnet high, Haiku high |
| Reviewer | [reviewer.md](docs/process/reviewer.md) | `reviewer` | Opus 5.5, xhigh |
| Verifier (tasks labelled `numerics`) | [verifier.md](docs/process/verifier.md) | `verifier` | Opus 5.5, max |

At most 3 implementers run in parallel. Agents never use Fable. The owner sets priorities,
approves contracts, ADRs and milestone demos, and answers what STATUS.md lists under "Waiting
for you".

## Start of a session

- **Orchestrator:** read the top entry of `docs/process/journal.md`. On the owner's machine
  (where `cargo xtask doctor` finds the private folder), also read `HANDOFF.md` in the private
  folder. Then follow "Start of a session" in orchestrator.md.
- **Agents:** your instructions name your protocol; follow it.
- **The board:** `backlog task list --plain`, and for one task `backlog task FS-NNN --plain`.
  STATUS.md summarises it.

## Rules

- **Ask the owner before:**
  - installing anything;
  - changing a contract (file formats, the project schema, public APIs);
  - settling an ADR marked "Needs owner" (scope, tolerances);
  - changing repository settings, making releases or tags, force-pushing, or deleting
    anything except merged task branches.
- **Routine GitHub work needs no question** (owner decision, 2026-12-11). Routine work is:
  - pushing board commits to main (task files, STATUS.md and the journal; see
    [workflow.md](docs/process/workflow.md));
  - pushing task branches, opening pull requests and commenting on them;
  - posting review verdicts, including a verdict or comment that Claude Code's safety check
    kept an agent from posting: the orchestrator posts the agent's file unchanged (owner
    decision, 2026-12-12);
  - squash-merging after green CI and an approving review;
  - deleting merged task branches.

  Every other change to main goes through a pull request.
- **Decide together:** for real choices, explain the options, give a recommendation, and let
  the owner decide.
- **Effort level** (the orchestrator and `/take-task` sessions; agents only report): only the
  owner can change the session's model and effort. Before a stretch of work that needs a
  higher level, tell the owner to switch, and why; tell them too when the rest of the session
  can go lower and save usage. The levels are in `docs/process/starting-sessions.md` (owner
  request, 2026-12-12).
- **No hidden conventions:** never make behaviour depend on file names or spelling. The user
  selects things explicitly.
- **The task is the specification.**
  - Only the orchestrator edits task files.
  - Reference values come from the task, the theory chapter or the verifier, never from the
    code's own output.
  - Never delete or weaken a test, or loosen a tolerance, without an ADR.
- **Papers:** search open sources first. For a paper you cannot access, add a row
  `| <citation, DOI> | <why> | FS-NNN | needed |` to `docs/research/papers-needed.md`, so that
  the owner can fetch it through the JU library. STATUS.md lists the rows marked `needed`.
- **Windows:** write files with the Edit and Write tools, not with Python or PowerShell (line
  endings). Run git, gh, cargo and backlog in the Bash tool.
- **End of session** (the orchestrator and `/take-task` sessions; agents only report): write
  the journal entry, run `cargo xtask status`, commit and push. On the owner's machine, also
  update `HANDOFF.md` in the private folder, and tell the owner which session to start next,
  with its settings and first prompt from `docs/process/starting-sessions.md`. The `handoff`
  skill lists the steps.
- Keep the rules few. Add a rule only when experience shows it is needed.

## Superpowers and FormSim's skills

The Superpowers plugin supplies the general practice: test-driven-development,
systematic-debugging, verification-before-completion and receiving-code-review. Use them.
Where a skill and FormSim's documents differ, the documents win:

- The task is the specification. Agents do not brainstorm or write plan files: an
  implementer's plan goes in the pull-request body. Open design questions go to the owner, and
  brainstorming is for sessions with the owner.
- The orchestrator protocol replaces subagent-driven-development, and the reviewer protocol
  replaces its task review.
- A finished branch always becomes a pull request, and only the orchestrator merges.

FormSim's own skills: `/take-task FS-NNN` (implement one task in an interactive session),
`handoff` (task notes and the end of a session) and `triage` (GitHub issues into tasks).

## Commands

- `cargo xtask check`: fmt, clippy (`-D warnings`), tests, docs and cargo-deny. CI runs the
  same, and it must pass before every commit. With `-q`, a passing step prints one line and a
  failing step its output in full; agents use `cargo xtask check -q`.
- `cargo xtask status`: regenerates STATUS.md (`--check` tests that it is current).
- `cargo xtask doctor`: checks this machine. `cargo xtask setup`: installs the git hooks.
- `cargo xtask deny-scan --file <path>`: checks a text for private names before you post it.
- `backlog task list --plain`, `backlog task FS-NNN --plain`: the board. The owner's view is
  `backlog browser`.

## Where things are

| Path | Content |
|---|---|
| `docs/process/` | Workflow, protocols, review checklist, templates, journal, session guide, developer setup |
| `backlog/` | The task board (Backlog.md) |
| `STATUS.md` | The generated status summary |
| `SPEC.md` | Version 1's requirements, with IDs that tasks and tests name |
| `ARCHITECTURE.md` | Components, data flow, contracts, threads and determinism, errors, performance |
| `docs/decisions/` | ADRs |
| `docs/theory/` | The implementers' theory manual |
| `docs/research/` | Public research notes, literature list, papers needed |
| `.claude/agents/`, `.claude/skills/` | Agent definitions and FormSim's skills |
| `crates/`, `xtask/` | The Rust workspace and the development tasks |
| `tools/refcalc/` | The verifier's reference-value scripts |
