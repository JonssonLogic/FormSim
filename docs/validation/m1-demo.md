# M1 demo: the dome stretch, end to end

The owner's demo script for M1 (FS-110). The dome of `benchmarks/dome/` runs from the command
line, passes its plausibility checks and shows in the viewer: the walking skeleton works end
to end. If every step below holds, the owner approves the milestone.

The setup is in [benchmarks/dome/README.md](../../benchmarks/dome/README.md): a circular blank
of BH250, radius 50 mm and 1 mm thick, clamped at its rim, stretched 20 mm by a hemispherical
punch of radius 25 mm, without friction. The setup was a proposal: the owner confirms it too.

## Before you start

- A clone at the commit that merges FS-110, or later, with the tools of
  [dev-setup.md](../process/dev-setup.md).
- Run every command from the repository's root. They are written for PowerShell; the notes
  give Git Bash's form where it differs.
- The first command of each kind builds FormSim first, which takes a few minutes.
- The values below are those of the build in [log.md](log.md). A build with later changes to
  the solver can give other values; the checks' limits stay.

## 1. The test suite

```text
cargo test -p formsim-api --test m1_dome -- --nocapture
```

The 14 tests pass:

- both projects validate without diagnostics and mesh as the setup says: 2688 elements and
  2753 nodes for the full dome, 429 and 456 for the coarse one;
- the committed punch is the output of its script, `benchmarks/dome/punch.rs`, and the
  hemisphere of the setup: its largest chordal error is 0.0069 mm;
- the coarse dome runs through formsim-api and passes every check of step 5; the test prints
  its table, which is the coarse dome's table in [log.md](log.md);
- each check fails a value just past its limit, and only that check, and the checks' helpers
  work as their tests describe;
- the test of the full dome's results says that `FORMSIM_DOME_RESULTS` is not set; step 3 sets
  it.

## 2. The full dome with `formsim run`

```text
$run = cargo run --release -p formsim-cli -- run benchmarks/dome
$run
```

In Git Bash:

```text
run=$(cargo run --release -p formsim-cli -- run benchmarks/dome)
echo "$run"
```

`formsim run` prints the run folder on stdout, which `$run` keeps, and everything else on
stderr. It must show:

1. The progress, `t = … s of 0.011 s (… %)`, for about 2 minutes with 16 threads on the
   machine of the log.
2. One warning, near the end: `warning [api.run.beyond_table]: /material/hardening/points:
   from step 70265 (t = 0.010528900568646646 s) on, …`. The equivalent plastic strain at the
   pole passes the end of the BH250 table, ε̄p = 0.5, and M1 continues the table's last segment
   linearly, as docs/theory/material.md says. It is expected for this stroke and fails no
   check.
3. The last line: `completed: 73375 steps to t = 0.011 s, 21 states, largest energy balance
   error 1.968 %`, and exit status 0. The 1.968 % is the largest over every step: it falls in
   the first 5 µs of contact, while the punch's work is below 0.02 N·mm. The check of step 3
   is over the history rows, as the task specifies it, and gives 0.069 % ([log.md](log.md)).
4. `$run` holds the run folder, `benchmarks/dome\runs\<timestamp>`, which holds the results,
   `forming.fsres`, and the log, `log.txt`. The log's first line gives the thread count:
   `run started in …: 2688 elements, 2753 nodes, 16 threads, end time 0.011 s`.

`--threads N` after `run` sets the number of threads; the results do not depend on it
(R-EXP-02), only the run time does.

## 3. The checks of the full dome

```text
$env:FORMSIM_DOME_RESULTS = "$run\forming.fsres"
cargo test -p formsim-api --test m1_dome full_domes_results -- --nocapture
Remove-Item Env:FORMSIM_DOME_RESULTS
```

In Git Bash, one command:

```text
FORMSIM_DOME_RESULTS="$run/forming.fsres" cargo test -p formsim-api --test m1_dome full_domes_results -- --nocapture
```

The filter selects one test, `the_full_domes_results_pass_every_plausibility_check`, which
passes and prints the table of step 5. **The printed table is the evidence,** not the test's
"ok": without the variable, or with its name mistyped, the test checks nothing, prints the
note `FORMSIM_DOME_RESULTS is not set, so no full dome's results are checked`, and still
passes. A build's results do not depend on the thread count (R-EXP-02), so the log's build
gives the table's values with any `--threads`. A relative path in `FORMSIM_DOME_RESULTS` is
taken from the repository's root.

## 4. The viewer

