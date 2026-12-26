# Validation log

One entry per validation run, newest first: what ran, the build, the machine, the thread
count, the run time, and the values of the checks. The numbers are FormSim's own. Public
validation compares them only with published benchmarks and analytical solutions (R-QA-03;
[README.md](README.md)).

## 2026-12-26 · The M1 dome stretch (FS-110)

The dome of `benchmarks/dome/` ([its README](../../benchmarks/dome/README.md)), run as
[m1-demo.md](m1-demo.md) describes. Both domes pass every check.

- **Build:** FormSim from main at 77ade4b with FS-110's files, which change no code of the
  solver; release profile for `formsim`.
- **Machine:** a laptop with an Intel Core i7-11850H (8 cores, 16 threads, 2.5 GHz), 32 GB of
  memory and Windows 11 Pro; the processor was 15 % busy just before the full dome's run.

### The full dome, with `formsim run`

```text
cargo run --release -p formsim-cli -- run benchmarks/dome
```

- **Mesh:** 2688 elements, 2753 nodes; first time step 1.492e-7 s.
- **Threads:** 16, the default: as many as the machine runs at once (`log.txt`: "16 threads").
- **Run time:** 115.9 s, from the first line of `log.txt` to its last; 73 375 steps to
  t = 0.011 s, 21 states.
- **Exit status 0**, with the line
  `completed: 73375 steps to t = 0.011 s, 21 states, largest energy balance error 1.968 %`.
  That largest balance error is over every step, and it falls in the first 5 µs of contact,
  between t = 0.400 ms and 0.405 ms, while the punch's work is below 0.02 N·mm. The check
  below, like the task's, is over the history rows: 1001 rows, one every thousandth of the end
  time. From t = 1 ms on, no row's balance error exceeds 0.0001 %.
- **One warning:** from step 70 265 (t = 10.53 ms) on, ε̄p at an integration point of element
  495, next to the pole, lies past the BH250 table's last point, ε̄p = 0.5, and M1 continues
  the table's last segment (`api.run.beyond_table`; material.md, "Hardening"). The 20 mm
  stroke stretches the pole that far; the largest thinning at the end is 37.08 %.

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

Ekin/Eint is largest at the first history row after the first ramp, t = 1.0 ms, and stays
below 1 % from t = 1.6 ms on. Ekin itself is largest later, 22.8 N·mm at t = 6.6 ms, while
Eint grows far faster. The volume grows by the elastic dilatation of the biaxially
stretched sheet, (1 − 2ν)(σ1 + σ2)/E, about 0.2 % at 500 MPa.

### The coarse dome, in the test suite

```text
cargo test -p formsim-api --test m1_dome -- --nocapture
```

- **Mesh:** 429 elements, 456 nodes; first time step 4.340e-7 s.
- **Threads:** 16, the default of `RunOptions`.
- **Run time:** about 12 s for the test, in the test profile, which builds the numerics crates
  optimised.
- **No warning:** ε̄p stays within the BH250 table.

| Check | Limit | Value |
|---|---|---|
| The run completes | the file closed, 21 states, the last at t ≥ T = 0.011 s; the last history row at s = S = 20 mm, to 0.001 mm | closed, 21 states, the last at t = 0.011000085403162886 s; the last row at s = 20.000 mm |
| Balance error, the largest of the 1001 history rows | ≤ 1 % | 0.901 % |
| Kinetic energy over internal energy, the largest after the first ramp | ≤ 10 % | 6.096 % |
| Hourglass energy over internal energy, the largest after the first ramp | ≤ 10 % | 1.858 % |
| The largest thinning at the end: its node's distance from the punch's axis | ≤ 10 mm | 34.87 % at 3.40 mm |
| Thinning at nodes a quarter turn apart: the largest difference | ≤ 1 % of the largest thinning: 0.3487 % | 0.0284 % |
| Σ A·t at the end against the start | within 1 % | 7846.56 mm³ against 7834.88 mm³: +0.149 % |
| Punch force along +Z at half the stroke, s = 10.000 mm | > 0 | 10793.2 N |
| Punch force along +Z at the end, s = 20.000 mm | larger than at half the stroke | 26376.3 N |

The coarse dome's balance error of 0.901 % lies close to its limit. It is the row at
t = 0.561 ms, which falls on the impact of the four nodes around the pole, the first to touch
the punch: the punch's work is 0.79 N·mm there, and the penalty springs hold 0.41 N·mm of it.
Four rows, 44 µs, later the error is below 0.05 %, and from t = 1 ms on it stays below
0.005 %. The coarse mesh has no node at the pole (N = 13 is odd), so four nodes, each with
about the mass of an element 3.8 mm wide, meet the punch at once; the full dome meets it with
one node at the pole.
