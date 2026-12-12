# Task description template

The orchestrator writes every task's description with these sections, so that an implementer
of the task's tier can do it without guessing. Create the task with `backlog task create` and
pass the description with `-d`; add the acceptance criteria with `--ac`, the labels with `-l`,
the milestone with `-m` and the dependencies with `--dep`.

## Description sections

```markdown
<One paragraph: what the task delivers and why, and where it sits in the architecture.>

**Requirements:** <the SPEC.md requirement IDs the task serves, e.g. R-MAT-02, or "none"; tests that verify one say so in a doc comment: `/// Verifies R-MAT-02.`>

**Owned paths:** <the files and folders this task may change, e.g. crates/formsim-material/src/hill48.rs and crates/formsim-material/tests/hill48.rs>

**Contracts:** <the contracts it touches and their ADR, or "none">

**Theory:** <links to the docs/theory/ sections, e.g. docs/theory/material.md#hill48>

**Interface:**
<the public signatures the task must provide or keep, in a Rust code block; for tier B and C,
the scaffold that is already merged>

**Pitfalls:**
- <the traps known in advance: sign conventions, units, degenerate cases, determinism>

**Out of scope:** <what the task must not do; where that work goes instead>
```

## Acceptance criteria

Each criterion is one line that a test can check, with the reference value, its source and its
tolerance where it has a number:

```text
--ac "Hill48 with the course steel gives sigma45/sigma0 = 1.10838 (plan Appendix A [C]) within 1e-5"
--ac "The gradient matches central finite differences within 1e-7 at 100 random stress states (seed 1)"
--ac "cargo xtask check passes"
```

- Name the source of every number: the plan's Appendix A, a theory section, a paper with its
  equation or table, or the verifier.
- State tolerances as absolute or relative, and say why they are that size.
- Every criterion that says "any", "every" or "all" names the edge cases to test.

## Labels, dependencies and Definition of Done

- **Labels:** one tier (`tier-a`, `tier-b`, `tier-c`), one lane, and any of `numerics`,
  `contract` and `local` that apply.
- **Dependencies:** the tasks that must be Done first (`--dep FS-101,FS-102`).
- **Definition of Done:** the seven defaults are added automatically. Remove those that do not
  apply with `backlog task edit FS-NNN --remove-dod <n>`, starting with the highest number.
  For example, remove #7 (dialogs and UI strings) when the task has no user interface.

## Tier guide

- **Tier C (Haiku):** the scaffold and the tests define the work, so the job is mostly filling
  in function bodies. One or two files.
- **Tier B (Sonnet):** clear specification with some judgement. Several files in one crate.
- **Tier A (Opus):** design judgement, numerics that need the theory chapter in depth, or
  integration across crates.
