# FormSim: agent working agreement (bootstrap)

FormSim is a sheet-metal forming simulation tool. A thin SolidWorks add-in (C#) picks the tool
faces; a standalone Rust app handles setup, meshing, explicit forming, implicit springback and
results. It will be a public repo under `MIT OR Apache-2.0`.

This bootstrap version was written at the end of the planning session on 2026-12-11.
Task FS-002 replaces it with the full process kit. Until then, these rules apply.

## State

- Planning is finished and the owner has accepted the plan. Implementation has not started.
- Next: milestone M0 (foundation and process), in this order:
  1. FS-001: repo bootstrap.
  2. FS-007: plugins.
  3. FS-008: private folder and machine setup.
  4. FS-002 to FS-006.

## Start here

1. Read `_private/HANDOFF.md`: state, first steps, the questions to ask the owner first, and
   facts about this PC.
2. Read the accepted plan, `_private/plan.md`: specification, architecture, numerical methods,
   all tasks (FS-NNN), the working process, and reference values for the tests.
3. The planning research reports are in `_private/research/`.

## Rules until FS-002

- **Confidentiality**
  - `_private/` is git-ignored. Never commit it, never copy its content into tracked files, and
    never paste it into issues, pull requests, commit messages or external services.
  - Private models must never be named or referenced in tracked files. Their names are listed
    in `_private/deny-list.txt`; in tracked text, call them only "private models".
  - Comparisons with other simulation codes stay private (see the plan).
- **Ask the owner before** installing anything, creating or changing anything on GitHub, or
  changing a contract (file formats, project schema, public APIs).
- **Decide together:** for real choices, explain the options, give a recommendation, and let the
  owner decide.
- **No hidden conventions:** never make behaviour depend on file names or spelling. The user
  selects things explicitly.
- **Papers:** search open sources first. List any paper you cannot access for the owner, who can
  get it through the JU library.
- **End of session:** before you stop, tell the owner which session to start next, with its
  settings and first prompt from `docs/process/starting-sessions.md`.
- Keep the rules few, and add new ones only when experience shows they are needed.
