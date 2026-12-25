---
id: FS-277
title: >-
  Dev profile follow-ups from FS-273's review: the comment, a check of the
  package names
status: To Do
assignee: []
created_date: '2026-12-25T10:10:59Z'
labels:
  - tier-c
  - lane-process
dependencies:
  - FS-273
ordinal: 277000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-ups from FS-273's review (#37), which set opt-level 2 for the numerics crates in the dev profile:

1. **The comment** above the profile sections in the root `Cargo.toml` applies FS-106's element-pass figure (26 µs per element and step, one machine) to all six crates. Say instead why these crates are optimised (the tests drive their hot loops), that the test profile inherits the sections, and that Cargo's "Finished `dev` profile [unoptimized + debuginfo]" line still prints although these crates are optimised.
2. **A check that the sections name real packages:** a `[profile.dev.package.<name>]` with a misspelt name only warns. An xtask test (or a `cargo xtask check` step) that every such name is a workspace member would catch it.
3. **New numerics crates get a section too:** formsim-implicit (springback, M3) and any later crate whose tests drive hot loops. Say so in the comment, so that the task that creates such a crate adds its section.

**Requirements:** none (development speed).

**Owned paths:** the root `Cargo.toml` (the comment only), `xtask/` (the check and its test).

**Contracts:** none.
<!-- SECTION:DESCRIPTION:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Public items documented; the theory chapter updated if a formula changed
- [ ] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [ ] #6 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
- [ ] #7 Student-facing errors are dialogs with cause and fix; UI strings are in the string table
<!-- DOD:END -->
