---
id: FS-273
title: Optimise the numerics crates in the dev profile
status: In Progress
assignee:
  - '@implementer-c'
created_date: '2026-12-25T09:14:32Z'
updated_date: '2026-12-25T09:15:23Z'
labels:
  - tier-c
  - lane-process
dependencies: []
ordinal: 273000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The test suite spends most of its time in unoptimised numerics: FS-106's dome tests take about 100 s of `cargo xtask check` in a debug build, because the element pass costs about 26 µs per element and step there. The owner decided on 2026-12-25 to optimise the numerics crates in the dev profile, so that local checks and CI, which both run the dev profile, get faster. The root `Cargo.toml` gets `[profile.dev.package.<crate>]` sections with `opt-level = 2` for the crates whose hot loops the tests drive: formsim-core, formsim-material, formsim-element, formsim-contact, formsim-geom and formsim-explicit. The workspace's own debug settings stay: debug assertions and overflow checks are separate settings and remain on.

**Requirements:** none (development speed).

**Owned paths:** the root `Cargo.toml` (the new profile sections only).

**Contracts:** none.

**Pitfalls:**
- Optimisation does not change floating-point results in Rust: the compiler neither reassociates nor contracts to FMA without explicit code, so the determinism tests and the bit-exact reference tests must still pass unchanged. If one fails, that is a bug to report, not a tolerance to loosen.
- Measure on the same machine, with a warm build cache, before and after: the test step's time from `cargo xtask check -q`, and the first, cold build's time, which grows.

**Out of scope:** the release profile; the benchmarks (they use the bench profile).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The root Cargo.toml sets opt-level = 2 in the dev profile for formsim-core, formsim-material, formsim-element, formsim-contact, formsim-geom and formsim-explicit, and changes nothing else
- [ ] #2 Every test passes unchanged, the determinism and bit-exact reference tests included
- [ ] #3 The pull request records, on one machine, the test step's time of cargo xtask check -q and a cold build's time, before and after
- [ ] #4 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [ ] #5 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-25 · Opus 5.5 (orchestrator) · Owner decision of 2026-12-25, from FS-106's handoff (#34): optimise the numerics crates in the dev profile.

2026-12-25 · Opus 5.5 (orchestrator) · Ready without a scaffold (one configuration file, no code). Claimed. Branch: task/FS-273-dev-opt-level. Agent: implementer-c.
<!-- SECTION:NOTES:END -->
