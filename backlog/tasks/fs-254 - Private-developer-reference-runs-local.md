---
id: FS-254
title: Private developer reference runs (local)
status: To Do
assignee: []
created_date: '2026-12-13T18:09:18Z'
updated_date: '2026-12-13T18:10:19Z'
labels:
  - tier-b
  - lane-devref
  - local
milestone: m-2
dependencies:
  - FS-008
  - FS-255
ordinal: 254000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Reference results for the public benchmark models and for private models, from the owner's own reference tools on the owner's machine: the S-rail, the multi-punch demo, a U-channel and the private models, with energies, tool forces, thinning and strains along sections, and forming-limit points exported to CSV. Everything (scripts, models, CSVs and provenance notes) stays in the private folder; nothing enters the repository, and no public text names the tools. It needs the owner's licence and runs only in a "Local tasks" session. An outline: detailed with the owner before it starts.

**Requirements:** none public; the private validation of SPEC.md's "Acceptance of version 1".

**Owned paths:** the private folder only.

**Contracts:** none.

**Theory:** none.

**Interface:** none.

**Pitfalls:** CLAUDE.md's confidentiality rules: nothing from this task in commits, pull requests, issues or other public text.

**Out of scope:** the comparisons themselves (FS-252, privately).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The reference CSVs and their provenance notes are in the private folder, and the repository holds nothing of them
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
<!-- DOD:END -->
