# FormSim

FormSim is a sheet-metal forming simulation tool, built for teaching and research.

- A standalone app sets up a forming process, meshes the blank, runs explicit forming and
  implicit springback, and shows the results: thinning, strains, forming limit diagram,
  energies, tool forces and deviation from the CAD part.
- A thin SolidWorks add-in picks the tool faces and sends them to the app. Without
  SolidWorks, the app imports STEP, IGES, STL and OBJ files directly.
- Everything the app does can also be scripted: from the command line with JSON project
  files, and from Python.

**Status:** early development. Nothing is usable yet; the repository holds the project
foundation (milestone M0). [SPEC.md](SPEC.md) says what version 1 must do, and
[ARCHITECTURE.md](ARCHITECTURE.md) how it is built. [STATUS.md](STATUS.md) shows the task board, and
[docs/process/workflow.md](docs/process/workflow.md) explains how the project is run: AI
agents implement and review the tasks, and the owner approves contracts and milestones.

## Building

FormSim is written in Rust and builds on Windows with the MSVC toolchain. The toolchain
version is pinned in `rust-toolchain.toml`; rustup installs it automatically.

```text
cargo build
cargo xtask check    # formatting, lints, tests, docs and licence checks, as in CI
cargo xtask help     # the other development tasks
```

Contributors who work with the project's private reference data also follow
[docs/process/dev-setup.md](docs/process/dev-setup.md).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted for
inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed
as above, without any additional terms or conditions.
