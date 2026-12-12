# Orchestrator journal

One entry per orchestrator session, newest first. A new orchestrator session reads the top
entry before anything else ([orchestrator.md](orchestrator.md)). The journal is public: no
private names, no comparisons with other simulation codes, and no local paths.

Each entry gives the date and the session, then: started, merged, decided, problems and next
steps.

## 2026-12-12 · M0 documents session, continued (Opus 5.5)

- **Done:** FS-002 (process kit) and FS-010, its dry run.
- **Merged:**
  - #2, the process kit, after three review rounds.
  - #3, FS-010's scaffold, and #4, its implementation, two review rounds each. implementer-b
    (Sonnet 5.5) finished the task from the documents alone, which meets FS-002's acceptance
    criterion.
  - #5, the fixes the dry run showed, after two review rounds:
    - agents run `cargo xtask check -q`;
    - scaffold tests must fail the likeliest wrong implementation;
    - `/reload-plugins` when agent definitions are stale;
    - the Windows `cmd` traps;
    - the effort-level rule.
- **Created:** FS-011 to FS-015, follow-ups from the reviews. FS-012 and FS-014 wait for the
  owner. FS-011 and FS-013 need a scaffold before they are Ready.
- **Decided by the owner:** the session tells the owner when to switch the effort level, to
  save usage or to get the best quality where it matters (CLAUDE.md, "Effort level").
- **Problems:**
  - The project agents were unknown to the Agent tool after #2 merged, until the owner typed
    `/reload-plugins`.
  - The usage limit stopped both review agents of #2, and later paused the session. The
    agents were resumed with their context after the reset.
  - The first scaffold's tests also passed a plausible wrong implementation. The reviewer
    caught it, and the scaffold rule now asks for it.
  - In tests, `cmd /C` keeps spaces before `&` and redirections in `echo` text, and
    `set /p` exits with code 1. workflow.md now says how to write both.
- **Next:** a new M0 documents session at max effort: FS-003, FS-004, FS-006, and FS-005's
  task description so that it becomes Ready; FS-015 too if there is room. Then FS-005 in a
  Work session at xhigh.

## 2026-12-11 · M0 documents session (Opus 5.5)

- **Done:** FS-007 (plugins). Its done-when check, a toy task through board, subagent, review
  and merge, was met with FS-009.
- **Merged:** #1, FS-009, a toy task: `formsim --version`. It took one review round, because
  the first version panicked on arguments that are not valid Unicode.
- **Started:** FS-002 (process kit), on `task/FS-002-process-kit`.
- **Decided by the owner:**
  - Routine GitHub work for board tasks needs no question.
  - The ruleset "main: light safety net" is applied to main.
  - The orchestrator commits STATUS.md.
  - The agents' models and effort are as in [workflow.md](workflow.md), and agents never use
    Fable.
- **Decided by the orchestrator:** only the orchestrator edits task files, and it changes
  existing ones only on main. Implementers hand over through the pull-request body.
- **Problems:**
  - The plugins had not loaded, because they were installed for another folder. A
    project-scope install fixed it; [dev-setup.md](dev-setup.md) now says how.
  - The review found an acceptance criterion that the implementer's tests had missed. The
    reviewer protocol now asks for edge-case tests of every "any input" claim.
- **Confirmed by the owner on 2026-12-12:** the process kit goes a little beyond the
  decisions above.
  - Board commits also cover Review, Blocked, Ready, task creation and "Waiting for the
    owner", and implementers comment on their own pull requests.
  - The verifier starts at the claim, so its values are ready when the review starts.
  - The optional sprint workflow of the plan is left out for now.
  - The agents' models are pinned to the 5.5 versions, so a new model version changes nothing
    until the owner decides.
  - The issue templates use GitHub's existing labels `enhancement` and `question`.
- **Decided by the owner on 2026-12-12:** when Claude Code's safety check blocks an agent's
  review verdict or pull-request comment, the agent reports the file and the orchestrator posts
  it unchanged. (It happened once in FS-002's review.)
- **Next:** FS-002's dry run (a Sonnet implementer following only these documents), then
  FS-003 to FS-006.

## 2026-12-11 · M0 setup session (Opus 5.5)

- **Done:** FS-001 (repository bootstrap; CI green) and FS-008 (private folder and machine
  setup).
- **Started:** FS-007. The plugins are enabled and Backlog.md is configured.
- **Next:** FS-007's toy run, then FS-002 to FS-006.
