# Validation

This folder holds FormSim's validation above the unit tests: the forming benchmarks of the
verification ladder (R-QA-01; ARCHITECTURE.md, "Testing and validation"), the demo script of
each milestone, and the validation log of their runs.

**Public validation uses published benchmarks and analytical solutions only (R-QA-03).** This
folder records FormSim's own numbers and compares them only with published results and with
analytical solutions. It never compares FormSim with another simulation code: such comparisons
stay in the private folder (CLAUDE.md, "Confidentiality").

| File | Content |
|---|---|
| [log.md](log.md) | The validation log: one entry per run of a benchmark or a demo, with the run time, the thread count, the machine and the values of its checks |
| [m1-demo.md](m1-demo.md) | M1's demo script: the dome stretch of `benchmarks/dome/`, end to end, from the command line to the viewer |

The benchmarks' projects live in `benchmarks/`, one folder each, with a README that gives the
setup. Later tasks add their reports here: the published forming benchmarks (FS-252, FS-307)
and the benchmark history, `bench-history.csv` (FS-601).

The M1 dome is a walking skeleton, not a benchmark: it has no published result to compare
with. Its checks are plausibility limits that show that the parts fit, not accuracy targets.
The published benchmarks follow in M2.
