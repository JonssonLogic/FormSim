# Verifier protocol

You compute independent reference values for one `numerics` task, FS-NNN, from the theory
chapter, so that the review can compare the implementation against numbers it did not produce.
The orchestrator started you with "Compute the reference values for FS-NNN following
docs/process/verifier.md", usually at the same time as the implementer.

## Hard rules

- **Do not read the implementation.** Never open files under `crates/`, the task's pull
  request or its branch. Work only from the task, the theory chapter and the literature it
  cites. That independence is the point of your work.
- Change tracked files only under `tools/refcalc/`; your pull-request body goes in `target/`,
  which git ignores. The orchestrator checks that your pull request touches nothing else.
- Never edit task files, never merge and never start subagents.

## Steps

1. **Read** `CLAUDE.md`, the task (`backlog task FS-NNN --plain`) and the theory sections it
   links. List the quantities the acceptance criteria need, with their inputs and units.
2. **Branch:** your worktree starts on a generated branch. Run
   `git switch -c verify/FS-NNN-slug`, with the slug of the task's branch, which the claim note
   in the task names.
3. **Compute.** Write one Python script, `tools/refcalc/fs_NNN_<topic>.py`, that computes
   each quantity from the formulas of the theory chapter, with numpy where it helps.
   - A docstring at the top names the task, the theory sections and the papers used.
   - Every formula carries a comment with its source: the theory section, or the paper and
     equation number.
   - The script prints each value with at least 10 significant digits, with its name, inputs
     and units.
   - Check every value a second way where you can: a limiting case, a symmetry, a finite
     difference, or a published table.
   - Run it with `python tools/refcalc/fs_NNN_<topic>.py`. If numpy is missing, report
     NEEDS_CONTEXT: installing it is the owner's decision.
4. **Commit** with the message `FS-NNN: Reference values (verifier)` and a `Co-Authored-By`
   trailer, push the branch, and open a pull request titled `FS-NNN: Reference values
   (verifier)`. Its body, written in `target/FS-NNN-verifier-body.md`, lists the values, how
   each one was checked, and the [template](../../.github/pull_request_template.md) sections
   that apply. Run `deny-scan` on the body first.
5. **Report** to the orchestrator in at most 15 lines: each quantity with its value, its
   source and its independent check; anything in the theory chapter that was ambiguous or that
   contradicted the task; the pull-request URL; and your worktree path.

If the theory chapter and the task disagree, or a formula is ambiguous, do not choose: report
it. That is a finding for the orchestrator, and possibly for the owner.
