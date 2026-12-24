---
id: FS-266
title: Check Markdown links and anchors in the documents
status: To Do
assignee: []
created_date: '2026-12-24T22:12:23Z'
labels:
  - tier-c
  - lane-process
dependencies: []
ordinal: 266000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Follow-up from the review of FS-260 (#28). Nothing checks the Markdown links and anchors in the tracked documents: FS-260 pointed explicit.md and shell.md at SPEC.md's Defaults (SPEC.md#defaults), and a renamed heading would break those links without any warning. Options: a step in cargo xtask check that resolves every relative link and its #anchor (GitHub's slug rules), or a narrower test that compares SPEC.md's Defaults with the code's constants. Low priority. Owned paths, criteria and tests come with the detailing.
<!-- SECTION:DESCRIPTION:END -->
