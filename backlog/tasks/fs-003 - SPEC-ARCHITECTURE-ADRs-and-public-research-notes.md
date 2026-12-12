---
id: FS-003
title: SPEC, ARCHITECTURE, ADRs and public research notes
status: Done
assignee:
  - '@orchestrator'
created_date: '2026-12-11T20:00:18Z'
updated_date: '2026-12-12T23:23:52Z'
labels:
  - tier-a
  - lane-process
  - contract
milestone: m-0
dependencies:
  - FS-001
ordinal: 3000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
SPEC.md (requirements with IDs, each linked to tests and tasks), ARCHITECTURE.md (components, data flow, contracts, public APIs, threading and determinism, error handling, performance budget), ADR-0001 to ADR-0008, and docs/research/ (the planning research, scrubbed for publication, plus a literature list and docs/research/papers-needed.md).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The owner has reviewed SPEC.md, ARCHITECTURE.md and the ADRs
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-12 · Opus 5.5 (orchestrator) · Wrote SPEC.md, ARCHITECTURE.md, ADR-0001 to ADR-0008 and the public research notes (branch task/FS-003-spec-architecture, #6) · Pull request open; waits for the reviewer, then the owner (acceptance criterion 1) · On approval: set the ADRs Accepted with their Approval lines, then merge · Open question for the owner: the points under "For the owner" in #6's body · cargo xtask check -q

2026-12-12 · Opus 5.5 (orchestrator) · Review rounds 1–3 on #6: changes requested, then approve, then approve (head 49553e1). Waits for the owner: approve SPEC.md, ARCHITECTURE.md and ADR-0001 to ADR-0008, and the items under 'For the owner' in #6's body (four new licences in ADR-0003, the Lecture-level added mass, two kinds of run, the performance budget). Follow-up for FS-109 and FS-701: move OFL-1.1, Ubuntu-font-1.0 and CDLA-Permissive-2.0 into [[licenses.exceptions]] for epaint_default_fonts and webpki-roots.

2026-12-12 · Opus 5.5 (orchestrator) · The owner approved SPEC.md, ARCHITECTURE.md and ADR-0001 to ADR-0008 in a 'Your decisions' session: BSL-1.0 for any crate, the three data licences only as exceptions for epaint_default_fonts and webpki-roots; the mass-scaling target is a step before the time-step factor (about 84 % added mass at Lecture); the two kinds of run, the performance budget, ADR-0005's conventions and the smaller items as written. Recorded in 8c532c8 (ADRs Accepted) and in a comment on #6. Round 4 reviews 8c532c8.

2026-12-13 · Opus 5.5 (orchestrator) · Review rounds 4 and 5 on #6: approve (8c532c8, with two Should fix wording points), then approve (9b222d4). Merged.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged as deaf563 (#6). SPEC.md, ARCHITECTURE.md, ADR-0001 to ADR-0008 (Accepted by the owner on 2026-12-12) and the public research notes.
<!-- SECTION:FINAL_SUMMARY:END -->