```text
cargo run --release -p formsim-app -- "$run\forming.fsres"
```

This step also checks FS-113's criterion 6: the app starts and shows a results file passed on
the command line. The viewer must show:

1. A window titled `forming.fsres – FormSim`, and no dialog.
2. `State 1 of 21` at `t = 0.0 s`: the flat blank, a disc of radius 50 mm with its element
   edges, all in the colour of 0 %, and the grey punch just below it.
3. The colour bar `Thinning`, from `0.00 %` to `37.08 %`: the range over all states
   (`All states`).
4. **The animation:** `Play` runs through the 21 states and stops at the last. The punch rises
   20 mm, the blank forms a dome over it, and the thinning grows from the pole.
5. **The formed dome,** `State 21 of 21` at `t = 0.011 s`: the pole 19.9 mm above the blank's
   plane, the thinning largest at the pole, 37.08 %, and falling off toward the clamped rim, in
   rings about the punch's axis.
6. `This state` at the last state: the colour bar from `0.50 %` to `37.08 %`.
7. `Previous` and `Next` step through the states, and `Repeat` makes the animation start over.
   A drag with the left mouse button orbits, with the right or middle button pans, and the
   wheel zooms; `Fit the view` frames the scene again.

## 5. The checks and their values

The checks are FS-110's: plausibility limits for a walking skeleton, not accuracy targets.
The task expects the typical bugs (a lost force, a sign error, an hourglass mode, an
asymmetric pass) to break one of them by far. Two faults were tried on the coarse dome: a
punch whose normals face away from the blank does not start, and a punch whose axis tilts
1 mm off the Z axis over the stroke breaks the symmetry check by a factor of 8 (2.80 %
against 0.35 %). The full dome, from [log.md](log.md):

| Check | Limit | Value |
|---|---|---|
| The run completes | the file closed, 21 states, the last at t ≥ T = 0.011 s; the last history row at s = S = 20 mm, to 0.001 mm | closed, 21 states, the last at t = 0.011000117715670707 s; the last row at s = 20.000 mm |
| Balance error, the largest of the 1001 history rows | ≤ 1 % | 0.069 % |
| Kinetic energy over internal energy, the largest after the first ramp | ≤ 10 % | 5.790 % |
| Hourglass energy over internal energy, the largest after the first ramp | ≤ 10 % | 0.694 % |
| The largest thinning at the end: its node's distance from the punch's axis | ≤ 10 mm | 37.08 % at 0.00 mm |
| Thinning at nodes a quarter turn apart: the largest difference | ≤ 1 % of the largest thinning: 0.3708 % | 0.0053 % |
| Σ A·t at the end against the start | within 1 % | 7862.66 mm³ against 7850.83 mm³: +0.151 % |
| Punch force along +Z at half the stroke, s = 10.000 mm | > 0 | 10742.8 N |
| Punch force along +Z at the end, s = 20.000 mm | larger than at half the stroke | 26029.6 N |

What each check measures, in `crates/formsim-api/tests/m1_dome.rs`:

- **The run completes:** the results file is closed, with the initial state and 20 more, the
  last at the end of the punch's motion, T = S/V + tr = 11 ms; and the last history row,
  where the force at the end is read, lies at the end of the stroke, s = S = 20 mm, which T
  alone does not pin.
- **Balance error:** the energy balance error of docs/theory/explicit.md, "Energies", at every
  history row: one every thousandth of the end time, and one at each state.
- **Kinetic and hourglass energy:** each over the internal energy Eint, at every history row
  from the end of the first ramp, t ≥ 1 ms, on. A row whose Eint is not positive fails both:
  with a negative Eint, Ekin ≤ 10 % of Eint cannot hold, though the ratio is below 10 %, and
  a run without internal energy after the ramp has formed nothing.
- **The largest thinning:** the nodal thinning in %, as the viewer shows it, in the last state;
  the distance of its node from the punch's axis, the Z axis.
- **Symmetry:** the largest difference in nodal thinning in the last state between each node
  and the node that a quarter turn about the Z axis takes it to.
- **Volume:** Σ A·t over the elements, with the area from the nodes' positions and the
  element's thickness, in the last state against the first.
- **Punch force:** the +Z component of the force that the punch exerts on the blank, at the
  first history row at or past half the stroke, and at the last row.

## 6. Approval

If every step holds, the owner approves M1's demo and the dome's setup in an orchestrator
session, which records it on the board. A step that does not hold, or a part of the setup to
change, becomes a task.
