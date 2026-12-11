# Handoff note template

A handoff note tells the next person or agent where a task stands. Each note is one entry in
the task's implementation notes. The orchestrator writes it, usually by copying the Handoff
section of the pull request into a file and running
`backlog task edit FS-NNN --append-notes "$(cat <file>)"`.

## Format

One paragraph, with the fields in this order and separated by " · ":

```text
<YYYY-MM-DD> · <model, and role if not the implementer> · <what was done> · <current state> · <next steps and follow-up work> · <open questions> · <commands to reproduce>
```

- **What was done:** the change in one or two sentences; name the key functions or files.
- **Current state:** what passes, what does not, and what is left. Name the tests.
- **Next steps and follow-up work:** anything that should become a new task; the orchestrator
  files it.
- **Open questions:** write "none" if there are none.
- **Commands to reproduce:** the exact commands, for example
  `cargo test -p formsim-material yld89`.

## Example

```text
2026-12-14 · Sonnet 5.5 · Hill48 yield function and its gradient in formsim-material (hill48.rs), calibrated from r-values and from stresses · all 9 acceptance tests pass, including the Appendix A ratios to 1e-6; cargo xtask check green · follow-up: Hill48 from stresses needs a test with r-values computed back (new task suggested) · none · cargo test -p formsim-material hill48
```

## Other notes in the task

Besides handoff notes, the orchestrator writes:

- **claim notes:** `<date> · <model> (orchestrator) · Claimed. Branch: task/FS-NNN-slug. Agent: implementer-b.`
  STATUS.md shows the branch of the last such note;
- **blocked notes:** `<date> · <model> (orchestrator) · Blocked: <what blocks the task and what would unblock it>`.
  STATUS.md shows the text after `Blocked:` of the last such note;
- **review notes**, when a verdict changes the plan, for example after a tier escalation.
