---
name: handoff
description: Write a FormSim handoff. With a task ID, a handoff note for that task in the board's format (docs/process/templates/handoff.md). Without one, the end-of-session handoff: the journal entry, STATUS.md, HANDOFF.md in the private folder, and the next session for the owner. Use when a task changes hands or a session ends.
argument-hint: "[FS-NNN]"
---

# Handoff $ARGUMENTS

## With a task ID: a task handoff note

1. Collect the facts: what was done, the current state (which tests pass and which do not),
   next steps and follow-up work, open questions, and the commands to reproduce. Take them
   from the pull request's Handoff section (`gh pr view N`) or from this session's own work.
2. Write one note in the format of `docs/process/templates/handoff.md`.
3. Where it goes depends on your role:
   - **Implementer:** put it in the Handoff section of your pull-request body. Never edit task
     files.
   - **Orchestrator, or a manual session doing its board steps:** save the note in a file and
     append it on main with `backlog task edit FS-NNN --append-notes "$(cat <file>)"`. Then
     commit and push it with the board commit of the step you are in.

## Without a task ID: end of session

1. **Journal.** Add an entry at the top of `docs/process/journal.md`:
   - the date and the session (model, role);
   - what was started, merged and decided;
   - problems;
   - next steps.

   The journal is public: no private names, no comparisons with other codes, and no local
   paths.
2. **Board.** Check that every task this session touched has its final status and a note.
   File follow-up work as new tasks.
3. **Commit.** Run `cargo xtask status`, then commit `Journal: YYYY-MM-DD` (the journal,
   STATUS.md and any task files) and push.
4. **Private handoff** (on the owner's machine, where `cargo xtask doctor` finds the private
   folder). Update `HANDOFF.md` in the private folder: the state, the next steps in order, decisions taken, facts learned about the
   machine, and anything private the journal must not hold. `cargo xtask doctor` prints where
   the private folder is.
5. **Next session.** Tell the owner which session to start next, from
   `docs/process/starting-sessions.md`: its model, effort, permission mode and first prompt.
