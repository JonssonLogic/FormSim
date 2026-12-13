# Orchestrator journal

One entry per orchestrator session, newest first. A new orchestrator session reads the top
entry before anything else ([orchestrator.md](orchestrator.md)). The journal is public: no
private names, no comparisons with other simulation codes, and no local paths.

Each entry gives the date and the session, then: started, merged, decided, problems and next
steps.

## 2026-12-13 · Your decisions session (Opus 5.5)

- **Decided by the owner,** one at a time with the options and a recommendation:
  - #6 (FS-003): SPEC.md, ARCHITECTURE.md and ADR-0001 to ADR-0008 approved.
    - BSL-1.0 is allowed for any crate. The three data licences are allowed only as exceptions
      for `epaint_default_fonts` and `webpki-roots`.
    - The mass-scaling target is a step before the time-step factor.
    - The rest is accepted as written.
  - FS-105 builds the plain Belytschko–Tsay element in M1. FS-211 adds the
    Belytschko–Wong–Chiang correction in M2.
  - FS-012: quiet mode writes each step's output to files as it arrives. Tier C; it needs a
    scaffold.
  - FS-014: a second ruleset on main without bypass, "main: no force push or deletion"; no
    pre-push hook. Done. FS-016 gets a criterion for workflow.md's Git section.
  - #7's round 1, each noted in an ADR:
    - A: M1's hourglass control is that of Belytschko, Lin and Tsay (1984), with their rate
      correction for warped elements. Belytschko and Leviathan's (1994) physical
      stabilization replaces it in M2 (FS-211). ADR-0006.
    - B: FS-106 searches through FS-107's bounding-volume hierarchy, with t0/2 and no
      damping or friction in M1. ADR-0008.
    - C: the element frame serves as the material frame in M1, and FS-207 brings M2's frame.
      ADR-0005.
  - #7's round 2: elastic moduli in M1's hourglass control. ADR-0006 also records the
    conjugate moments that equilibrium needs, which the 1984 paper lacks.
  - Lists the owner asks for go in full in the final reply, never only between tool calls.
- **Merged:**
  - #6, FS-003, with the ADRs Accepted, after rounds 4 and 5 reviewed the owner's decisions
    (both approve). FS-005 is Ready.
  - #7, FS-004, the M1 theory chapters (06fa15a), after three review rounds.
    - Round 1 requested changes: the O-grid counts were rounded half to even, the stability
      claim failed for a single free element, explicit.md had no reference values, and three
      points needed the owner (A to C above).
    - The fix round confirmed the w-mode hourglass constant against the 1984 paper (t³, no
      A). It also found a sign error in that paper's equation B.10 and added the conjugate
      moments.
    - Rounds 2 and 3 approved. The reference script now fails on the old rounding, and it
      checks material.md's tolerance at the edges of the convergence criterion.
- **Papers:** the owner fetched Belytschko, Lin and Tsay (1984), Belytschko, Wong and Chiang
  (1992) and Belytschko and Leviathan (1994). Belytschko and Leviathan say that the choice of
  moduli for their stabilizing forces has not been studied completely, and that in their
  plastic test the elastic modulus made little difference.
- **Written:** FS-006's notes for the M1 tasks. They cover FS-105's hourglass details and
  verifier values, FS-106's contact rules and the single-element time-step factor of 0.79,
  the material frame, the SPEC defaults for FS-101, FS-104's tolerance and FS-211.
- **Problems:**
  - The paper list was first given only between tool calls, where the owner could not see it.
  - The reference script's precision changes inside `mp.diff` made the derivative zero. The
    precision is now set once.
- **Next:**
  1. FS-005 in a Work session at xhigh.
  2. FS-006, the tasks for M1 and M2, in a Preparation session at max. Its notes list what
     the chapters' review rounds added.
  3. Papers still to fetch: NUMISHEET'96, NUMISHEET'93 and ISO 12004-2:2021, none of them
     needed before M2.

## 2026-12-12 · M0 documents session, part 3 (Opus 5.5)

- **Started,** each through a pull request and a reviewer:
  - FS-003 (#6): SPEC.md, ARCHITECTURE.md, ADR-0001 to ADR-0008 and the public research
    notes under `docs/research/`. Three review rounds: changes requested (the licence list
    and a missing performance budget), then approve twice. It holds contracts, so it waits
    for the owner.
  - FS-004 (#7): the theory chapters for M1 (material, shell, explicit time loop, geometry
    and mesh), and `tools/refcalc/fs_004_theory_m1.py`, which computes every reference value
    in them two ways. In review: the weekly usage limit stopped the reviewer's first round,
    so a new reviewer starts it again after the reset.
- **Merged:** #8, FS-015, the process follow-ups from #5's review, after two review rounds.
  Round 1 found that the verdict on the verifier's pull request would have named the task
  branch's head. Three follow-ups that need design became FS-016.
- **Written:** FS-005's task description. It is tier A, so it needs no scaffold. It becomes
  Ready when FS-003 is Done.
- **Waiting for the owner:**
  - #6: approve SPEC.md, ARCHITECTURE.md and the ADRs, and the points under "For the owner"
    in its body. Among them: four licences beyond the plan's list, about 120 % added mass at
    the Lecture level, the two kinds of run, the performance budget and the rolling
    direction.
  - FS-105's warping correction (shell.md, "proposed, the owner decides"): in M1, or in M2
    with FS-211.
- **Decided by the owner:** the session pauses when it is time to change the effort level or
  to start a new session, and tells the owner the settings and the first prompt to use.
- **Problems:**
  - `cargo deny` rejected four licences in the planned dependencies: BSL-1.0 (eframe's
    clipboard support), OFL-1.1 and Ubuntu-font-1.0 (egui's default fonts) and
    CDLA-Permissive-2.0 (the root certificates of the updater). ADR-0003 lists them for the
    owner, with the alternative of leaving those features out.
  - Some descriptions of the shell's hourglass control print a constant with the wrong
    dimension. shell.md derives the transverse-shear constant and marks it to be confirmed
    against Belytschko, Lin and Tsay (1984) once that paper is fetched.
  - The usage limit stopped the session and both reviewers once. They went on after the
    reset with their context. Later the weekly limit stopped #7's reviewer for good: an agent
    cannot be resumed from a new session.
- **Next:**
  1. The owner's decisions on #6 and the warping correction, as comments on #6 and #7 or in
     a "Your decisions" session.
  2. Then merge #6 with the ADRs Accepted and set FS-005 Ready.
  3. A new reviewer for #7. A fix round on the theory or the reference values runs at max.
     #7 merges after #6; it first adds the two shell papers to papers-needed.md.
  4. FS-005 in a Work session at xhigh.
  5. FS-006, the tasks for M1 and M2, in a Preparation session at max, after #6 and #7 merge.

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
