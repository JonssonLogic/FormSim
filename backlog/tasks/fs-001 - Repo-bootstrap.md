---
id: FS-001
title: Repo bootstrap
status: Done
assignee: []
created_date: '2026-12-11T20:00:17Z'
updated_date: '2026-12-11T20:01:43Z'
labels:
  - tier-b
  - lane-process
milestone: m-0
dependencies: []
ordinal: 1000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Toolchain update, git, a Cargo workspace with all crates empty, dual licence (MIT OR Apache-2.0), toolchain pin, fmt/clippy/deny configuration, and CI on windows-latest. The public GitHub repo is created only after the owner confirms its name and account.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 CI is green on main
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-11 · Opus 5.5 · Toolchain 1.100.1 (MSVC) pinned; workspace with 16 empty crates + xtask; licences; rustfmt/clippy/cargo-deny config; CI on windows-latest runs `cargo xtask check`. Repo created: github.com/JonssonLogic/FormSim (public).
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Done. CI run 48863933140 green on main (fmt, clippy, test, doc, deny: all ok, 50 s). Branch protection is left to FS-002, which defines how task claims reach main.
<!-- SECTION:FINAL_SUMMARY:END -->
