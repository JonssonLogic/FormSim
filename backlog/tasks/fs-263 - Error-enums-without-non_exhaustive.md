---
id: FS-263
title: 'Error enums without #[non_exhaustive]'
status: Done
assignee:
  - '@implementer-c'
created_date: '2026-12-23T22:52:41Z'
updated_date: '2026-12-24T22:11:08Z'
labels:
  - tier-c
  - lane-core
milestone: m-1
dependencies: []
ordinal: 263000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The owner's decision of 2026-12-23: the error enums of the workspace's crates are not `#[non_exhaustive]`. The crates are internal (`publish = false`). FS-111 maps every variant to a message ID with an exhaustive match, so a new variant stops formsim-api from compiling until it has an ID, instead of reaching a user without one. formsim-model's enums already follow this (ADR-0009), and so do the new MeshError (FS-103's scaffold, #21), ContactError (FS-112) and RenderError (FS-109). There is no scaffold: the compiler and the existing tests check the change.

**Requirements:** none.

**Owned paths:**

- the attribute and doc comment of `CoreError` (`crates/formsim-core/src/error.rs`), `ElementError` (`crates/formsim-element/src/error.rs`), `GeomError` (`crates/formsim-geom/src/error.rs`), `MaterialError` (`crates/formsim-material/src/error.rs`) and `ResultsError` (`crates/formsim-results/src/error.rs`);
- ARCHITECTURE.md, "Error handling": one bullet;
- any match arm elsewhere that the change makes unreachable (none is known).

**Contracts:** none. The change to these crates' APIs is the owner's decision.

**Theory:** none.

**Interface:** unchanged, apart from the attribute.

**Pitfalls:** only error enums lose the attribute. `DType` and `FileEnd` (`crates/formsim-results/src/container.rs`) and the reader's view structs (`crates/formsim-results/src/reader.rs`) are not error types, and they keep it.

**Out of scope:** formsim-api's own public types (ADR-0011, FS-111).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 CoreError, ElementError, GeomError, MaterialError and ResultsError are not #[non_exhaustive]; DType, FileEnd and the reader's view structs still are
- [x] #2 ARCHITECTURE.md's Error handling says that the error enums of the workspace's crates are not #[non_exhaustive], and why: the facade maps every variant with an exhaustive match (FS-111)
- [x] #3 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance tests pass, with the evidence in the pull request
- [x] #2 cargo xtask check is green
- [x] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [x] #4 Public items documented; the theory chapter updated if a formula changed
- [x] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-23 · Opus 5.5 (orchestrator) · Created from the owner's decision on FS-111's question. Ready without a scaffold: the change is an attribute, which the compiler checks.

2026-12-24 · Opus 5.5 (orchestrator) · Claimed. Branch: task/FS-263-error-enums. Agent: implementer-c.

2026-12-24 · Haiku 5.5 (implementer-c) · Removed `#[non_exhaustive]` from CoreError, ElementError, GeomError, MaterialError and ResultsError, each with a doc paragraph, and added the ARCHITECTURE.md Error handling bullet · all 5 check steps pass; DType, FileEnd and the reader and writer view structs keep the attribute · follow-up: none new; FS-111 is the first match that depends on the change · none · `cargo xtask check`
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged as be7aca5 (#27). The five error enums of the internal crates drop #[non_exhaustive]; ARCHITECTURE.md requires a wildcard-free match in the facade and the app.
<!-- SECTION:FINAL_SUMMARY:END -->
