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
  - FS-251
ordinal: 254000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Reference results for the public benchmark models and for private models, from the owner's own reference tools on the owner's machine: the S-rail, the multi-punch demo, a U-channel and the private models, with energies, tool forces, thinning and strains along sections, and forming-limit points exported to CSV, and their comparison with FormSim's runs of the same models (the public ones set up by FS-251, the private ones locally). Everything (scripts, models, CSVs, comparisons and provenance notes) stays in the private folder; nothing enters the repository, and no public text names the tools. It needs the owner's licence and runs only in a "Local tasks" session. An outline: detailed with the owner before it starts.

**Requirements:** none public; the private validation of SPEC.md's "Acceptance of version 1".

**Owned paths:** the private folder only.

**Contracts:** none.

**Theory:** none.

**Interface:** none.

**Pitfalls:** CLAUDE.md's confidentiality rules: nothing from this task in commits, pull requests, issues or other public text.

**Out of scope:** the public comparison with the published NUMISHEET'96 data (FS-252).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The reference CSVs and their provenance notes are in the private folder, and the repository holds nothing of them
- [ ] #2 The comparison of FormSim's runs with the reference runs is written in the private folder, and the repository holds nothing of it
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 The acceptance criteria are met, with the evidence in the private folder; there is no pull request
- [ ] #2 The handoff note on the board says only what was done and that the record is in the private folder, with no tool or private model named
<!-- DOD:END -->
