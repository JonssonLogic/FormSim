# Starting a FormSim session

For the owner. This guide says which model, effort level and permission mode to pick, and what
to type first, when you start a Claude Code session on FormSim. Every session ends by naming the
next one from this guide; CLAUDE.md asks it to.

Updated on 2026-12-12 with the process kit (FS-002).

## Setting up a session

Start every session in the repository's root folder, so that CLAUDE.md and the project settings
load.

In VS Code, all three settings are at the bottom of the prompt box:

- Click the model name to choose the model and its effort level.
- Click the mode name to choose the permission mode.

In a terminal, use `/model`, `/effort`, and Shift+Tab for the mode.

Your choices can carry over to the next session, except effort **max**, which lasts for one
session only. Check all three before you type the first prompt. During a session, the session
tells you when the work ahead needs a different effort level, and when you can go lower to save
usage.

### Model

- **Opus 5.5** for every session you start, except status checks.
- **Sonnet 5.5** for status checks.
- **Fable 5.2** only if you choose it yourself for a session on the hardest numerics, where
  your subscription includes it. The agents that sessions start never use Fable (your
  decision, 2026-12-11).

### Effort

Effort is how much the model thinks before it acts. Higher effort is more thorough, but slower,
and it uses your usage allowance faster.

- **xhigh** is the everyday level. Choose it once for Opus 5.5 and it is remembered.
- **max** is for work where a mistake would be copied into later work:
  - documents that cheaper models follow: process, specification, contracts, theory chapters
    and task descriptions
  - hard numerical debugging

  Choose it again in each such session.
- **medium** is enough for status checks.

### Permission mode

- **Auto** is for most sessions, and new sessions normally start in it. Routine steps go ahead
  without asking, and a separate check blocks risky actions. Routine GitHub work goes ahead
  too (your decision, 2026-12-11). CLAUDE.md still makes the session ask you before it
  installs anything, changes a contract, settles an ADR that needs you, changes repository
  settings, makes a release or a tag, force-pushes, or deletes anything except merged task
  branches.
- **Manual** (called `default` in the terminal) is for when you want to approve each command,
  for example while the session registers the SolidWorks add-in.
- **Plan** is for status checks and planning discussions. The session reads, asks and proposes,
  but edits no files until you accept its plan.
  - It is not a hard lock: a shell command run while planning can still change files.
  - Never use it for a session that should write files.

## Which session to start

| Session | When | Model | Effort | Mode | Prompt |
|---|---|---|---|---|---|
| M0 documents | Until M0's documents are done: FS-003, FS-004, FS-006, and FS-005's task description so that it becomes Ready | Opus 5.5 | max | Auto | [2](#2-m0-documents) |
| Work | Run the ready tasks; in M0, FS-005 (formsim-core) once it is Ready | Opus 5.5 | xhigh | Auto | [3](#3-work) |
| Preparation | Before a lane or milestone starts: theory chapters, task descriptions, scaffolds | Opus 5.5 | max | Auto | [4](#4-preparation) |
| Local tasks | Tasks that need SolidWorks or the private reference tools on your PC | Opus 5.5 | xhigh | Manual | [5](#5-local-tasks) |
| Your decisions | When STATUS.md lists items waiting for you | Opus 5.5 | xhigh | Auto | [6](#6-your-decisions) |
| Milestone demo | When a milestone is done | Opus 5.5 | xhigh | Auto | [7](#7-milestone-demo) |
| Status check | Any time | Sonnet 5.5 | medium | Plan | [8](#8-status-check) |
| New phase | Planning a new feature or phase | Opus 5.5 | max | Plan | [9](#9-new-phase) |
| Continue | After a break, a usage limit or a crash | Same as the interrupted session | | | [10](#10-continue) |

## Prompts

### 1. M0 setup

Done (FS-001, FS-007 and FS-008, 2026-12-11).

### 2. M0 documents

```text
Continue M0: read the top entry of docs/process/journal.md and HANDOFF.md, then carry on with M0's document tasks on the board (FS-003, FS-004, FS-006, and FS-005's task description so that it becomes Ready).
```

### 3. Work

```text
Run orchestrator cycles following docs/process/orchestrator.md while there are ready tasks and nothing needs me. Then write the journal entry and stop.
```

To steer it, add a line such as `Focus on the material lane.` or `Only FS-203 and FS-204.`

### 4. Preparation

```text
Prepare <milestone or lane> following "Preparation work" in docs/process/orchestrator.md: theory chapters, task descriptions and scaffolds, so that its tasks become ready. Ask me about anything that needs my decision.
```

For the hardest numerics (the shell element, return mapping, contact), you may choose Fable 5.2
for this session yourself.

### 5. Local tasks

```text
I'm at my PC with SolidWorks available. Run the ready tasks labelled local, following docs/process/orchestrator.md.
```

To do one task yourself in an interactive session, type `/take-task FS-NNN`.

If the tasks need the private reference tools, connect the licence VPN first.

### 6. Your decisions

```text
Go through everything that waits for me: decisions marked needs-owner, papers to fetch and open questions. Take one at a time: explain the options, give your recommendation and record my decision.
```

### 7. Milestone demo

```text
Walk me through the demo for milestone M<n> in docs/validation/. Run each step, show me the results and the checks, and list what needs my approval.
```

### 8. Status check

```text
Give me the status: what is done since the last journal entry, what is in progress or blocked, and what waits for me. Don't change anything.
```

### 9. New phase

```text
I want to plan <feature or phase>. Read the plan and the current state first, then ask me questions before you propose anything. Don't change any files until I accept the plan.
```

### 10. Continue

```text
Continue where the last session stopped. Read the top entry of docs/process/journal.md and HANDOFF.md, tell me the state in a few lines, then carry on.
```

## Good habits

- Run one work session at a time. A status check can run beside it, because it only reads.
- Prefer several shorter sessions to one long one. Start a new session after a milestone, after
  a large merge, or once a session's conversation has been summarized. A fresh context gives
  better work, and the journal and handoff notes carry the state over.
- When a session stops, it names the next session. Check its suggestion against the table above.

## Agents that sessions start

Work and preparation sessions start agents for single tasks, reviews and reference values. The
model and effort of those agents come from the `model` and `effort` fields of their definition
files in `.claude/agents/`, not from your session settings. Decided on 2026-12-11:

| Agent | Model | Effort |
|---|---|---|
| implementer-a | Opus 5.5 | max |
| implementer-b | Sonnet 5.5 | high |
| implementer-c | Haiku 5.5 | high |
| reviewer | Opus 5.5 | xhigh |
| verifier | Opus 5.5 | max |

Agents never use Fable. At most 3 implementers run in parallel.
