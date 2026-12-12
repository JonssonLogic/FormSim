# ADR-0003: Technology stack and licence policy

- Status: Accepted
- Date: 2026-12-12
- Needs owner: yes (licence policy)
- Tasks: FS-003

## Context

FormSim is public under `MIT OR Apache-2.0`, built on Windows laptops, and developed mostly
by AI agents, including smaller models. The stack has to be permissively licensed, build with
one command, be well known to the models, and be fast enough for explicit forming. The
research behind the choices is in `docs/research/03-rust-ecosystem-meshing-formats.md` and
`docs/research/04-solidworks-2026-api.md`.

## Options

- **Languages:** C++ (the usual choice for solvers, but slower to develop safely, and builds
  are harder to reproduce) or Rust (memory safety, one build tool, good parallelism).
- **GUI:** egui (immediate mode, plain Rust structs), Slint (its own UI language; GPL or
  royalty-free with attribution), iced (slow release cadence), Tauri (two languages, large
  arrays across the boundary) or Bevy (a game engine with frequent breaking releases).
- **Sparse direct solver:** faer (pure Rust) or MKL PARDISO (fast, but hundreds of MB of
  DLLs, x86-only, speed varies on AMD).
- **Meshing:** Gmsh (GPL), Triangle (not free for commercial use), or a mesher of our own on
  spade.
- **Result files:** HDF5 or netCDF (C libraries) or a chunked format of our own.
- **STEP and IGES:** Open CASCADE (LGPL, the only mature open kernel that reads both and
  evaluates exact normals), Rust kernels (cannot read STEP or IGES yet), or commercial kernels.

## Decision

- **Rust** for the engine, solvers, app and command line: stable Rust, pinned in
  `rust-toolchain.toml`, edition 2024. Prefer pure-Rust crates, so that `cargo build` is the
  whole build.
- **Main crates:** faer (sparse LLᵀ and LDLᵀ) and nalgebra (small fixed-size matrices);
  rayon (parallel loops); spade and robust (constrained Delaunay); eframe/egui with wgpu,
  egui_plot and rfd (GUI); serde and serde_json, memmap2, bytemuck and lz4_flex (files);
  clap, tracing and thiserror (plumbing); the `windows` crate with Media Foundation (MP4
  export); velopack (installer and updates); PyO3 and maturin (Python); approx, proptest and
  criterion (tests and benchmarks). The versions are pinned in `Cargo.toml` and
  `Cargo.lock`.
- **C#** for the SOLIDWORKS add-in: an SDK-style `net48` x64 project on the raw SOLIDWORKS
  API (SOLIDWORKS 2026 runs on .NET Framework 4.8.1), with no NuGet dependencies.
- **Open CASCADE** (OCCT 8, LGPL-2.1 with its exception) only inside the separate converter
  executable (ADR-0002), shipped with its licence notice and a source offer.
- **Licences:** dependencies of the Rust workspace may use only these licences, given as
  SPDX identifiers. `deny.toml` holds the same list, and `cargo-deny` enforces it.
  - Code, for any crate: `MIT`, `Apache-2.0`, `Apache-2.0 WITH LLVM-exception`,
    `BSD-2-Clause`, `BSD-3-Clause`, `ISC`, `Zlib`, `BSL-1.0` and `Unicode-3.0`.
  - Data shipped inside a crate, only for the crate named: `OFL-1.1` and `Ubuntu-font-1.0`
    for `epaint_default_fonts` (egui's default fonts), and `CDLA-Permissive-2.0` for
    `webpki-roots` (the root certificates that velopack's updater uses). In `deny.toml` these
    are `[[licenses.exceptions]]`, not entries in the general allow-list, so that no other
    crate brings them in unnoticed.

  A throwaway `cargo deny check licenses` on the main crates above (2026-12-12) needed exactly
  these: `BSL-1.0` comes in through eframe's clipboard support (`clipboard-win`,
  `error-code`), the two font licences through `epaint_default_fonts`, and
  `CDLA-Permissive-2.0` through `webpki-roots`. All four are permissive. `cargo-about`
  generates the third-party notices for releases, with the licence texts these require.
  Adding a licence to the list, or an exception, needs an ADR.
- **Avoid:**
  - Gmsh, which is GPL;
  - Triangle, which forbids commercial use;
  - the HDF5 and netCDF C libraries, which would break the build that needs only
    `cargo build`;
  - nightly-only features such as `std::simd`, MKL as the default solver, packers such as UPX,
    and `irm | iex` script installers.

## Consequences

- A new dependency is a review item: its licence must be on the list, and the pull request
  says why it is needed (docs/process/review-checklist.md).
- Upgrades of fast-moving crates (egui ships a breaking release every 6–8 weeks) are
  deliberate tasks, not side effects.
- faer is essentially maintained by one person. The springback solver keeps it behind a
  small wrapper (FS-302), so another backend can be added if needed.
- The add-in cannot use NuGet packages, because SOLIDWORKS ignores binding redirects in
  add-ins; it uses the built-in `DataContractJsonSerializer`.

## Approval

Accepted by the owner on 2026-12-12. The stack and the licence policy were accepted with the
plan on 2026-12-11. Of the four licences found in FS-003, the owner allowed `BSL-1.0` for any
crate and the three data licences only as exceptions for the crates that carry them. The
alternatives were to allow all four for any crate, or to allow none: turn off eframe's
`default_fonts` and `clipboard` features, ship fonts under a listed licence, and replace
velopack's update download.
