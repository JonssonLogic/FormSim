---
id: FS-296
title: 'Refcalc: close() in the M1 script passes a NaN in its first argument'
status: Ready
assignee: []
created_date: '2027-01-02T12:21:55Z'
updated_date: '2027-01-02T17:24:21Z'
labels:
  - tier-c
  - lane-validation
milestone: m-2
dependencies: []
ordinal: 296000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from the review of FS-210 (#48, round 1), found by its author in round 2. `close(what, a, b)` in `tools/refcalc/fs_004_theory_m1.py`, the verifier's script for M1's theory chapters, passes when `a` is NaN: `max(abs(a), abs(b), floor)` keeps a NaN only when it comes first, `scale > 0` is then false, and the deviation becomes 0. A NaN in `b` fails, as it should, and so does an infinity in either position, but the deviation returned is then NaN. #48's script fixed the same gap in its own `close()` (`tools/refcalc/fs_210_shell_m2.py`, lines 110–120): a value that is not finite, in either position, records a failure and returns `math.inf`, so that a `max()` over the returned deviations shows it too. This task makes the M1 script's `close()` the same and runs the script, which must print "All checks agree." with its output unchanged. The task is ready without a scaffold: the work is in a Python script that no Rust test covers, and the criteria name the commands that show it, as FS-260 was ready without one for documentation.

**Requirements:** none.

**Owned paths:** `tools/refcalc/fs_004_theory_m1.py`, only its function `close()` and that function's docstring.

**Contracts:** none.

**Theory:** none; the script's reference values stay those of the M1 chapters. The model is `close()` in `tools/refcalc/fs_210_shell_m2.py`.

**Interface:** the signature stays, and so do the script's 37 calls of `close()`:

```python
def close(what, a, b, rel=1e-13, floor=0.0):
    """Check |a - b| <= rel * max(|a|, |b|, floor), with both values finite; return the
    relative deviation (inf if a value is not finite)."""
```

**Work, in order:**

1. Save the script's output before the change: `PYTHONUTF8=1 python tools/refcalc/fs_004_theory_m1.py > before.txt` (about 15 seconds; it needs numpy and mpmath, which the machine has). Keep `before.txt` and `after.txt` outside the repository.
2. In `close()`, after the two `float()` conversions, test both values with `math.isfinite` (the script already imports `math`). If either is not finite, call `check(f"{what}: {a!r} against {b!r} (not finite)", False)` and return `math.inf`. Otherwise keep the present three lines exactly as they are. Replace the docstring with the one above.
3. Run the commands of criteria 1 and 2 and put their output in the pull request.
4. Run the script again into `after.txt` and compare the two files (`diff before.txt after.txt`): they must be identical. Put the last line of the run and the empty diff in the pull request.

**Pitfalls:**

- Importing the script runs only its definitions, since its checks are under `if __name__ == "__main__":`. Its failures collect in the module's list `FAILURES`, so the commands of criteria 1 and 2 read that list after calling `close()`.
- Call `math.isfinite` on the floats, after the conversion, not on an mpmath or numpy value.
- Change nothing else in the script: no other comparison, no reference value and no tolerance. If the run after the change reports a failed check, a hidden NaN has come to light: stop and report it to the orchestrator, and the verifier recomputes the value before anything else changes.

**Out of scope:** the other comparisons that could hide a NaN in the same way: Python's `max()` and `min()` over deviations, about 70 calls in the six reference scripts, `compare()` and `maxabs()` in `fs_105_element_v0.py`, and `rel_vec()` in `fs_112_penalty_contact.py`. The orchestrator ran all six scripts on 2027-01-02 with `max()`, `min()` and `compare()` made to report a NaN argument: no check passes because of a hidden NaN. The only NaN is in the printed "largest |√A/a - 1|" of four runs that stop at a non-finite acceleration (`fs_106_explicit_loop.py`, line 1454, factor 0.9), which no check uses. So those stay as they are, and the other scripts too.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 close() records one failure and returns math.inf for each of (NaN, 1.0), (1.0, NaN), (inf, 1.0) and (1.0, -inf): a Python command that imports the script and makes the four calls prints inf four times and 4 for len(FAILURES) (FS-296's description; the model is close() in tools/refcalc/fs_210_shell_m2.py)
- [ ] #2 For finite values close() behaves as before: (0.0, 0.0) returns 0.0 with no failure, (1.0, 1.0 + 1e-14) returns a deviation below 1e-13 with no failure, (1.0, 1.1) records a failure, and (0.0, 1e-17) with rel=1.0 and floor=1e-16 passes through the floor (FS-296's description)
- [ ] #3 The script run after the change prints "All checks agree." and exits with status 0, and its whole output is identical to the run before the change (diff of the two outputs is empty; FS-296's description)
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Public items documented; the theory chapter updated if a formula changed
- [ ] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [ ] #6 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2027-01-02 · Opus 5.5 (orchestrator) · Detailed: owned path, the work in order and three criteria · Ready without a scaffold, as FS-260 was: the work is in a Python script that no Rust test covers, and the criteria name the commands that show it. DoD #7 removed (no user interface). The script runs in about 15 seconds and printed "All checks agree." on main at e80b051. A probe of all six reference scripts found no check that passes because of a hidden NaN; the description's "Out of scope" gives the one harmless NaN (a printed peak in the explicit-loop script), so no task was made for the wider pattern.
<!-- SECTION:NOTES:END -->
