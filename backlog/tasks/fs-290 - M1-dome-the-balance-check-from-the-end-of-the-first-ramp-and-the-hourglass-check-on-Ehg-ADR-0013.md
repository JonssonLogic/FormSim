---
id: FS-290
title: >-
  M1 dome: the balance check from the end of the first ramp, and the hourglass
  check on |Ehg| (ADR-0013)
status: Ready
assignee: []
created_date: '2026-12-26T06:30:47Z'
updated_date: '2026-12-27T06:34:53Z'
labels:
  - lane-validation
  - tier-c
dependencies:
  - FS-110
ordinal: 290000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
M1's dome checks after ADR-0013 (#43, decided by the owner on 2026-12-26), in the test file of FS-110 and the validation documents. The energy balance error at a contact onset is the explicit scheme's own error, not a defect: with central differences, trapezoidal work and a constant step, Ekin + Wint − Wc = Σa Δt²|fa|²/(8 ma), where fa is the net force on node a, which at explicit.md's penalty k = 0.1 m/Δt² is 2.5 % of the penalty energy wherever the contact force dominates. The coarse dome's row at t = 0.5612 ms, on the impact of the four nodes around the pole, holds 0.901 % against the 1 % limit; from t = tr = 1 ms on, every row stays below 0.005 % (coarse) and 0.0001 % (full). ADR-0013 decided: (1) the dome's balance check counts the history rows from the end of the first ramp on, t ≥ tr, like the kinetic and hourglass checks, and its limit stays 1 %; (2) `formsim run` keeps printing the largest balance error over every step, so nothing changes in the CLI or the string table here; (3) the hourglass check bounds |Ehg|/Eint ≤ 10 % from tr on, so that a negative hourglass energy of real size, a sign error, fails it. The scaffold (#45, merged as 9ed792c) holds the two new helpers with `todo!()` bodies, `energy_checks` with FS-110's wiring, one coarse-dome run that the tests share, and five ignored tests; the work is the helpers, their use in `energy_checks`, the wording, the table, and the documents.

