---
id: FS-101
title: Project schema v0
status: Done
assignee:
  - '@implementer-a'
created_date: '2026-12-13T18:07:48Z'
updated_date: '2026-12-23T06:57:22Z'
labels:
  - tier-a
  - lane-api
  - contract
milestone: m-1
dependencies:
  - FS-005
ordinal: 101000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The first version of FormSim's project file, `formsim-project.json`, in `formsim-model`: the Rust types, reading and writing JSON, and validation. Version 0 holds what the M1 dome-stretch test needs (a blank, a material, rigid tools with prescribed motions, a clamped boundary and the forming settings) and nothing more; FS-501 extends it to version 1 with a migration. The file is a contract (ARCHITECTURE.md, "Contracts"): the implementer designs it within the requirements below, writes ADR-0009 with "Needs owner: yes" and a format reference, and the merge waits for the owner's approval. FS-111 opens projects through it, and FS-108 runs them from the command line (R-API-02).

**Requirements:** R-API-02 (JSON project files), R-GEO-05 (roles only by explicit selection), R-PROC-01 (the data of fixed and prescribed motions; FS-106 moves the tools).

**Owned paths:** `crates/formsim-model/` (all of it); `docs/decisions/0009-project-schema-v0.md`; `docs/formats/project.md` (new: the format reference); `SPEC.md`, the Defaults table only. Shared files (implementer.md's hard rules): ADR-0009's row in `docs/decisions/README.md`; one CHANGELOG line; the Cargo.toml lines and Cargo.lock for serde and serde_json: a plain `serde = "1"` entry under `[workspace.dependencies]` (formsim-core keeps `serde_renamed`, see its comment there) and serde_json's `float_roundtrip` feature.

**Contracts:** `formsim-project.json` version 0, new, recorded in ADR-0009 (Needs owner: yes). The pull request carries the `contract` label.

**Theory:**
- ARCHITECTURE.md: "Data flow" (the project folder), "Contracts" (the versioning rule), "Error handling".
- ADR-0004 (the kinds of tool motion; schema v0 holds Fixed and Prescribed) and ADR-0005 (units: mm, tonne, s, N, MPa).
- `docs/theory/mesh.md` (the blank's inputs), `docs/theory/material.md#elasticity` and `#hardening` (the material's rules), `docs/theory/explicit.md#tool-motion` (S, V, tr and S ≥ V·tr), `docs/theory/shell.md#hourglass-control` (rm, rb, rw) and `#through-thickness-integration` (NIP), `docs/theory/geometry.md#stl-import` (the unit is required) and `#normals` (flipping is the user's choice).

**Interface:** the implementer designs the types, and ADR-0009 fixes them. FS-111 needs this shape; names may change in the ADR:

```rust
/// formsim-project.json, version 0.
pub struct Project { /* format, version, blank, material, tools, boundary, forming */ }

impl Project {
    /// Checks the format and the version first, then parses; does not validate values.
    pub fn from_json(text: &str) -> Result<Project, ReadError>;
    /// Every field, defaults included, in a fixed order, ending with a newline.
    pub fn to_json(&self) -> String;
    /// Every problem, in document order; empty when the project is valid.
    pub fn validate(&self) -> Vec<Problem>;
}

/// Where (a JSON pointer such as /tools/1/motion/stroke) and what. Display gives the cause
/// and the fix in English; FS-111 maps the kind to a message ID of the string table.
pub struct Problem { pub path: String, pub kind: ProblemKind }

/// One variant per validation rule, carrying the values involved.
pub enum ProblemKind { /* ... */ }

/// Syntax (line and column), unknown format or version, unknown field (its path), missing
/// field, wrong type.
pub enum ReadError { /* ... */ }
```

Version 0 holds:
- **Top level:** `format` (the string `formsim-project`) and `version` (0), read before anything else.
- **Blank:** a rectangle (corner, width, height) or a circle (centre, radius) in the plane z = z0 with the normal +Z, the initial thickness t0 and the target element size h (mesh.md).
- **Material,** inline (the library comes with FS-206): the density ρ in t/mm³, E, ν, the yield function (von Mises only) and the hardening, a table of (ε̄p, σy) points or Swift (K, ε0, n).
- **Tools,** a list. Each has a name (free text for the user, unique, never interpreted), a role (die, punch or blankholder: an explicit field), an STL file (a path relative to the project folder) with its unit (mm, m or inch, required, no default), a flip flag, and a motion: fixed, or prescribed with an axis, the stroke S, the speed V and the ramp time tr, where V and tr are optional, with the defaults proposed below. All prescribed motions start at t = 0 in version 0.
- **Boundary:** the clamp of the blank's boundary nodes: none, the translations, or all six degrees of freedom (the M1 dome clamps its rim).
- **Forming settings:** the end time (default: the end of the last motion, the largest S/V + tr), the time-step factor (default 0.9, SPEC.md), NIP (3 to 9, default 7, SPEC.md), the hourglass coefficients rm, rb and rw, and the output: the number of states, written at equal intervals of time after the initial state.

Validation rules, each a `ProblemKind`: every number finite; t0, h and the blank's sizes > 0; ρ > 0, E > 0 and 0 ≤ ν < 0.5; the table and Swift rules of material.md#hardening (at least two points, ε̄p starting at 0 and strictly increasing, σy > 0 and non-decreasing; K > 0, ε0 > 0, 0 ≤ n < 1); at least one tool; unique tool names; a non-zero axis (the ADR says whether other axes are normalised or must have unit length); S > 0, V > 0, tr ≥ 0 and S ≥ V·tr; an end time > 0, which must be given when no tool moves; a time-step factor in (0, 1]; NIP in 3..9; hourglass coefficients within a range the ADR states, containing BLT's 0.01 to 0.05; at least one output state.

**Defaults to propose:** SPEC.md's Defaults table gains rows for the hourglass coefficients (0.05 each, the values of shell.md's reference values), the tool speed (2000 mm/s, within explicit.md's 2 to 5 m/s), the ramp time, the end time (the end of the last motion) and the number of output states. The owner approves them with the ADR (FS-006, note 4).

**Pitfalls:**
- serde_json parses some decimal numbers one ulp off unless its `float_roundtrip` feature is on; without it, f64 values do not survive a round trip.
- `#[serde(deny_unknown_fields)]` does not work together with `#[serde(flatten)]`, and needs care with internally tagged enums: test an unknown field at every level.
- Read the version before the rest of the document, so that a newer file gives the version error, not an error about a field that the newer version added.
- Write every field, defaults included, so that changing a default later does not change what an existing project means.
- No `HashMap` or `HashSet` in the types: their order would make the output unstable.
- Units are FormSim's own (ADR-0005): steel's density is 7.85e-9 t/mm³; 7850 is kg/m³. The ADR may add a warning for that.
- Roles come only from the role field. Nothing reads meaning into tool names or file names (CLAUDE.md, "No hidden conventions").

**Out of scope:** friction, symmetry, mass scaling, solve levels, the rolling direction, force-controlled tools, start times and sequences of motions, springback and other operations, the closed position (R-GEO-09), `.fsgeo` files and face selections (FS-221, FS-501); migrations (FS-501); reading STL files and checking that they exist (FS-107, FS-111); the string table and dialogs (FS-111).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A version 0 project with every field set, the example in docs/formats/project.md (which a test reads), reads, writes and reads back to an equal value, and writing it twice gives identical bytes
- [x] #2 f64 values survive writing and reading bit for bit: 1000 random values (SplitMix64 seed 1) spread over magnitudes from 1e-300 to 1e300, plus 0.1, 7.85e-9 and 5e-324, placed in the example's fields
- [x] #3 Reading checks the format and the version first: an unknown format string or a version of 1, -1 or "0" gives an error that names the value found and the version supported, also when the file has unknown fields as well
- [x] #4 Reading rejects an unknown field at every level (top level, blank, material, hardening, a tool, a motion, the forming settings) with an error that names its JSON path
- [x] #5 A project that omits every optional field reads with SPEC.md's defaults (time-step factor 0.9, NIP 7, hourglass coefficients 0.05, the tool speed 2000 mm/s, the ADR's ramp time, the end time at the end of the last motion, the ADR's number of output states), and to_json writes them all
- [x] #6 validate() reports each blank and material rule with its JSON path: t0, h, width, height and radius that are 0, negative or not finite; density 0; E 0; ν of -0.1 and 0.5; a table with one point, a first ε̄p of 0.001, a repeated ε̄p, a decreasing σy, and σy 0; Swift with K 0, ε0 0, n -0.1 and n 1 (material.md#hardening)
- [x] #7 validate() reports each tool and settings rule with its JSON path: no tools, two tools with the same name, a zero axis, S 0, V 0, tr -1e-3, S < V·tr (explicit.md#tool-motion), no moving tool and no end time, an end time of 0, time-step factors 0 and 1.01, NIP 2 and 10, a negative hourglass coefficient, and 0 output states
- [x] #8 Each invalid case alone gives exactly one problem (no follow-on problems); projects holding as many invalid cases as can coexist (one value per field), together covering every rule, give every problem in document order; and the example gives none
- [x] #9 Every problem's Display names the field and gives a cause and a fix in English, and ProblemKind is an enum that carries the values involved, so that FS-111 can map each kind to a message ID
- [x] #10 Roles come only from the role field (R-GEO-05): giving the tools reversed names, swapping their STL file names and naming a die "punch" changes no role and no validation result
- [x] #11 ADR-0009 (Needs owner: yes) records the format, the version rule, the defaults and the options weighed; docs/formats/project.md documents every field with its unit, default and rule; SPEC.md's Defaults table gains the proposed defaults
- [x] #12 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance tests pass, with the evidence in the pull request
- [x] #2 cargo xtask check is green
- [x] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [x] #4 Public items documented; the theory chapter updated if a formula changed
- [x] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [x] #6 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-15 · Opus 5.5 (orchestrator) · Claimed. Branch: task/FS-101-project-schema. Agent: implementer-a.

2026-12-22 · Opus 5.5 · `formsim-project.json` version 0 in formsim-model: types (`project.rs`), an order-keeping JSON tree on serde_json's parser (`json.rs`), `Project::from_json` (`read.rs`), `Project::to_json` (`write.rs`), and `Project::validate` with 28 `ProblemKind`s and English messages (`validate.rs`); `docs/formats/project.md`, ADR-0009, SPEC.md's defaults · all 77 tests pass and `cargo xtask check` is green; ADR-0009 is Proposed and needs the owner's approval before the merge; the PR lacks the `contract` label because the repository has none · follow-up: a warning when the density looks like kg/m³ (ρ > 1e-6 t/mm³) needs a warning channel, which suits FS-111's diagnostics; FS-111 decides whether an absolute STL path or one with `\` is an error; STATUS.md lists ADR-0009 once regenerated · open questions for the owner: the proposed defaults (ramp time 1 ms, 20 output states, hourglass coefficients 0.05) and the hourglass range 0 < r ≤ 0.1 · `cargo test -p formsim-model`; `cargo xtask check -q`

2026-12-22 · Opus 5.5 (orchestrator) · Owner decisions on #16's round 1 Should fix 1 and 2 (ADR-0009): (1) with no end time set, the file stores the rule: to_json writes "end_time": "end_of_last_motion", and a file without end_time still reads as that rule, so the end follows later changes to the motions and the file round-trips exactly. (2) A motion's end S/V + tr must be finite and > 0, as part of its timing rule, with a new problem kind (such as MotionEndOutOfRange) reported at the motion: 29 rules. Both go into this fix round and ADR-0009.

2026-12-22 · Opus 5.5 (orchestrator) · Paused. Round 1 of #16 is fixed in 63ddbe3 and 12e3bb4 with both owner decisions: EndTime { EndOfLastMotion (default), At(f64) }, written as "end_of_last_motion", and ProblemKind::MotionEndOutOfRange at the motion (29 rules); 88 tests, CI green. New public API: EndTime, Expected::NumberOr, ReadError::FieldOfAnotherKind. Next: round 2 re-review of 12e3bb4; then the owner approves ADR-0009 (format, version rule, SPEC defaults: ramp 1 ms, 20 output states, hourglass 0.05 within 0 < r ≤ 0.1, speed 2000 mm/s, end at the last motion), and the merge. Follow-ups to file at the merge: point explicit.md's and shell.md's 'defaults go into SPEC.md with FS-101' lines at SPEC.md; explicit.md's ramp formulas divide by tr (0/0 at tr = 0), for the theory or FS-106; FS-111: validate before saving (a non-finite number is written as null), map LengthUnit to formsim-geom's, test that every valid project builds its hardening table, a warning channel for a density that looks like kg/m³, decide whether an absolute STL path or one with a backslash is an error; FS-108: escape control characters in error text.

2026-12-23 · Opus 5.5 (orchestrator) · New session: branch freed; a new reviewer re-reviews 12e3bb4 (round 2).

2026-12-23 · Opus 5.5 (orchestrator) · Blocked: #16's round 2 verdict requested changes at 12e3bb4, the second in a row on tier A, so the escalation rule needs the owner. The verdict found no bug. Must fix: two test gaps (a motion whose ramps break S >= V·tr and whose S/V + tr overflows must give only StrokeShorterThanRamps; the first field in document order decides between UnknownField and FieldOfAnotherKind). Should fix: ADR-0009's 'Without it' sentence, FieldOfAnotherKind::choice is English text in the contract (the file key or a small enum instead; settle before the owner approves ADR-0009), syntax errors at a line break are reported at column 1 of the next line, stale docs. Unblocked by the owner's decision on a new fix round and on choice.

2026-12-23 · Opus 5.5 (orchestrator) · Owner decisions on #16's round 2: (1) unblocked; a new implementer-a fixes round 2's Must fix and Should fix points on the existing branch, then round 3. (2) ReadError::FieldOfAnotherKind::choice becomes a small public enum (such as Choice { Shape, YieldFunction, Hardening, Geometry, Motion }) whose Display gives the English words, as ADR-0009 already does for Expected; ADR-0009 records it.

2026-12-23 · Opus 5.5 (orchestrator) · Fix round 2 pushed (6b075ad..490b520: the two Must fix tests, the public Choice enum, the line-break column by serde_json's is_eof(), ADR-0009's reason for a motion's end, docs); 91 tests, CI green. Round 3 approved 490b520 (one optional wording point). Waiting for the owner's approval of ADR-0009 before the merge.

2026-12-23 · Opus 5.5 (orchestrator) · The owner approved ADR-0009 as written: the format, the version rule, the defaults (speed 2000 mm/s, ramp 1 ms, end_of_last_motion, hourglass 0.05, 20 output states) and the hourglass range 0 < r <= 0.1. The orchestrator set it Accepted in 458c8d1; a scoped round 4 re-review of that commit, then the merge. Round 3's optional wording point (Choice called 'a list', as Expected is) is not adopted.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged as bc4b0ed (#16), after four review rounds; the owner accepted ADR-0009. formsim-project.json version 0: an order-keeping reader with JSON-pointer errors, a writer that writes every field, and validate() with 29 rules; SPEC.md's new defaults. Follow-ups: FS-260 (theory), notes on FS-106, FS-108 and FS-111.
<!-- SECTION:FINAL_SUMMARY:END -->
