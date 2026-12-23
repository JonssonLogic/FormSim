# ADR-0009: Project schema, version 0

- Status: Accepted
- Date: 2026-12-22
- Needs owner: yes (contract and defaults)
- Tasks: FS-101

## Context

`formsim-project.json` is the project file, one per project folder (ARCHITECTURE.md, "Data
flow"). The app, the command line (R-API-02) and later the Python package read it through
`formsim-model`. It is a contract (ARCHITECTURE.md, "Contracts"), so its first version needs
an ADR and the owner's approval. Version 0 holds what the M1 dome-stretch test needs: a
generated blank, an inline material, rigid tools from STL files with a role and a motion
(fixed or prescribed: ADR-0004, R-PROC-01), the clamp of the blank's boundary, and the
settings of the forming run. FS-501 extends it to version 1, with face selections from
`.fsgeo` files and a migration.

The facts the design rests on:

- **Files are written by hand and by scripts** (R-API-02). A reader that ignored a misspelt
  optional field would run the project with the default, and nobody would notice.
- **A newer file** opened by an older FormSim must say that it is newer, not fail on a field
  that the newer version added.
- **Defaults change.** A default changed later must not change what an existing project
  means.
- **f64 values must survive** writing and reading bit for bit, so that a project read and
  written back is the same project. serde_json parses some decimal numbers one ulp off unless
  its `float_roundtrip` feature is on; FS-101's test of 1006 values fails without it.
- **Roles come only from explicit selections** (R-GEO-05; CLAUDE.md, "No hidden
  conventions").
- **FS-111 maps each problem to a message ID** of its string table (R-UX-04) and shows the
  cause and the fix (ARCHITECTURE.md, "Error handling"). Library crates never panic on user
  input.

The format, field by field with units, defaults and rules, is in
[docs/formats/project.md](../formats/project.md). This ADR records the choices behind it.

## Options

**How the file is read:**

1. **serde derive** on the types, with `deny_unknown_fields` and internally tagged enums:
   the least code. But `deny_unknown_fields` does not work together with `flatten` and needs
   care with internally tagged enums; serde's errors carry no JSON path; and reading the
   version before the rest needs a second parse.
2. **serde_json's `Value`, then a reader written by hand:** paths are easy. But `Value` sorts
   the members of an object (keeping their order needs the `preserve_order` feature and
   another dependency) and keeps only the last of a duplicated field, so the reader could
   neither name the first unknown field in document order nor reject a duplicate.
3. **A small JSON tree of FormSim's own, filled by serde_json's parser, then a reader written
   by hand:** the tree keeps the members of each object in document order, duplicates
   included. A few hundred lines more than option 1, but every error after the syntax names
   its place, and the order of the checks is explicit and tested.

**Unknown fields:** rejected, or ignored so that an older FormSim can read a newer file.
Ignoring them hides misspellings, and an older FormSim that ignores a field it does not know
runs a different project than the file describes.

**Choices between kinds** (the blank's shape, the hardening law, ...): an object with a
`type` field; an object keyed by the kind (`{"circle": {...}}`); or optional fields side by
side. The `type` field reads best and keeps one object per choice.

**How an error names a choice between kinds** (`FieldOfAnotherKind`, below): English words,
such as "yield function", which FS-111 would have to match as strings that the compiler does
not check; the object's key in the file, such as `yield_function`, as the error names the
kinds and the field, but still a string; or a small enum, whose `Display` gives the English
words, as `Expected` does for `WrongType`.

**Defaults:** written into every file, or left out when equal to the default. Leaving them
out makes a changed default change old projects.

**The axis of a motion:** normalised, or required to have unit length.

**The end time:** always required, or by default the end of the last motion. For the default,
what the file keeps:

1. **The time it gives,** filled in when the file is read, so that the written file records
   it. But after a save the end no longer follows the motions: a stroke lengthened from 20 to
   40 mm leaves the end at 11 ms, the motion's old end, and the run stops halfway without a
   problem. The same happens when a script edits a saved file.
2. **The field left out:** the end follows the motions, but it breaks the rule that every
   field is written.
3. **The rule written out,** `"end_time": "end_of_last_motion"`: every field is written, the
   end follows the motions, and a project reads back equal to the one written.

**The ramp time's default:** 0 (no ramps: the velocity jumps to V at t = 0, which sends a
shock through a blank that a tool touches at the start); a fixed time; or a fraction of S/V
(adapts to the stroke, but makes tr depend on S in a way the user does not see).

## Decision

**Reading (option 3).** `Project::from_json` parses the text with serde_json, with
`float_roundtrip` on, into an order-keeping tree, then reads the tree in this order and
stops at the first error:

1. the syntax (`Syntax`, with the line, and the column in characters, both from 1);
2. the top level is an object;
3. `format`, which must be `"formsim-project"`, then `version`, which must be the whole
   number 0 (`UnknownFormat`, `UnsupportedVersion`, each naming the value found and the
   format and version supported); neither may appear twice;
4. each object from the top down: a field that appears twice (`DuplicateField`), the `type`
   of a choice between kinds, the first field in document order that the object may not
   have, then the fields in the format's order (`MissingField`, `WrongType`). A field that
   only another kind of the choice has gives `FieldOfAnotherKind`, which names the object's
   kind and the kinds that have the field ("a "fixed" motion has no field "axis"; a
   "prescribed" motion has"), so that a wrong `type` is not mistaken for a field to delete. A
   field that no kind has gives `UnknownField`.

A syntax error carries its line and column, and `UnknownFormat` and `UnsupportedVersion`
name the `format` or the `version` field in their message. Every other error carries the
JSON pointer (RFC 6901) of its field, such as `/tools/1/motion/stroke`. `WrongType` carries
an `Expected` value (an object, a number, a count, one of these names, ...), and
`FieldOfAnotherKind` a `Choice` (`Shape`, `YieldFunction`, `Hardening`, `Geometry` or
`Motion`), with the kinds and the field named as the file names them. Both are enums rather
than English text, so that FS-111 can translate them; their `Display` gives the English
words of the messages. A UTF-8 byte order mark is ignored. Reading fills in the defaults of
omitted optional fields; it does not check the rules.

**Writing.** `Project::to_json` writes every field, defaults included, in a fixed order:
two spaces of indentation, arrays of numbers on one line, `\n` line ends and a final
newline. Numbers are written in the shortest form that reads back to the same f64, counts
as whole numbers. JSON has no NaN or infinity: such a number is written as `null`, which
reading rejects, so a project is validated before it is written.

**Unknown and duplicate fields are errors** at every level.

**The version rule.** `version` is a whole number. Every change to the format, even a new
optional field, increments it, because readers reject the fields they do not know. FormSim
reads its own version and, from FS-501 on, migrates older versions forward; it rejects a
newer version with an error that names the version found and the version it reads.

**Names.** Fields and names are snake_case English words, compared exactly. Choices between
kinds are objects with a `type`: the blank's `shape` (`rectangle`, `circle`), the
`yield_function` (`von_mises`), the `hardening` (`table`, `swift`), a tool's `geometry`
(`stl`) and its `motion` (`fixed`, `prescribed`). A later version adds a kind as a new `type`
value. Plain choices are strings: `role` (`die`, `punch`, `blankholder`), the STL file's
`unit` (`mm`, `m`, `inch`) and the boundary's `clamp` (`none`, `translations`, `all`).

**Roles** come only from `role`. A tool's `name` is free text for the user, unique among the
tools and compared exactly. Nothing reads meaning into a name or a file name (R-GEO-05).

**Required fields** are those the user must decide: everything except the defaults below.
That includes `flip_normals` (the contact side, docs/theory/geometry.md#normals), the STL
file's `unit` (R-GEO-03) and `yield_function`, which has one kind now and more later.

**Defaults** (SPEC.md, Defaults, where this ADR adds the rows marked new):

| Field | Default | Why |
|---|---|---|
| `motion.speed` | 2000 mm/s (new) | Within the usual 2 to 5 m/s for explicit forming (docs/theory/explicit.md#tool-motion), at its slow end, where inertia matters least |
| `motion.ramp_time` | 1 ms (new) | Each ramp covers V·tr/2 = 1 mm at the default speed, and a stroke of 20 mm takes 11 ms instead of 10. At the Standard level's time step the ramp spans thousands of steps. A fixed time is explicit; a stroke shorter than V·tr is reported, with the fix |
| `forming.end_time` | the end of the last motion, `"end_of_last_motion"` (new) | The largest T = S/V + tr over the prescribed motions (explicit.md#tool-motion); a time is required when no tool moves |
| `forming.time_step_factor` | 0.9 | SPEC.md |
| `forming.thickness_integration_points` | 7 | SPEC.md |
| `forming.hourglass` | 0.05 for rm, rb and rw (new) | The upper end of the range 0.01 to 0.05 of Belytschko, Lin and Tsay (1984), and the value of the reference values in docs/theory/shell.md#hourglass-control |
| `forming.output_states` | 20 (new) | States after the initial state, at equal intervals of time: enough for an animation of the forming, few enough to keep a results file small. A count, not an interval, so it does not depend on the run's length |

**The end time (option 3).** `end_time` is a number of seconds or the rule
`"end_of_last_motion"`, which is also what a left-out field reads as. In memory it is
`EndTime::At(t)` or `EndTime::EndOfLastMotion`, the default of `Forming`, and `to_json`
writes it as it is held. `Project::end_time` gives the time in s: t, or the largest S/V + tr
computed from the motions as they are, so the end follows every change to the motions, also
across a save. It is `None` when the rule finds no end, because no tool moves
(`EndTimeRequired`, at `/forming/end_time`) or a prescribed motion breaks a timing rule (the
motion's own problem, and none at the end time). All motions start at t = 0 in version 0.

**The axis** of a prescribed motion is normalised: its length does not matter, only that it
is not zero. `PrescribedMotion::unit_axis` divides by the largest component first, so that
a tiny or a huge axis normalises without underflow or overflow, and an axis along X, Y or Z
gives that unit vector exactly. Requiring unit length would make users write
0.7071067811865476 for an axis at 45°, and reject a file with a rounding error in the last
digit.

**Validation.** `Project::validate` returns every broken rule as a `Problem { path, kind }`,
in the order of the fields in the written file, which holds every field a path names.
`ProblemKind` has one variant per rule, 29 in all, carrying the values involved, and
`Display` gives `{path}: {cause}. Fix: {fix}` in English. Each rule is checked on its own
value, so one invalid value gives one problem: a number that is not finite gives `NotFinite`
and nothing else, and a rule that combines values (S ≥ V·tr, a motion's end, the order of a
table's points) is checked only on values that pass their own rules. S ≥ V·tr is evaluated
as `stroke >= speed * ramp_time`, and reported at `ramp_time`. A repeated tool name is
reported at the later tool, naming the first.

**A motion's end** T = S/V + tr, evaluated as written, must be finite and greater than 0
(`MotionEndOutOfRange`, reported at the motion, `/tools/i/motion`, after the problems of its
fields). It is the last timing rule, checked when S, V and tr pass theirs and S ≥ V·tr
holds. Without it, S = 1e300 mm at V = 1e-300 mm/s makes the end of the last motion
infinite, and S = 5e-324 mm at V = 2 mm/s with tr = 0 makes it 0, although every field
passes its own rule. `validate` does not check the computed end, so no problem would be
reported, and a run would start with that end. With it, the end of the last motion is valid
whenever every motion is, and only a project built or changed in memory holds a number that
is not finite.

The rules: every number finite; t0, h and the blank's width, height and radius > 0; ρ > 0,
E > 0 and 0 ≤ ν < 0.5; the table and Swift rules of docs/theory/material.md#hardening (at
least two points, ε̄p starting at 0 and strictly increasing, σy > 0 and never decreasing;
K > 0, ε0 > 0, 0 ≤ n < 1); at least one tool; unique tool names; a non-zero axis; S > 0,
V > 0, tr ≥ 0, S ≥ V·tr and an end S/V + tr that is finite and > 0; an end time > 0, and a
tool that moves for the end of the last motion; a time-step factor with 0 < factor ≤ 1; NIP
from 3 to 9; hourglass coefficients with 0 < r ≤ 0.1; at least one output state.

**The hourglass range, 0 < r ≤ 0.1,** contains BLT's 0.01 to 0.05 and allows up to twice
their largest value, for a user who sees hourglass modes in a coarse mesh. Zero is excluded:
it switches the control off, which version 0 does not offer. The bound keeps the time step:
on a square element of side a, with the lumped mass ρta²/4 per node, BLT's membrane resultant
gives the membrane hourglass mode the frequency ω = (2c/a)·√(rm (1 − ν²)), with c the plate
wave speed. At rm = 0.1 that is ω·a/c ≈ 0.6, well inside the central-difference limit
ω·Δt ≤ 2 for a step Δt ≤ a/c.

**The types.** `format` and `version` are not fields of `Project` but the constants
`Project::FORMAT` and `Project::VERSION`: a project in memory is always the current version.
`Forming::end_time` is an `EndTime`, the rule or a time, as the file holds it, and not an
`Option<f64>` whose `None` would have to mean the rule.
`ProblemKind`, `ReadError`, `Expected` and `Choice` are not `#[non_exhaustive]`, so that
FS-111's match over them stops compiling when a variant is added, until it has a message ID.

## Consequences

- FS-111 opens projects with `from_json` and `validate`, resolves each STL file against the
  project folder, and maps `ProblemKind`, `ReadError`, `Expected` and `Choice` to its string
  table.
- The runs (FS-106, FS-108) take the end time from `Project::end_time`, after `validate`
  reports no problem, and FS-111 shows the end of the last motion as a rule, with the time it
  gives now.
- Every later change to the format is a new version with a migration (FS-501), even an
  optional field. A FormSim reads no file newer than itself.
- The files are longer than the user's input, because every default is written. Diffs of
  project files stay readable: the order and the layout are fixed.
- A prescribed motion's curve is the stroke with half-cosine ramps. ADR-0004's
  `Prescribed(curve, axis)` with other curves, force-controlled tools and start times come
  as new `type` values and fields in later versions.
- **Follow-up work:** a warning when the density looks like kg/m³ (ρ > 1e-6 t/mm³) needs a
  warning channel that version 0's validation does not have; FS-111's diagnostics can add
  it. FS-111 also decides whether an absolute STL path or one with `\` is an error.

## Approval

Accepted by the owner on 2026-12-23, in FS-101's pull request (#16), after its third review:
the format, the version rule, the defaults and the hourglass range, as written.

Decided by the owner on 2026-12-22, in the first review of FS-101's pull request: the end
of the last motion is written as the rule (option 3 of "The end time"), and a motion's end
must be finite and greater than 0, a rule of its own reported at the motion.

Decided by the owner on 2026-12-23, in the second review: `FieldOfAnotherKind` names its
choice with a small public enum, `Choice`, whose `Display` gives the English words, as
`Expected` does, and not with English text (the last option of "How an error names a choice
between kinds").