**Requirements:** none (M1's plausibility checks; the checks panel of R-RES-09 comes later).

**Owned paths:** `crates/formsim-api/tests/m1_dome.rs`; `docs/validation/log.md` (a new entry at the top; the entry of 2026-12-26 stays as it is, since the log is a record); `docs/validation/m1-demo.md` (sections 1 and 5). No code outside the test file changes, and no CHANGELOG line: nothing a user sees changes.

**Contracts:** none. ADR-0013 is the record that CLAUDE.md requires for the loosened balance check; the hourglass check only becomes stricter.

**Theory:** `docs/theory/explicit.md#energies` (the balance error and its denominator); ADR-0013, "Context" (the identity and the dome's values).

**Interface:** the scaffold, in `crates/formsim-api/tests/m1_dome.rs`:

```rust
// todo!() in the scaffold:
fn largest_after(times: &[f64], values: &[f64], from: f64) -> f64;
fn largest_magnitude_ratio_after(times: &[f64], numerators: &[f64], denominators: &[f64], from: f64) -> f64;

// Done in the scaffold with FS-110's wiring, which step 2 changes; Checks::of takes its values:
fn energy_checks(history: &History) -> [f64; 3]; // the balance error, Ekin/Eint, Ehg/Eint

// Done in the scaffold: one coarse-dome run for every test that needs it.
struct CoarseDomeRun { checks: Checks, history: History, diagnostics: Vec<String> }
fn coarse_dome_run() -> &'static CoarseDomeRun;

// #[ignore = "FS-290"]; remove the attributes and change nothing else in them:
fn the_balance_check_counts_the_rows_from_the_end_of_the_first_ramp_on();
fn the_hourglass_check_bounds_the_magnitude_of_the_hourglass_energy();
fn the_energy_checks_of_a_history_count_the_rows_from_the_first_ramp_on();
fn the_table_gives_the_two_changed_checks_in_their_new_rows();
fn the_coarse_domes_energy_checks_count_the_rows_from_the_first_ramp_on();
```

**The work, in order:**

1. The bodies of `largest_after` and `largest_magnitude_ratio_after`, as their doc comments say; `largest` and `largest_ratio_after` already handle a NaN and an empty set.
2. `energy_checks`: the balance error becomes `largest_after(&history.time, &history.balance_error, RAMP_TIME)`, and Ehg/Eint becomes `largest_magnitude_ratio_after(&history.time, &history.hourglass, &history.internal, RAMP_TIME)`; Ekin/Eint stays. Its doc, the doc comments of the fields `balance_error` and `hourglass_ratio`, and the doc of `Checks` say what they hold now (FS-110's checks with ADR-0013's two changes).
3. `Checks::failures`: the balance check's message becomes `a balance error above 1 % after the first ramp`, and the hourglass check's `an hourglass energy whose magnitude is above 10 % of the internal energy after the first ramp`. Change the same two strings, and nothing else, in `each_check_fails_alone_just_past_its_limit`: a test that names a message follows the message's wording, which weakens nothing.
4. `Display for Checks`: the balance row becomes `| Balance error, the largest after the first ramp | ≤ 1 % | {:.3e} % |`, and the hourglass row `| Magnitude of the hourglass energy over internal energy, the largest after the first ramp | ≤ 10 % | {:.3} % |`. The balance error is printed as `{:.3e}` because after the ramp it lies far below 0.001 %, which `{:.3}` prints as 0.000 %. The balance row no longer prints the number of history rows, so nothing reads the field `rows` any more, and clippy fails on it as dead code: remove the field from `Checks`, and its value from `Checks::of` and from `plausible()`. `Checks::of` keeps its local `rows`, which gives the last row.
5. `plausible()`: the coarse dome's values from the new log entry; its doc keeps saying where they come from.
6. Run the three steps of `docs/validation/m1-demo.md` that make the values: step 1 (the coarse dome in the test suite), step 2 (the full dome with `formsim run`, in the release profile, about 2 minutes plus the build) and step 3 (`FORMSIM_DOME_RESULTS` set to that run's `forming.fsres`).
7. `docs/validation/log.md`: a new entry at the top, `## YYYY-MM-DD · The M1 dome under ADR-0013's checks (FS-290)`, with what the log's header asks for (the build, the machine, the threads, the run time), both domes' tables as the tests print them, and one paragraph on what changed and why, with a link to ADR-0013.
8. `docs/validation/m1-demo.md`: section 1 says "The 19 tests pass" (14 before), and its list names the new tests in a few words; section 5 shows the full dome's table from the new entry, and its "What each check measures" describes the balance check (the history rows from tr on, ADR-0013) and the hourglass check (|Ehg| over Eint).

**Pitfalls:**
- The row at t = tr itself counts: `>=`, not `>`. Times are in s, and `RAMP_TIME` is 0.001 s.
- Only Ehg's sign is dropped. A row whose Eint is not positive, −0.0 included, still makes the ratio NaN, which fails the check: |Ehg|/|Eint|, |Ehg/Eint| or a guard Eint ≥ 0 would let such a row pass.
- `f64::max` drops a NaN, and `max_by(f64::total_cmp)` drops one with its sign bit set, as x86 makes them; `largest` drops neither. Build both helpers on `largest`.
- The coarse dome's Ehg is never negative, so its run gives the same hourglass value whether `energy_checks` takes `largest_magnitude_ratio_after` or `largest_ratio_after`; the synthetic history of `the_energy_checks_of_a_history_count_the_rows_from_the_first_ramp_on` tells them apart.
- The full dome's run writes `benchmarks/dome/runs/<timestamp>/`, which git ignores; commit nothing from it.

**Out of scope:** the figure that `formsim run` prints and its threshold (FS-230, FS-234, FS-279; ADR-0013 decision 2); the CLI and the string table; the solver.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 largest_after gives the largest value of the rows with t ≥ from, and NaN for a NaN among them, whatever its sign bit, or for none: a balance error of 2 % at t = 0.5 ms passes the 1 % check, one of 1.01 % at t = tr = 1 ms fails it (ADR-0013, decision 1; the_balance_check_counts_the_rows_from_the_end_of_the_first_ramp_on)
- [ ] #2 largest_magnitude_ratio_after gives the largest |Ehg|/Eint of the rows with t ≥ from, and NaN for a non-positive Eint, −0.0 included, a NaN or no row: Ehg = −1.01 at Eint = 10 fails the 10 % check, −1.0 passes, and a negative Ehg before tr does not count (ADR-0013, decision 3; the_hourglass_check_bounds_the_magnitude_of_the_hourglass_energy)
- [ ] #3 energy_checks takes both helpers: on a synthetic history it gives a balance error of 0.0001, Ekin/Eint 0.1 and |Ehg|/Eint 0.101 from tr on (the_energy_checks_of_a_history_count_the_rows_from_the_first_ramp_on); on the coarse dome, Checks::of's balance value is the largest of the rows from tr on, which ADR-0013's table puts below 0.005 % (over every row: 0.901 %), and its hourglass value the largest |Ehg|/Eint from tr on (the_coarse_domes_energy_checks_count_the_rows_from_the_first_ramp_on)
- [ ] #4 The checks' messages and table rows have the description's wording, the balance error printed in percent with {:.3e} (the_table_gives_the_two_changed_checks_in_their_new_rows); each_check_fails_alone_just_past_its_limit names the new messages and is otherwise unchanged; the field rows is gone
- [ ] #5 Both domes pass every check: the coarse dome in the test suite, and the full dome's results from a new formsim run through FORMSIM_DOME_RESULTS (m1-demo.md, steps 1 to 3)
- [ ] #6 docs/validation/log.md has a new entry at the top with both domes' tables, the build, the machine, the threads and the run time; the balance errors from tr on are below 0.005 % (coarse) and 0.0001 % (full) as ADR-0013's table gives them, or the entry explains the difference
- [ ] #7 docs/validation/m1-demo.md says 19 tests in section 1, and its section 5 has the full dome's new table and describes the balance and hourglass checks as ADR-0013 decided
- [ ] #8 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-26 · Opus 5.5 (orchestrator) · Decided by the owner in the decisions session: ADR-0013 (#43), the orchestrator's recommendation on each question. 1(a): the dome's balance check from t ≥ tr, limit 1 %. 2(i): `formsim run` keeps the per-step figure until M2's energy accounting decides the reported figure (notes added to FS-230, FS-234 and FS-279). 3(a): the hourglass check on |Ehg|/Eint ≤ 10 %. The needs-owner label is removed; the task keeps the test and document changes, and a Preparation session writes its criteria and scaffold.

2026-12-27 · Opus 5.5 (orchestrator) · Detailed in the Preparation session: description (the work in order, the wording, pitfalls), 8 criteria, DoD 4, 6 and 7 removed (no public items or formula, nothing a user sees, no UI). Scaffold: #45 (task/FS-290-scaffold), checked against a reference implementation (all 17 tests pass) and 15 mutations (14 killed; the survivor, the hourglass ratio without the magnitude in Checks::of, is in the Pitfalls for the review).

2026-12-27 · Opus 5.5 (orchestrator) · Round 1 of #45 requested changes: the field rows that step 4 leaves unread (clippy), no test of the table rows, and the hourglass wiring that no test saw. The scaffold now has energy_checks and two more ignored tests (19 in all), and the description and criteria 1 to 4 and 7 say so.

2026-12-27 · Opus 5.5 (orchestrator) · The scaffold merged as 9ed792c (#45) after three review rounds; round 2's five Should fix points went in before the merge (the table test's input, an assertion with Eint = +0.0, two docs) and round 3 approved them. Ready. The sentence on the sign of Ehg goes into shell.md with FS-210's chapter.
<!-- SECTION:NOTES:END -->
