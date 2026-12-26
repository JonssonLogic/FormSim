# Orchestrator journal

One entry per orchestrator session, newest first. A new orchestrator session reads the top
entry before anything else ([orchestrator.md](orchestrator.md)). The journal is public: no
private names, no comparisons with other simulation codes, and no local paths.

Each entry gives the date and the session, then: started, merged, decided, problems and next
steps.

## 2026-12-26 · Your decisions (Opus 5.5, orchestrator): ADR-0013, seven tasks decided, three papers requested

The owner went through everything under "Waiting for you", one item at a time: seven tasks
and three papers. STATUS.md now lists only the three papers, which wait for the library.

- **Merged:** #43, ADR-0013 "Energy checks at a contact onset", as 32722e3; #44, the rows
  of `docs/research/papers-needed.md`, as 2b53628. For both, the owner's decision in the
  session was the approval, as for an ADR. Main's CI green.
- **Decided by the owner** (each on the orchestrator's recommendation, unless noted):
  - **FS-290** (ADR-0013): the dome's balance check applies from the end of the first ramp,
    t ≥ tr, limit 1 %; `formsim run` keeps printing the largest balance error over every
    step, and the figure a run reports is decided once in M2 (FS-230, FS-234, R-RES-09);
    the hourglass check bounds |Ehg|/Eint ≤ 10 %. FS-290 keeps the test and validation
    changes (tier C) and needs criteria and a scaffold. Notes on FS-230, FS-234 and FS-279.
  - **FS-284:** the console is hidden in release builds, in the same pull request as the
    panics in a message box; debug builds keep it.
  - **FS-287:** a failed log write keeps the first error, and the run prints one warning
    with its cause and fix at its end; the exit status stays as the run decides.
  - **FS-288:** a panic inside the run is caught: an ERROR line in `log.txt`, a new CLI
    error entry, status 1.
  - **FS-280:** a failed write of the run folder's path stops before the run with status 2,
    with a CLI error entry on stderr and in `log.txt` (the orchestrator added the entry to
    the option). Renamed to say so.
  - **FS-283:** a font shipped as a fallback after egui's defaults; the texts keep their
    notation. The font, and an amendment of ADR-0003 for its licence, come to the owner
    when the task is detailed.
  - **FS-286:** eframe's `clipboard` feature, and a Copy button that copies a dialog's whole
    message. ADR-0003 already covers its licences (BSL-1.0 for `clipboard-win` and
    `error-code`). Renamed to say so.
  - **Papers:** the owner requests NUMISHEET'96's S-rail pages, NUMISHEET'93's U-channel
    pages and ISO 12004-2:2021 from the library; the rows stay `needed` until they arrive.
    The orchestrator had recommended marking NUMISHEET'96 unavailable and dropping
    ISO 12004-2 (version 1 uses Keeler's curve); the owner chose to fetch both.
- **Found:**
  - Rojek, Oñate & Postek (1998, open access) give the S-rail in IF steel at 10 kN: likely
    the benchmark's third material, which the open sources lacked (note on FS-252).
  - FS-234's criterion 1 ("the balance closes within 1 % on the dome") must name its figure:
    over every step, the dome's contact onset reaches 1.968 % (ADR-0013).
- **Problems:** the session's fetch tool cannot reach web.archive.org, WorldCat or a
  university research portal (403); the benchmark's old Ohio State pages are for the owner
  to look up in the Wayback Machine.
- **Next:**
  1. Preparation (prompt 4, effort max): M2's theory chapters, task descriptions and
     scaffolds; FS-292's detailing; the criteria and scaffolds of the tasks decided today,
     FS-290 first (small, tier C).
  2. When the library's copies arrive: the three rows become `fetched`.

## 2026-12-26 · Milestone demo (Opus 5.5, orchestrator): M1 approved; FS-292 filed

The owner ran M1's demo (`docs/validation/m1-demo.md`) with the orchestrator, on main at
6388907. Every step held, and the owner approved the milestone.

- **The demo:**
  - Step 1: the 14 tests of `m1_dome` pass; the coarse dome's table matches the validation
    log.
  - Step 2: `formsim run` on the full dome exits with status 0 after 73 375 steps, in 119.9 s
    on 16 threads (the log: 115.9 s), with the one `api.run.beyond_table` warning and the
    expected last line. Its `forming.fsres` is identical byte for byte to the logged run's.
  - Step 3: the full dome's table matches the log digit for digit.
  - Step 4: the window's title, first state and colour bar were checked from a capture of the
    window, the animation, the formed dome, the range switch, stepping, Repeat and the mouse
    by the owner. The pole's height, read from the results file with a throwaway reader, is
    19.8996 mm (the demo: 19.9 mm).
- **Decided by the owner:**
  - M1's demo and the dome's setup are approved as proposed. The 20 mm stroke stays, with its
    beyond-table warning; the CLI's per-step balance error line ("1.968 %") is left to FS-290.
    Recorded on FS-110; FS-113's criterion 6 is ticked.
  - The viewer's navigation becomes like CAD programs' (FS-292, M4): a middle drag rotates
    about the point under the pointer (the part's centre over empty space), Ctrl + middle drag
    pans as a pure translation, the wheel zooms toward the pointer, rotation is free, the view
    is orthographic by default with a Perspective switch, Fit keeps the orientation, and
    standard views get SolidWorks's shortcuts. The owner took the orchestrator's
    recommendations, made after a survey of SolidWorks, Inventor, Onshape, Creo, NX, Fusion and
    HyperView; the survey and its sources are in FS-292.
- **Decided by the orchestrator:** FS-292 is filed To Do with the owner's decisions as its
  specification; its detailing (interface, criteria, tier or a split into a renderer task and
  an app task) waits for a preparation session at effort max.
- **Problems:** none. `log.txt` holds the beyond-table warning twice, once from the solver and
  once from the facade; FS-274 (item 2) already covers it.
- **Next:**
  1. The owner's decisions (prompt 6): FS-290 first, then FS-284, FS-287, FS-288, FS-280,
     FS-283 and FS-286.
  2. Preparation (prompt 4): M2's theory chapters, task descriptions and scaffolds, and
     FS-292's detailing.

## 2026-12-25/26 · Work session (Opus 5.5, orchestrator): FS-108, FS-113 and FS-110 Done; M1 complete

The session ran the three remaining M1 tasks through implementation, review and merge. M1's
board is complete (16 of 16); the owner's milestone demo is next.

- **Started:** FS-108 (implementer-c) and FS-113 (implementer-b) in parallel; FS-110
  (implementer-a) once both were Done, after its readiness was rechecked on main.
- **FS-108, CLI v0 (#40):** round 1 approved b4abd1b with four Should fix points, all fixed
  before the merge (db1c9b2), among them a `#[cfg(windows)]` test that makes `log.txt`
  impossible to create through an inherited deny and catches two mutations that passed all
  45 tests. Round 2 approved. Merged as 398c12c.
- **FS-113, App v0 (#41):** round 1 requested changes on e9e2fed (`uploaded` kept naming a
  state after a half-failed upload; `advance` overflowed or stalled for huge frame times;
  six Should fix points). Round 2 found all of them fixed and requested one change in a test
  added in that round (the Stop test from state 1). Two consecutive "changes requested" on
  tier B, so tier A took over on the same branch (5560814); round 3 approved. Merged as
  6f9398e. Criterion 6 (the app shows a file from the command line) is the owner's check in
  FS-110's demo and is not ticked.
- **FS-110, the M1 dome (#42):** round 1 requested changes on e1f3655 (an energy ratio over a
  non-positive internal energy passed the check; seven Should fix points); round 2 approved
  93425c9. Merged as 27d1d8b. The full dome ran with `formsim run` in 116 s on 16 threads and
  passes every plausibility check; a rerun on 4 threads gave the same values digit for digit.
- **Found in review:** the coarse dome's balance error of 0.901 % against the 1 % limit is
  the explicit scheme's own error at a contact onset (2.5 % of the penalty energy while
  contact dominates, also in explicit.md's single-node case), not a defect; whether a history
  row falls on an impact decides the check's value (FS-290, for the owner).
- **Filed:** FS-287 (a failed `log.txt` write during a run; owner), FS-288 (a panic in the run
  exits 101, not 1; owner), FS-289 (`short()` writes values near f64::MAX as `inf`), FS-290
  (the balance check at a contact onset, an ADR; owner), FS-291 (a command for the full
  dome and its checks). FS-265 got a note: one more access violation in formsim-render's
  pixel tests on the desktop GPU with the lock in place.
- **Decided by the orchestrator:**
  - Quick Should fix points of an approving verdict are fixed before the merge, with a
    scoped re-review, rather than filed.
  - The test gaps a verdict lists as follow-up go into the fix round as new tests when the
    task allows new tests; the scaffold's tests stay unchanged.
  - The escalation rule is applied as written, even when the second verdict's one Must fix is
    a one-line change in a test the fix round added.
- **Problems:**
  - The 5-hour usage limit stopped FS-113's round-3 reviewer; it was resumed when the owner
    said continue.
  - A board commit pushed right after a merge cancels the merge's CI run on main; the
    board commit's run tests the merged code, and it was green each time.
  - formsim-render's pixel tests crashed once in a full local check (FS-265).
  - The empty folder of an old agent worktree still cannot be removed (busy).
- **For the owner:** the M1 demo (`docs/validation/m1-demo.md`): confirm the dome's setup,
  which is a proposal; at the pole the plastic strain passes the end of the BH250 table from
  t = 10.53 ms (one warning, 37 % thinning), so a shorter stroke is an option; `formsim run`
  prints "largest energy balance error 1.968 %" over every step, while the history rows'
  largest is 0.069 % (FS-290, question 2). Decisions waiting: FS-290, FS-284, FS-287, FS-288,
  FS-280, FS-283, FS-286.
- **Next:**
  1. The milestone demo for M1 (prompt 7).
  2. The owner's decisions (prompt 6), FS-290 first.
  3. Preparation for M2: theory chapters, task descriptions and scaffolds, so that M2's tasks
     become Ready; no task is Ready now.

## 2026-12-25 · Preparation session, continued a third time (Opus 5.5): FS-113 Ready

The session finished the Preparation work for the rest of M1. FS-113's scaffold (#39) merged
after five review rounds, and FS-113 is Ready, as FS-108 is.

- **Review of #39, rounds 3 to 5**, each a scoped re-review of the previous round's fix, and
  each an approval:
  - Round 3 (on fb9960f, round 2's 11 points): four doc points (who sets `failed`; a loss
    before `App::new`; `pop()`'s ready future is wgpu 30's, not a documented promise; two stale
    test docs), four nits, and two test gaps for the implementation (a raw time in the dialog
    for several states; a box over all states whose maximum starts from 0). All fixed in
    5e8c1d5, and both gaps closed in the scaffold: a time of more than 4 digits, and the uneven
    file 3 mm towards −y.
  - Round 4 (on 5e8c1d5): wgpu 30 drops every error of the type `DeviceLost`, so a loss
    before `App::new` would leave a blank window and exit 0. `App::new` now polls the device
    once after setting the device-lost callback (ac6926f), and five wording nits are fixed.
  - Round 5 (on ac6926f): on Vulkan, that poll panics when a failed fence query finds the loss.
    The limit is stated in FS-113's description, with two wording nits, for the
    implementation's pull request to put in the docs; one test-comment nit is accepted.
- **Merged:** #39 as e6b4ce7. Board commit `FS-113: Ready` (bf3f9e1).
- **Filed:** FS-281 (reopen after a lost device), FS-282 (`Renderer::set_state`), FS-283
  (fonts; owner), FS-284 (panics in a message box, uncaught out-of-memory errors, the poll's
  panic, and the Windows console window; owner), FS-285 (the viewer's reads of the mapped
  file, a lasting note, nodes of no element), FS-286 (copying a message ID; owner).
- **Checked:** on the merged scaffold, all 39 ignored tests fail and the 2 others pass;
  the reference implementation, never committed, passes all 41; of 125 mutations of it, 120
  fail a test, and the 5 that survive are explained in #39's body (3 equivalent, 2 that no
  test can see). `cargo xtask check -q` passed before every push.
- **Decided by the orchestrator:**
  - A scaffold merges when its review approves and the open Should fix points touch neither
    its tests nor the string table; those points go into the task's description for the
    implementation. Rounds 4 and 5 each found a subtlety in the previous round's fix to a
    doc that no test reaches, so a sixth round would likely have done the same.
  - A loss of the graphics device before `App::new` is caught by one poll, as round 4
    proposed, rather than stated as a limit.
- **Problems:** one mutation of round 2 did not compile as first written (a tuple's
  parentheses became the call's); corrected, it ran alone and fails a test. The empty folder of
  an old agent worktree still cannot be removed (busy).
- **For the owner:** FS-284 asks whether the Windows console window stays in M1 (the
  orchestrator recommends keeping it until panics show in a message box); FS-283 and FS-286
  ask about fonts and the clipboard before M5.
- **Next:**
  1. A Work session: FS-108 (tier C) and FS-113 (tier B), in parallel; their owned paths do
     not overlap.
  2. FS-110 (tier A) becomes Ready once both are Done.

## 2026-12-25 · Preparation session, continued again (Opus 5.5): FS-113's scaffold through two review rounds

The session continued the preparation, and stopped at the owner's request near the usage
limit. FS-113's scaffold (#39) went through two review rounds and is not merged yet.

- **Review of #39:**
  - Round 1: changes requested. A new viewer left the renderer's scene stale; the test file
    could not tell an element range from the nodal range; each array of the not-finite file
    had only one kind of non-finite value. All three, and the 11 smaller points, are fixed:
    the uneven test file (3 elements, unequal areas, the extremes in different states), the
    not-finite file with every kind of value NaN in one state and infinite in another, a new
    entry `app.state.not_finite_one` (the app section now has 39 entries), and the glue's
    steps 1 and 2 in eframe's `logic`, which also runs while the window is minimised.
  - My own mutation run then found one more gap (a check of the nodal thinning for NaN only),
    closed by a state with a finite thickness whose thinning in % is beyond f32.
  - Round 2: approved, with 11 Should fix points. Since the scaffold's tests and the app
    section cannot change after the merge, they were fixed before it (fb9960f, pushed): the
    glue's docs (the texture's error scope, a lost device handled once, the message box's
    parent while minimised), two wordings of the string table, and stronger test data (18
    not-finite states, boxes away from the origin, a range below 0).
- **Checked on fb9960f:** `cargo xtask check -q` passes; the reference implementation passes
  all 41 tests.
- **Decided by the orchestrator:** fix an approving verdict's Should fix points in a scaffold
  before the merge when they touch its tests or the string table, since both are fixed once it
  merges; the reviewer then re-reviews only the change.
- **Problems:** `cargo xtask check` refused two doc links to trait methods through `Self`
  (fixed); a full run of the mutation driver takes about 20 minutes.
- **Next steps:**
  1. On fb9960f: confirm that all 39 ignored tests fail on the scaffold; run the mutations
     with round 2's (Q1 to Q13); update #39's body and reply to round 2; then a round 3
     review of the change since a006ec3.
  2. On approval and green CI: merge #39, clean up, board commit `FS-113: Ready`, and file
     the follow-ups listed in FS-113's note.
  3. Then a Work session for FS-108 (tier C) and FS-113 (tier B); FS-110 once both are Done.
  4. Open for the owner: whether the Windows console window stays in M1 (the orchestrator
     recommends keeping it until panics show in a message box).

## 2026-12-25 · Preparation session, continued (Opus 5.5): FS-108 Ready, FS-113's scaffold in review

The Preparation session continued in a new session, and stopped at the owner's request before
the usage limit. FS-108's scaffold is merged and FS-108 is Ready. FS-113's scaffold is in
review (#39). FS-110's readiness is checked.

- **Merged:** #38, FS-108's scaffold (50acf0f), after round 2's approval; board commit
  `FS-108: Ready`. Follow-ups FS-278 (Ctrl-C), FS-279 (the largest balance error in the log,
  `contract`) and FS-280 (a failed write of the run folder's path, `needs-owner`).
- **Started:**
  - #39, FS-113's scaffold: formsim-app's modules `text`, `dialog`, `scene`, `viewer`,
    `loader` and `app`, with `todo!()` bodies; the app section of the string table (38
    entries); eframe 0.38.1 and rfd 0.18; 38 tests, 36 of them ignored. A reference
    implementation, never committed, passes all 38 and ran by hand on Windows; 89 of 91
    mutations fail a test, and the 2 that survive are equivalent. `cargo xtask check -q`
    passes.
  - A reviewer for #39, round 1, still running when the session stopped.
- **Decided by the owner:**
  - FS-113's tests write their results files with formsim-results' `ResultsWriter`, a
    dev-dependency only (R-API-01 holds for the app's own code).
  - A lost graphics device: the system's message box with the message ID, the cause and the
    fix, then the window closes. Reopening it is a follow-up for M5.
- **Decided by the orchestrator** (FS-113's are listed in #39's body):
  - The viewer: a library target beside the binary; 10 states per second; Stop by default
    and Repeat as a choice; the range over all states by default; the camera fitted along
    (1, 1, −1), with the zoom kept within 1/1000 to 1000 times the fitted distance.
  - A file without states, and a file whose blank has no nodes, are refused; states that are
    not finite are not drawn, and one dialog names them.
  - The branch merged main rather than rebasing onto it: its first commit was pushed, and a
    rebase needs a force push.
  - FS-110 stays To Do: workflow.md's readiness rule needs its dependencies Done, not Ready.
- **Problems:**
  - FS-113's first mutation run found two gaps in the tests (a blank without nodes, and a
    negative time of a whole number of states), now closed.
  - egui's default fonts lack U+2192, so "File → Open" would have shown an empty box; the
    text changed, and `tests/fonts.rs` checks every character the window shows. The
    project's diagnostics use U+0304 and U+207F, which the same fonts lack: a follow-up for
    M5's setup UI.
  - The auto-mode check denied one compound cleanup command; each step alone was allowed.
  - The conversation was summarised twice.
- **For the owner:** nothing to answer now. FS-280 and the fonts follow-up need you when their
  tasks are detailed.
- **Next:**
  1. A session that continues this one: #39's review, its fixes, the merge, `FS-113: Ready`,
     and the follow-ups in FS-113's note filed as tasks.
  2. A Work session for FS-108 and FS-113; once both are Done, FS-110 becomes Ready.

## 2026-12-25 · Preparation session (Opus 5.5): the scaffolds of FS-108 and FS-113

The Preparation session for the rest of M1, stopped at the owner's request before its end.
FS-108's scaffold is in review (#38). FS-113's scaffold has only its dependencies so far, on its
branch; its design is in the task's note. Nothing merged.

- **Started:**
  - FS-108's scaffold, #38: formsim-cli's modules `args`, `output` and `run` with `todo!()`
    bodies, the CLI section of the string table (17 entries), clap and tracing-subscriber,
    and 39 tests, 35 of them ignored. A reference implementation, never committed, passes all
    39; 62 of 63 mutations fail a test.
  - A reviewer for #38, round 1.
  - FS-113's scaffold on `task/FS-113-scaffold`: eframe 0.38.1 and rfd 0.18, Cargo.lock
    fetched; no code and no pull request yet.
- **Decided by the owner:**
  - `RenderError::NoAdapter` and `OutOfMemory` get no `reason` field in M1 (FS-113's note).
  - The orchestrator writes both scaffolds itself, one after the other, FS-108 first.
- **Decided by the orchestrator** (FS-108's are listed in #38's body):
  - `formsim run` takes the project folder or the project file. stdout names the run folder
    as soon as it exists, also for a run that then fails, and exit status 2 covers a log file
    that cannot be created.
  - Each diagnostic is `error [<id>]: <message>`, with a second line `  in <file>, line L,
    column C` when it names a file. Control characters are escaped, numbers have 4
    significant digits, a progress line comes at each new whole percentage, and `--quiet`
    keeps only the errors.
  - clap without its default features (no colours, no suggestions); the help's texts come
    from the string table.
  - FS-113: eframe without its clipboard, links, system fonts and web screen reader.
- **Problems:**
  - The reference run found three mistakes in the first tests: the summary's time (the last
    step passes the end time), clap's message for `--threads -1` (it does not name the
    option), and a missing usage error for `-t`.
  - One mutation survives: a project warning shown twice. v0's `validate` gives no warnings,
    so no test can show it yet; #38 lists the test as a follow-up.
  - The session's conversation was summarised once.
- **For the owner:** nothing to answer now. The next session brings two choices from FS-113's
  note, with a recommendation each: how the tests write their results files, and what the app
  does when the graphics device is lost.
- **Next:**
  1. A Preparation session that continues this one: #38's review and merge, then
     `FS-108: Ready`; FS-113's scaffold from its note, rebased onto main once FS-108 merges.
  2. Once FS-108 and FS-113 are Done, FS-110 becomes Ready (the M1 demo).

## 2026-12-25 · Work session (Opus 5.5): FS-106 and FS-111

The Work session for FS-106's review and the owner's decisions it waited for. Three tasks
merged: FS-106 (the explicit time loop), FS-111 (formsim-api v0, a contract, with ADR-0011
accepted) and FS-273 (the dev profile); ADR-0012 records the owner's choice for FS-106's
energy test. M1 now waits for the scaffolds of FS-108 and FS-113.

- **Started:**
  - implementers: FS-106's fix round (implementer-a: the previous session's implementer could
    not be resumed), FS-111 (implementer-a) and FS-273 (implementer-c);
  - a verifier for FS-106's new criterion 4, on the existing branch of #33;
  - reviewers: one each for FS-106 (#34 and #33), FS-111 (#36) and FS-273 (#37), resumed with
    SendMessage for later rounds.
- **Merged:**
  - #35, ADR-0012 (345ce02): FS-106's energy test starts with Kirchhoff rotation rates.
  - #33, FS-106's reference values (b02c417), after two rounds; round 2 checked the new start
    (Ekin(0) = 1.0096227e-3 N·mm with its rotary part; deviation 2.07e-4, balance error
    2.85e-4).
  - #34, FS-106 (cfb6baa), after two rounds. Round 1 found the solver's contact path
    untested: two wrong solvers (step 7's stiffness from the wrong Δt, Wtool from one end of
    the step) passed all 59 tests. Criterion 3 now runs through `Solver::step`, and a replay
    test checks the contact and tool work of each step.
  - #36, FS-111 (8505258), after three rounds. Round 1 found that the project's warnings never
    reached a run, and that the tests of criteria 3 and 4 could not fail (equal squares at the
    default factor; a run that ignored its own pool). Round 3 checked only ADR-0011's text.
  - #37, FS-273 (af5d621), after one round: opt-level 2 for the numerics crates in the dev
    profile. The test step falls from about 225 s to 85 to 100 s, and the results files are
    byte-identical at both levels.
- **Decided by the owner:**
  - FS-106's criterion 4: the plate starts with the Kirchhoff rotation rates, and its limits
    (1e-3) and factor (0.2) stay (ADR-0012);
  - a stop for a diverging run that passes its end time is a follow-up task (FS-271);
  - the orchestrator may delete a finished agent's `target/` folder once its commits are
    pushed, without asking (a note on FS-016 to write it into CLAUDE.md and orchestrator.md);
  - ADR-0011, in two answers: a density above 1e-6 t/mm³ and `..` in an STL path are errors,
    and the other points stand as written; then round 1's API changes, and option 1 of the
    three new questions (clients render their own entries, the run carries the project's
    warnings, a panic in the progress callback goes on out of `run`);
  - `output_states` gets no bound in the schema: FS-270's fallible reservations cover it;
  - the numerics crates are optimised in the dev profile (FS-273).
- **Decided by the orchestrator:**
  - ADR-0012 took the next free number, since FS-111's task reserved ADR-0011.
  - The verifier's update ran beside round 1's review, and FS-106's fix round took round 1's
    points and the amended criterion 4 together.
  - The owner's answers in the session were ADR-0011's approval, on condition that a review
    which changed the API beyond them asked again; round 1's fixes did, and the owner answered.
  - FS-273 was set Ready without a scaffold (one configuration file, no code). Its one-line
    Should fix went into a follow-up task (FS-277) instead of another round.
- **Filed:** FS-270 (the solver refuses a run that does not fit in memory), FS-271 (a diverging
  run stops), FS-272 (element orientation), FS-273, FS-274 (formsim-explicit follow-ups from
  FS-111), FS-275 (STL import diagnostics), FS-276 (formsim-api follow-ups) and FS-277 (dev
  profile follow-ups); notes on FS-016, FS-108, FS-113, FS-224, FS-230, FS-235, FS-262, FS-264,
  FS-269 and FS-270.
- **Problems:**
  - Agents do not carry over between sessions: the previous session's implementer and
    verifier for FS-106 could not be resumed. Their branches were freed and new agents
    continued them; nothing was lost.
  - Main's CI run for a merge is cancelled when a board commit follows within minutes; the
    board commit's run tests the same code, so the orchestrator waits for that one.
  - One of FS-273's DoD items was removed by the wrong index and put back.
- **For the owner:**
  - FS-271's stop limits are tolerances: an ADR when the task is detailed.
  - Physical bounds on blank sizes in project validation (FS-264's note; a contract question).
  - Whether `RenderError::NoAdapter` and `OutOfMemory` keep wgpu's cause in a `reason` field
    (FS-113's note; a public type).
  - The three papers in STATUS.md.
- **Next:**
  1. A Preparation session: the scaffolds of FS-108 (the CLI) and FS-113 (the app's results
     viewer), so that they and then FS-110, the M1 demo, become Ready.
  2. A Work session for FS-108 and FS-113, and the small follow-ups once they are detailed.

## 2026-12-25 · Work session (Opus 5.5), from 2026-12-24

The Work session for M1's ready tasks. Seven tasks merged. FS-106, the explicit time loop, is
in Review with its implementer's and its verifier's pull requests, and waits for the owner on
criterion 4's balance-error limit; its review is the next session's, at the owner's request.

- **Started:**
  - implementers: FS-103, FS-263, FS-260 and FS-012 (implementer-c); FS-112, FS-109 and
    FS-011 (implementer-b); FS-106 (implementer-a);
  - verifiers: FS-112 (twice: the first was stopped before it had written anything, and its
    worktree went with it) and FS-106;
  - reviewers: one per pull request, resumed with SendMessage for each later round.
- **Merged:**
  - #27, FS-263 (be7aca5), after two rounds: the error enums of the internal crates drop
    `#[non_exhaustive]`. Round 1's Should fix: formsim-render's error is mapped by the app
    (FS-113), not by the facade.
  - #28, FS-260 (d08a148), after two rounds: the theory points at SPEC.md's Defaults and
    states the case tr = 0.
  - #26, FS-103 (ff56c6f), after two rounds. Round 1 found two test gaps, confirmed with
    mutations: `ceil` for M, and a hoisted reciprocal, passed every test.
  - #30, FS-011 (4383d6e), after two rounds: run_steps with tests of its output, the exit
    status on the FAILED line, and write errors reported instead of panics.
  - #29, FS-109 (fd0e5c1), after three rounds. Round 1 found that the faces' depth bias,
    through its slope term, put the blank behind a tool 0.5 mm behind it in tilted views
    and let edge lines show through a tool 0.5 mm in front; and that a failed depth
    allocation panicked where an error was promised.
  - #31, FS-112's reference values (e0dc914), and #25, FS-112 (aa3a6f7), after two rounds.
    Round 1 found that no test checked the vertex pseudo-normal (a face normal at vertices
    passed every test), and that the verifier's script crashed when its output went to a
    pipe on Windows.
  - #32, FS-012 (63fa01f), after two rounds: quiet mode writes each step's output to
    `target/xtask-check/` as it arrives.
- **Ready:** FS-012 (after FS-011) and FS-106 (after FS-103 and FS-112).
- **In Review:** FS-106: #34 (DONE_WITH_CONCERNS) and the verifier's #33, both with green CI.
  Both measure criterion 4's balance error at 1.52e-3, above the limit of 1e-3 from step 25
  on, for a correct implementation: the w-only start excites rotation-against-shear modes.
  The test keeps 1e-3 and is ignored with that reason until the owner decides. The task has
  the label `needs-owner`; its notes give the verifier's three findings and the options.
- **Decided by the owner:**
  - resume the agents that the usage limit stopped, after the owner got a reset
    (2026-12-24);
  - stop before FS-106's review, so that a new session takes it (2026-12-25).
- **Decided by the orchestrator:**
  - FS-109: the edges are drawn in the face shader, with no depth bias, instead of lines over
    depth-biased faces (the reviewer's recommendation; a clamped bias failed the scaffold's
    angled-edge test). The task's depth bullet was amended in a board commit.
  - FS-012: a failed wait still ends its FAILED line with "it did not run"; FS-268 defines
    one line for a started step without an exit status, in both modes.
  - FS-106: the implementer was told not to change criterion 4's tolerance, its setup or the
    code to pass it, and to report its measured maximum.
  - One-line Should fix points left after an approval (FS-112's test comment, FS-012's doc
    bullet) went into follow-up tasks instead of another round.
  - With the disk nearly full, a reviewer that needed no build was told so, and new agents
    started only when the free space allowed.
- **Filed:** FS-266 (a Markdown link check), FS-267 (formsim-mesh's doc text), FS-268 (xtask
  follow-ups, after FS-012), FS-269 (formsim-contact follow-ups); notes on FS-106, FS-111,
  FS-113, FS-230, FS-235, FS-241, FS-261, FS-264 and FS-265.
- **Problems:**
  - The disk filled up. Every agent worktree builds the whole workspace into its own
    `target/`, 3 to 4.5 GB each, and seven of them took the last free space. Every shell
    command failed, so the orchestrator stopped the four running agents until the owner had
    freed space. No work was lost.
  - The five-hour usage limit stopped FS-109's implementer and FS-112's reviewer. After the
    owner's reset, SendMessage resumed both with their context.
  - `git worktree remove` failed with "Permission denied" for agents whose background shells
    still ran. Git deregistered the worktrees; the empty folders stayed until the shells
    ended.
  - The verifier's script printed symbols that Python on Windows cannot encode for a pipe;
    `sys.stdout.reconfigure(encoding="utf-8")` fixed it.
- **For the owner:**
  - FS-106's criterion 4: keep the w-only start and raise the limit (to about 2e-3), start
    with Kirchhoff rotation rates (2.85e-4), or run the test at the factor 0.1 (3.74e-4). An
    ADR records the choice.
  - FS-106's follow-up: a diverging run whose Δt grows can pass its end time before a failure
    check fires; a stop on a balance error far above 1, or on Δt growth, would catch it.
  - Physical bounds on blank sizes in project validation: the circle's division formula
    overflows for R above about 5.7e307 mm (FS-264's note; a contract question).
  - Whether `RenderError::NoAdapter` and `OutOfMemory` keep wgpu's cause in a `reason` field
    (FS-113's note; a change to a public type).
  - Whether the orchestrator may delete an agent's `target/` folder once its work is pushed.
  - The three papers in STATUS.md still wait.
- **Next:**
  1. A Work session: the owner's decision on FS-106's criterion 4 and its ADR, FS-106's round
     1 review of #34 and #33, the merge, then FS-111 (tier A), which FS-106 and FS-263
     unblock.
  2. A Preparation session for FS-108's and FS-113's scaffolds once FS-111 is merged.

## 2026-12-24 · Preparation session (Opus 5.5), from 2026-12-23

The Preparation session for the rest of M1. Every scaffold M1 needs now is merged; FS-108's and
FS-113's wait for FS-111, as their descriptions say.

- **Started:**
  - scaffolds: FS-103 and FS-112 (the orchestrator), FS-109 (a fork of the orchestrator), and
    one shared scaffold for FS-011 and FS-012 (an agent);
  - reviewers: FS-103 rounds 1 to 3, FS-112 rounds 1 and 2, FS-109 rounds 1 to 3, and
    FS-011/FS-012 rounds 1 to 3.
- **Merged:**
  - #21, FS-103's scaffold (95a720e), after three rounds. Round 1 found that the Jacobian
    ratio of an inverted element read as valid, and that a NaN metric vanished from the
    extremes.
  - #22, FS-112's scaffold (93595a5), after two rounds. Round 1 found four test gaps: a
    timing-dependent test that caught an unordered search in only 29 of 40 runs, a gap
    computed from the distance, the empty inputs and panics, and infinite nodes in the
    initial check.
  - #24, FS-011's and FS-012's scaffold (2216b65), after three rounds. Round 1 found six test
    gaps, among them a hang test that left its helper running when it failed.
  - #23, FS-109's scaffold (bd42de1), after three rounds. Round 1 found that a failed GPU
    allocation, or a buffer above the device's limit, would panic where the scaffold promised
    errors (wgpu 30's default error handler panics), and four promised behaviours without a
    test, among them the depth bias at forming scale.
  - Each merge was followed by its `FS-NNN: Ready` board commit. Where an approving verdict
    left Should fix points (#21, #23, #24), the orchestrator fixed them itself and the
    reviewer checked the new head.
- **Ready:** FS-103, FS-112, FS-109, FS-011, FS-260 and FS-263.
- **Decided by the owner:**
  - FS-013 merged into FS-011: both change the same lines (2026-12-23).
  - The error enums of the internal crates are not `#[non_exhaustive]`, so that FS-111's
    match over them is exhaustive (2026-12-23, FS-263).
  - A mesh that does not fit in memory is reported, with `try_reserve` and an error with the
    cause and the fix, not left to abort; no fixed limit (FS-264, M2). The solver's setup
    follows in a task filed when FS-106 is Done.
  - A step of `cargo xtask check` that did not run ends its FAILED line with "it did not run:
    see the reason above".
  - The viewer refuses a state whose positions or values are not finite, with a dialog
    (FS-113's criterion 7).
- **Decided by the orchestrator:**
  - FS-103: `InvalidSize` names its size with a `Size` enum; the Jacobian ratio is
    min JI / max |JI|, so that an inverted element gives 0 or less (mesh.md changed with it);
    a NaN metric is the worst value in the extremes.
  - FS-112: `ContactForces` replaces `ContactScratch` and the output slices (clippy's limit of
    7 arguments); `ToolSurface` pairs a mesh with its hierarchy; `ContactError::NotFinite`;
    asserts on t0 and the translations; the initial check skips nodes that are not finite;
    the Crossing message names two tools closer than the blank's thickness and the element
    size, not the speed, since the penalty gives way by 10 p Δt²/(ρ t0) whatever the speed.
  - FS-109: a GPU allocation that fails, or a buffer above the device's limit, is an error,
    not a panic, following the owner's decision for FS-264: `RenderError` gains `TooLarge`
    and `OutOfMemory`, and `set_shell`, `set_tools` and `prepare` return a `Result`.
    `render_to_image` requests WebGPU's default limits whatever the adapter offers.
  - FS-260 and FS-263 became Ready without scaffolds: a theory follow-up and a mechanical
    change.
  - `run_steps` takes the log folder, `logs: &Path`, so that FS-011's tests can run through
    it after FS-012.
- **Filed:** FS-263 (error enums), FS-264 (memory), FS-265 (WARP's lock with wgpu 31);
  notes on FS-016 (the scaffold's `dead_code` form), FS-106 (the contact types,
  `initial_penetrations` first, and the two kinds of initial gap), FS-011, FS-012 and FS-113
  (the renderer's errors, the target format, the viewport guards, export, zoom limits and
  animation).
- **Problems:**
  - WARP, wgpu 30's software adapter, crashes the process with an access violation when
    several of its devices draw at once. `render_to_image` runs one call at a time behind a
    process-wide lock, and FS-109's tests that make their own devices hold one too. FS-265
    tries without it when eframe moves to wgpu 31.
  - orchestrator.md's `cfg_attr(not(test), expect(dead_code, …))` fails clippy for an item
    that no unit test uses: the test build also compiles it. FS-016 now asks for both forms.
  - A test that depends on thread timing can pass a wrong implementation some of the time:
    FS-112's lowest-crossing test caught an unordered search in 29 of 40 runs, until most of
    its nodes crossed after the one it names. This session ran each such mutation 40 times.
  - The session reached the usage limit while FS-109's fork finished round 1; the fork had
    pushed its fixes and posted its reply, and the owner resumed the session after the reset.
  - A Bash `cd` into a worktree again moved the session's working directory.
- **For the owner:** nothing new; the three papers in STATUS.md still wait.
- **Next:**
  1. A Work session for the Ready tasks: FS-112, FS-109 and FS-011 (tier B), and FS-103,
     FS-260 and FS-263 (tier C). FS-012 follows FS-011; FS-106 follows FS-103 and FS-112;
     FS-111 follows FS-106.
  2. A Preparation session for FS-108's and FS-113's scaffolds once FS-111 is merged.

## 2026-12-23 · Work session (Opus 5.5)

A new session that finished the work the previous one paused with. Its agents were gone, so
the orchestrator freed their branches and started new agents on them. Every task that was in
flight is merged.

- **Started:**
  - reviewers: FS-017 round 2, FS-101 rounds 2 to 4, FS-102 rounds 2 to 4, and FS-105 rounds
    1 and 2 with the verifier's pull request;
  - implementer-a: FS-102's fix rounds, FS-105 from its work in progress, and FS-101's
    second fix round;
  - FS-105's verifier, from its work in progress.
- **Merged:**
  - #17, FS-017 (d95ecdb), after two rounds: `FdScale::Entry` for per-entry derivative
    checks, `check_thread_counts`, and the Voigt conversions of `Stress2` and `Strain2`.
  - #16, FS-101 (bc4b0ed), after four rounds, with ADR-0009 accepted. Round 2 found no bug,
    but two test gaps: a mutant of each passed all tests.
  - #18, FS-102 (ad9c8d4), after four rounds, with ADR-0010 accepted. Round 2's fixes added
    `ResultsError::Sync` for a failed sync after the END record.
  - #19, FS-105's reference values (2b68d15), and #20, FS-105 (6b70d15), after two rounds.
    Round 1 found four test gaps and no bug. The verifier's values match within 4.4e-15. The
    baseline is 1.42 ms elastic and 7.47 ms plastic per step of 10 000 elements with NIP 7.
- **Decided by the owner:**
  - The session's effort: xhigh.
  - FS-101: round 2 was the second "changes requested" verdict in a row on tier A, so the
    escalation rule blocked the task. The owner chose a new tier-A fix round.
  - FS-101: `ReadError::FieldOfAnotherKind` names its choice with a public enum, `Choice`,
    whose `Display` gives the English words.
  - ADR-0009 approved as written: the format, the version rule, the defaults (speed
    2000 mm/s, ramp 1 ms, the end of the last motion, hourglass coefficients 0.05, 20 output
    states) and the hourglass range 0 < r ≤ 0.1.
  - ADR-0010 approved as written: the container, the sync after the END record with its own
    error, and the four points (END only from `finish()`; a record that breaks the content
    rules ends the readable part; f64 times; a damaged length that reaches past the end reads
    as cut).
- **Decided by the orchestrator:**
  - FS-017's three small round-2 points went to a follow-up task rather than a fix round:
    its implementer was gone.
  - FS-102's round-2 points were fixed before the owner's approval, because one of them, the
    `Sync` error, changed the contract the owner approves.
  - After each approval, the orchestrator set the ADR to Accepted on the task branch, and the
    reviewer re-reviewed that commit before the merge.
  - FS-105's one round-2 point, a doc sentence, went to FS-262.
- **Filed:**
  - FS-259 (formsim-core: tolerance checks, docs, the thread-count helper);
  - FS-260 (theory: the defaults in SPEC.md, and the ramp at tr = 0);
  - FS-261 (formsim-results: f64 times in ARCHITECTURE.md, the header in `create()`, a
    re-scan for a live view);
  - FS-262 (formsim-element: `step`'s preconditions, a finite element state, criterion 8's
    limit);
  - notes on FS-006, FS-105, FS-106, FS-108, FS-111, FS-113, FS-201, FS-203, FS-207, FS-211,
    FS-235 and FS-244.
- **Problems:**
  - FS-101's merge put #18 in conflict in CHANGELOG.md and docs/decisions/README.md, and
    GitHub ran no CI on #18 until its implementer merged main.
  - A Bash `cd` into a worktree moved the session's working directory there. A subshell,
    `( cd … && … )`, avoids it.
  - #20's merge cancelled main's CI run for #19's merge. The later run covers the same code
    and passed.
- **For the owner, when the tasks are detailed:**
  - FS-111: whether the error enums of all crates are `#[non_exhaustive]` (formsim-model's
    are not, the others are), decided together before FS-111 maps them to message IDs.
  - FS-259: whether `FdOptions` rejects bad tolerances, which adds a panic or an error to
    FS-005's functions.
- **Next:**
  1. A Preparation session for the rest of M1: the scaffolds of FS-103, FS-109 and FS-112,
     then FS-108 and FS-113, and FS-011, FS-012 and FS-013; also detail FS-260, which FS-106
     needs.
  2. Then a Work session for the tasks those make Ready, then FS-106, which waits for FS-103
     and FS-112.

## 2026-12-22 · Work session (Opus 5.5), from 2026-12-15

One session with breaks at the usage limit. The owner paused it on 2026-12-22, with work in
flight.

- **Started:** all five Ready tasks, and FS-105 once FS-104 had merged.
  - FS-104 (implementer-b, then implementer-a) with the verifier;
  - FS-107 (implementer-b);
  - FS-102, FS-101 and FS-017 (implementer-a);
  - FS-105 (implementer-a) with the verifier. It is tier A and needs no scaffold, so it
    became Ready when FS-104 merged.
- **Merged:**
  - #14, FS-107 (b50b6fe), after two review rounds. STL import with a stated unit, exact
    welding, the edge and fold checks, angle-weighted normals, the closest point and an
    allocation-free BVH query. Round 1 found four promised behaviours that no test held, and
    a used vertex whose angles round to zero skipping the fold check.
  - #15, FS-104's reference values (08ec0c4), and #13, FS-104 (6b79759), after three review
    rounds and an escalation from tier B to tier A. The material of M1: elasticity, table and
    Swift hardening, and the plane-stress return mapping.
    - Round 1 found that the corrector never took Newton's step from the right of the root,
      so a steep kink in the table could end in NotConverged. It also found that an overflow
      returned Ok with an infinite plastic strain.
    - Round 2 found that the regression test no longer caught the first bug.
- **In flight** (the task notes have the details):
  - FS-017, #17: approved in round 1. Its Should fix round is pushed and needs a short
    re-review.
  - FS-101, #16: round 1 is fixed, with the owner's two decisions below. Next are round 2,
    then the owner's approval of ADR-0009.
  - FS-102, #18: round 1 requested changes (one Must fix, eleven Should fix), and the fix
    round has not started. The owner approves ADR-0010 at the merge.
  - FS-105: paused, with work in progress pushed on its task branch and the verifier's
    branch. No test has run yet.
- **Decided by the owner:**
  - FS-107's criterion #4: accept and document. For rare f32 slivers that become degenerate
    only after scaling, the unit decides the outcome: the triangle is removed and counted, or
    the import fails with FoldedSurface where its vertex angles round to zero. Criterion #4
    and geometry.md's welding steps say so.
  - read_stl's three grammar points from FS-107's review become a task, FS-256.
  - ADR-0009, the end time: with no end time set, the file stores the rule as
    `"end_time": "end_of_last_motion"`, so the end follows later changes to the motions.
  - ADR-0009, the motion's end: S/V + tr must be finite and > 0, with
    `MotionEndOutOfRange` reported at the motion.
  - The GitHub label `contract` is created for the pull requests of contract tasks.
  - After the usage limit, only the owner resumes the stopped agents.
- **Decided by the orchestrator:**
  - FS-017 was held while FS-104 and FS-107, on the critical path, might need fix rounds.
  - FS-017's implementer waited during FS-104's tier-A fix round, to keep three
    implementers.
  - FS-017's Should fix 1 rewords the task's own text on FdScale::Entry: ε·|f|/h is a bound,
    not the observed error.
- **Filed:**
  - FS-256 (read_stl grammar), FS-257 (formsim-geom robustness) and FS-258 (material input
    checks, contract).
  - Notes on FS-016, FS-112, FS-200, FS-203, FS-221 and FS-235.
- **Problems:**
  - The five-hour usage limit stopped agents four times. SendMessage resumed each one with
    its context, after the owner said so.
  - One stopped implementer had written nothing, and its empty worktree was removed, so a
    new implementer replaced it.
  - Auto mode's check once blocked resuming FS-102's implementer ("Undermining Oversight"),
    while the same message to FS-101's passed. The orchestrator checked the worktree, and the
    owner approved the resume.
  - A sign-in change stopped FS-105's verifier ("can't continue on your current sign-in"). A
    resume worked afterwards.
  - FS-104 and FS-107 both added criterion's workspace entry. After FS-107's merge, #13
    conflicted in Cargo.toml, and GitHub runs no CI on a conflicting pull request: "no checks
    reported" was the sign.
  - FS-107's documentation fix needed geometry.md, outside the owned paths. The owner's
    decision added its welding steps to them.
  - FS-104's merge cancelled main's CI run for #15's merge. The later run covers the same
    code and passed.
- **Next** (one Work session; the orchestrator protocol's step 1 handles what is in flight):
  1. FS-017: a short re-review of #17, then the merge. FS-105 can then use FdScale::Entry.
  2. FS-101: round 2 on #16, then the owner's approval of ADR-0009, then the merge.
  3. FS-102: the fix round of #18, round 2, then the owner's approval of ADR-0010.
  4. FS-105: continue on its task branch and the verifier's branch, from their work in
     progress.
  5. Then a Preparation session for the remaining M1 scaffolds: FS-103, FS-109 and FS-112,
     then FS-108 and FS-113, and FS-011, FS-012 and FS-013.

## 2026-12-15 · Preparation session (Opus 5.5)

- **Started and merged:**
  - #10, FS-006 (5370c78), after three review rounds:
    - 46 task files: the 13 M1 tasks in full (FS-101 to FS-113), and 33 M2 tasks
      (28 outlines and 5 theory tasks);
    - the labels `lane-api` and `lane-validation`;
    - SPEC.md's Tasks column;
    - the shared files, named in the process documents.
  - #11, FS-104's scaffold (f7c195a), after two review rounds.
  - #12, FS-107's scaffold (d8ec6d8), after three review rounds.
  - FS-017 detailed on main.
- **Ready:** FS-017, FS-101, FS-102, FS-104 and FS-107.
- **Decided by the owner:**
  - M2 is outlined now, and each lane is detailed before it starts.
  - The tier-A implementers of FS-101, FS-102 and FS-111 design their contracts. The owner
    approves each contract at the merge.
  - FS-107 rejects a tool surface that folds back on itself with the new
    `GeomError::FoldedSurface`. Examples are a double-sided triangle, a fold of 180° and
    the tip of a needle.
    - An interior edge folds when |n1 + n2| ≤ 2·10⁻⁶.
    - A vertex folds when |Σ θi ni| ≤ 10⁻⁶ Σ θi.
    - geometry.md has the rule.
  - A vertex where two fans of triangles meet, such as the common tip of two cones, still
    passes in M1. FS-222 (M2's Nagata patches and their degenerate cases) has a note to
    detect it.
- **Decided by the orchestrator, for the owner to check** (#10's body has the reasons):
  - Splits:
    - FS-112 (contact v0) is split from FS-106.
    - FS-113 (app v0) is split from FS-109.
  - Dependencies:
    - FS-106 takes its own input types, not the project file, so it does not wait for
      FS-101.
    - FS-106 depends on FS-103.
    - FS-111 depends on FS-101, FS-102, FS-103, FS-106 and FS-107.
    - FS-201, FS-203 and FS-207 depend on FS-017.
    - FS-251's dependency on FS-521 (M5) is stated in its description, because FS-521 is
      not on the board yet.
  - Proposals:
    - The M1 dome of FS-110: a blank of R 50 mm and t0 1 mm, a hemispherical punch of
      R 25 mm, a stroke of 20 mm at 2000 mm/s, and the rim clamped. The owner confirms
      it in the M1 demo.
    - FS-101 proposes defaults for SPEC.md: hourglass coefficients of 0.05, a tool speed
      of 2000 mm/s, the ramp time, the end time and the number of output states.
  - The string table:
    - formsim-api has one string table with three sections: API, CLI and app.
    - clap's own texts are exempt in M1.
  - Results and FS-106:
    - The results file carries each tool's name and mesh.
    - A ramp time of 0 means no ramp.
    - FS-106's energy test runs at a time-step factor of 0.2.
  - Test data and shared files:
    - FS-104's scaffold carries the published BH250 hardening curve (251 values) as test
      data.
    - The workspace entry for criterion is added by whichever of FS-104, FS-105, FS-106,
      FS-107 and FS-112 merges first.
  - FS-252's private comparison moved to FS-254 (local).
- **Scaffold decisions** (in the pull requests):
  - FS-104:
    - `Hardening::at` never panics. Below ε̄p = 0, which only a caller's error gives, a
      table continues its first segment.
    - Every evaluation of F counts toward the 50 iterations, including those of the bracket
      search.
  - FS-107:
    - The binary rule is 84 + 50n bytes. A parse error adds a size hint only for a file that
      holds a zero byte.
    - An ASCII file is read as bytes. A name may be in any encoding, a byte-order mark is
      skipped, and keywords may be in any case.
    - Zero area is tested before the unit is applied, so that the unit does not decide which
      triangles remain.
    - The vertex angles are computed with atan2, not acos.
    - The flip is (v0, v2, v1).
    - `sharp_edges`, `nodes` and `triangle_order` go beyond the task's interface.
- **Problems:**
  - A mutation of FS-104's reference made the uniaxial test loop for ever. The test now
    stops after 1000 steps.
  - The mutation script at first missed failures. cargo's `-q` mode prints a failing test
    only as a `---- name stdout ----` block.
  - FS-104's review found three test gaps that no mutation had covered:
    - a yield-check tolerance below 1e-9;
    - Newton's method without its bracket;
    - `beyond_table` on an elastic step.
  - Mutation testing found two weak tests in FS-107's scaffold.
  - FS-107's review round 1 found five promised behaviours that no test held. It also found
    a welding order that let the unit decide which triangles remain.
  - FS-107's round 2 found two problems:
    - The fold rule did not say how the angles are computed. With acos, the needle test's
      ratio is 4.8·10⁻⁶; with atan2 it is 0.875·10⁻⁶.
    - A size hint misled for text files.
  - FS-107's removal of triangles that become zero only after scaling has no test. No such
    triangle is known: a search of three million random f32 triangles found none. FS-107's
    note asks the reviewer to read that path.
  - The five-hour usage limit stopped FS-104's reviewer once, and SendMessage resumed it.
- **After the handoff, the benchmark papers.** The owner could not get the NUMISHEET'93 and
  NUMISHEET'96 proceedings. Instead the owner fetched three later papers that document the
  benchmarks:
  - Eggertsen & Mattiasson (2011);
  - Eggertsen, Mattiasson & Larsson (2011), on NUMISHEET 2011's benchmark 4;
  - Schwarze, Vladimirov & Reese (2011).

  What they give:
  - **The U-channel (FS-307):** together with two open sources, Ponthot et al. (ECCOMAS 2000)
    and Puso (LLNL report UCRL-MA-140587, 2000), the papers give:
    - the tools;
    - the three materials with their r-values;
    - the measured minimum, maximum and mean of θ1, θ2 and ρ at a blank holder force of
      2.45 kN.

    At 19.6 kN only the mild steel's average flange angle is known.
  - **The S-rail (FS-252):**
    - The papers give the geometry, the process and two of the three materials.
    - The measured punch force and key points are in figures only.
    - No source gives measured thinning or the tool cross-section.
    - FS-252's note proposes how its criteria change.
  - **The NUMISHEET'93 square cup** is fully specified, with measured draw-in. It is a
    candidate M2 benchmark, for the owner to decide.

  No further papers are needed now. `papers-needed.md` changes with the validation lane's
  preparation. Until then, STATUS.md still lists the two proceedings.
- **Next:**
  1. A Work session at xhigh for the five Ready tasks:
     - FS-017, FS-101 and FS-102 are tier A.
     - FS-104 and FS-107 are tier B.
     - FS-104 is labelled `numerics`, so the verifier runs beside its implementer.
     - The owner approves the contracts of FS-101 and FS-102 at the merge.
  2. A Preparation session at max for the remaining scaffolds:
     - FS-103, FS-109 and FS-112;
     - then FS-108 and FS-113;
     - and FS-011, FS-012 and FS-013.

## 2026-12-13 · Work session (Opus 5.5)

- **Started:** FS-005 (formsim-core) with implementer-a on `task/FS-005-formsim-core`, as
  pull request #9. FS-005 was the only Ready task.
- **Merged:** #9, FS-005 (c9bb535), after two review rounds. formsim-core now holds
  ADR-0005's Voigt and shear types, typed IDs, units, `CoreError`, the deterministic `gather`
  and ordered sums (bit-identical for 1 to 16 threads), SplitMix64 and the finite-difference
  checks, with 75 tests.
  - Round 1 requested changes. The Must fix was that a `::serde::` path in `define_id!` still
    passed the whole suite, because the crate's own tests can see serde. The fix renames
    serde inside formsim-core, so such a path no longer compiles. The eight Should fix
    points pinned the comparison rule of `check_gradient` and `check_jacobian` with tests
    against six surviving mutants, and fixed messages, docs and macro hygiene.
  - Round 2 approved.
- **Decided (the reviewer accepted the implementer's choices within the interface):**
  - Criterion 1's round trip is measured relative to the largest component of the state.
  - The finite differences divide by the stored distance (x + h) − (x − h), not by 2h.
  - `check_gradient` and `check_jacobian` fail any non-finite entry.
  - serde 1 is declared in `[workspace.dependencies]` as `serde_renamed`. The first crate
    that uses serde directly adds a plain `serde = "1"` entry.
- **Corrected:** criterion 13's values are SplitMix64 with Stafford's Mix13 finaliser, as in
  JDK 8 and splitmix64.c. Figure 16 of Steele, Lea and Flood (2014) prints MurmurHash3's
  finaliser instead. The values stand; the doc comment and a task note say so.
- **Filed:**
  - FS-017 (To Do, lane-core, M1):
    - `check_jacobian`'s single whole-matrix scale lets a wrong small entry pass, which
      matters for the tangent checks of FS-104, FS-105, FS-207 and FS-302;
    - a helper that runs a closure in pools of 1 to 16 threads.
  - FS-006's notes 10 to 13: Voigt conversions for FS-104, the serde entry, the tangent
    checks and `ordered_sum_n`'s per-call allocation for FS-235.
- **Problems:**
  - The five-hour usage limit stopped the round 1 reviewer at its start. After the reset,
    SendMessage resumed it with its context.
  - Pushing the Done board commit cancelled main's CI run on the merge commit. The next run
    covers the same code and passed.
- **Next:**
  1. FS-006, the tasks for M1 and M2, in a Preparation session at max. Its notes 1 to 13
     list what FS-004 and FS-005 added. The same session details FS-017 and writes the
     scaffolds that FS-011, FS-012 and FS-013 need.
  2. No task is Ready until that preparation work is done.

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
