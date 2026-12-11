---
id: FS-008
title: Private folder and machine setup
status: Done
assignee: []
created_date: '2026-12-11T20:00:21Z'
updated_date: '2026-12-11T20:01:44Z'
labels:
  - tier-b
  - lane-process
  - local
milestone: m-0
dependencies:
  - FS-001
ordinal: 8000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The private folder (synced, outside the repo) and its structure; a git-ignored formsim.local.toml with a committed template; cargo xtask doctor; the pre-commit and commit-msg hooks that block private names using the deny-list in the private folder; a developer setup guide; the owner's earlier reference material copied into the private folder.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 cargo xtask doctor passes on the owner's PC
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-11 · Opus 5.5 · Private folder set up outside the repo and the bootstrap private files moved there; formsim.local.toml (git-ignored) + committed template; `cargo xtask setup` installs pre-commit and commit-msg hooks; `cargo xtask doctor`; docs/process/dev-setup.md. Hooks tested: content, file name and commit message are blocked, a missing config blocks (fail closed), and an agent worktree falls back to the main tree's config.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Done. `cargo xtask doctor` passes on the owner's PC (0 failures, 0 warnings).
<!-- SECTION:FINAL_SUMMARY:END -->
