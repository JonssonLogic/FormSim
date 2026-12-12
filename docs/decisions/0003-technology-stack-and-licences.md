# ADR-0003: Technology stack and licence policy

- Status: Proposed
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
- **Licences:** dependencies of the Rust workspace may use only MIT, Apache-2.0, BSD-2-Clause,
  BSD-3-Clause, ISC, Zlib and Unicode licences. `cargo-deny` enforces the list (`deny.toml`),
  and `cargo-about` generates the third-party notices for releases. Adding a licence to the
  list needs an ADR.
- **Avoid:** GPL code such as Gmsh, Triangle, the HDF5 and netCDF C libraries, nightly-only
  features such as `std::simd`, MKL as the default solver, packers such as UPX, and
  `irm | iex` script installers.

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

Pending: the owner reviews this ADR in FS-003's pull request. The stack and the licence
policy were accepted with the plan on 2026-12-11.
