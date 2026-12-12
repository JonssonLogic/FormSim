# Planning research report: Rust ecosystem, meshing, file formats, packaging

> Written by a research subagent during the FormSim planning session (December 2026).
> Published by FS-003 with light edits: the section on reading and writing another solver's
> files was removed, because FormSim does neither (SPEC.md, "Not in scope"). The plan's
> decisions are in SPEC.md, ARCHITECTURE.md and `docs/decisions/`; where they differ from
> this report, they win. Crate versions are those of December 2026.

I couldn't find any published benchmark of faer's sparse solver against PARDISO or CHOLMOD, so the solver choice below rests on features and licence, not measured speed. Benchmarking it on our own matrices should be the first task.

Tags: **[V]** confirmed in a primary source this session (December 2026). **[M]** from memory, not re-checked. **[J]** my judgement or estimate.

**Before anything else:** stable Rust is now 1.100 and egui 0.38 needs Rust 1.95, so run `rustup update`; the installed 1.94 is too old. [V]

## 1. Linear algebra

**Recommendation**
- Sparse direct solver: **`faer` 0.24.4** (MIT).
- Fill-reducing ordering: METIS nested dissection via `metis` 0.2.2, which builds the C code itself (crate MIT/Apache, METIS Apache-2.0). Pass it to faer as `SymmetricOrdering::Custom`.
- Element matrices (e.g. the 24×24 shell stiffness): **`nalgebra` 0.35** (Apache-2.0) fixed-size types.
- `glam` 0.34 (MIT/Apache) for viewer maths only.

**Why**
- [V] faer covers what the springback tangent needs:
  - Cholesky (LLᵀ) and LDLᵀ, in simplicial and supernodal form.
  - A supernodal LBLᵀ with pivoting inside each supernode, for indefinite matrices.
  - AMD or a custom ordering.
  - Separate symbolic and numeric phases, so the symbolic step is reused across Newton iterations.
  - Multithreading through rayon.
- [J] Pure Rust keeps the build to `cargo build`. It also builds natively for Windows-on-ARM laptops, where MKL cannot run.
- [J] Rough size: a 240–300k DOF shell mesh is a 2-D surface, so nested-dissection theory suggests a factor of about 1–2 GB and a few seconds per factorization on 8 cores. Measure this in week 1.

**MKL PARDISO option**
- [V] `pardiso-wrapper` 0.1.5 (Apache-2.0, Oxford control group) loads `mkl_rt.dll` at run time and is x86_64 only.
- [V] oneMKL's licence allows redistribution with no royalties.
- [J] Offer it only as an optional backend: the DLLs are hundreds of MB and speed on AMD CPUs varies.

**Iterative solvers (PCG + AMG)**
- [V] All available crates are young: `kryst` 4.3 (MIT, first released June 2025), `scirs2-sparse` 0.6.6, `nalgebra-sparse-linalg` 0.1.10.
- [J] Shell stiffness matrices are badly conditioned, and AMG for shells needs special handling of rigid-body modes. Leave this out of v1.

**Worth watching:** [V] `rivrs-sparse` (February 2026, Apache-2.0) is a symmetric-indefinite solver with stronger pivoting, built on faer. Its README says much of it was written with Claude Code.

**Risks**
- [V] faer is essentially one maintainer and has moved to Codeberg.
- [J] faer's limited pivoting is weaker than PARDISO's for strongly indefinite matrices. Add regularization, a residual check and a fallback.

**Links:** [faer cholesky docs](https://docs.rs/faer/latest/faer/sparse/linalg/cholesky/index.html), [faer benchmarks](https://faer.veganb.tw/benchmarks/), [MKL licence FAQ](https://www.intel.com/content/www/us/en/developer/articles/tool/onemkl-license-faq.html), [rivrs-sparse](https://docs.rs/crate/rivrs-sparse/0.1.0)

## 2. Parallelism and performance

**Recommendation:** `rayon` 1.12, using a two-pass "compute, then gather" pattern.
- Explicit step:
  1. A parallel element loop writes each element's forces into a per-element buffer.
  2. A parallel node loop sums them through a node-to-element index (CSR).
- Implicit assembly: precompute where each element entry lands in the sparse matrix, then gather by that slot the same way.

**Why [J]**
- No atomics are needed. [M] The standard library has no atomic f64, and compare-and-swap loops are slow.
- Results are bit-identical for any thread count, so golden-file tests stay usable for AI agents.
- Graph colouring would have to be redone after every adaptive remesh; this pattern needs no colouring.
- Per-thread buffers cost (threads × DOF) memory plus a reduction every step.
- For energy sums, use fixed-size chunks summed in order rather than `par_iter().sum()`, which is not reproducible.

**SIMD**
- [V] `std::simd` is still nightly-only (std 1.100 docs, November 2026).
- [V] Safe `#[target_feature]` functions are stable since Rust 1.86, and AVX-512 intrinsics since 1.89.
- [V] `pulp` 0.22.3 (MIT) picks the instruction set at run time and is what faer uses. `wide` 1.7.1 (Zlib/MIT/Apache) is fixed at compile time.
- [J] The default x86_64 target assumes only SSE2. Start with scalar loops and add pulp only in kernels that profiling shows are hot.

**Precision**
- [V] Ansys says implicit runs are more sensitive to round-off, recommends double precision for explicit runs over about 200,000 cycles, and puts the cost at about 30% more run time.
- [J] Use f64 for all solver state and f32 for stored results and the GPU.

**Layout [J]:** `Vec<[f64;3]>` for nodal arrays and contiguous per-element arrays. Move to SIMD-blocked layouts only if profiling demands it.

**Links:** [std::simd status](https://doc.rust-lang.org/stable/std/simd/index.html), [Rust 1.86](https://blog.rust-lang.org/2025/04/03/Rust-1.86.0/), [Ansys double precision](https://lsdyna.ansys.com/double-precision/)

## 3. GUI and 3D viewer

**Recommendation:** `eframe`/`egui` 0.38 (wgpu is the default renderer), `egui_plot` 0.39 and `rfd` 0.18 for file dialogs. Use the `wgpu` that eframe re-exports (latest wgpu is 31.0.1) rather than adding a separate wgpu dependency.

**Why [J]:** it is one language, the UI state is plain structs, there is no separate UI language or event wiring, and models have seen a lot of egui code. That makes it the best fit for lower-tier agents.

**3D viewport**
- [V] egui's `CallbackTrait` (`prepare`/`paint`) embeds custom wgpu drawing, as in the `custom3d_wgpu` demo.
- [J] Implementation notes:
  - Fringe colours: look the scalar up in a 1-D colour-map texture.
  - Per-element (constant) fringes need vertices that are not shared between elements.
  - Wireframe: draw a separate list of element edges; GPU line mode would show the quad diagonals.
  - Picking: CPU ray casting (80k triangles is cheap).
  - Animation: stream one state per frame (about 0.5 MB at 40k nodes).

**FLD scatter of 40k points**
- [V] egui_plot rebuilds every marker on the CPU at each repaint, and users report slowdowns at 10⁵–10⁶ points.
- [J] 40k points is probably fine with small markers. The fallback is to draw the points ourselves in a wgpu callback.

**Rendering into a .NET host's window: yes.**
- [V] wgpu can draw into an existing Win32 window handle (`SurfaceTargetUnsafe::RawHandle`). The handle must belong to the calling thread, and the Vulkan backend needs the module instance handle set.
- [V] Audio-plugin frameworks do exactly this inside other programs' windows: `truce-gpu` on DX12, and `egui-baseview` 0.9 with its wgpu feature (built on egui 0.37).
- [V] SolidWorks' `ITaskpaneView::DisplayWindowFromHandlex64` takes a window handle.
- [J] Keep the renderer as a library independent of eframe. For SolidWorks, ship it as a C-ABI DLL that renders on the host's UI thread without running its own event loop.

**Alternatives [V]**
- Slint 1.19: GPLv3, or royalty-free with mandatory attribution, or commercial; it uses its own UI language.
- iced 0.14 (December 2025, slow release cadence).
- Tauri 2.13: TypeScript plus Rust, with large arrays passed between them.
- Bevy 0.20: a game engine with a breaking release about every 4 months.

**Risks [V]:** egui ships a breaking release every 6–8 weeks (0.35 in June, 0.38 in December 2026), so pin versions and upgrade deliberately. egui-baseview trails egui by one version.

**Links:** [CallbackTrait](https://docs.rs/egui-wgpu/latest/egui_wgpu/trait.CallbackTrait.html), [SurfaceTargetUnsafe](https://wgpu.rs/doc/wgpu/enum.SurfaceTargetUnsafe.html), [egui_plot performance issue](https://github.com/emilk/egui_plot/issues/18), [SolidWorks DisplayWindowFromHandlex64](https://help.solidworks.com/2025/English/api/sldworksapi/SolidWorks.Interop.sldworks~SolidWorks.Interop.sldworks.ITaskpaneView~DisplayWindowFromHandlex64.html), [Slint licences](https://slint.dev/terms-and-conditions)

## 4. Meshing

**(a) Quad mesh of a flat blank with holes**
- [V] Building blocks: `spade` 2.15.1 (MIT/Apache) does constrained Delaunay triangulation with refinement (minimum angle, maximum area, holes excluded). `robust` 1.2 provides the geometric predicates.
- [V] I found no Rust implementation of Blossom-Quad, Q-Morph or paving.
- [V] Gmsh's Blossom-Quad relies on the Cook–Rohe Blossom IV matching code. The only Rust weighted-matching routine is `rustworkx-core`'s `max_weight_matching`, which is O(n³).
- **Recommendation [J]:**
  1. Triangulate at twice the target element size.
  2. Pair triangles greedily, best quality first.
  3. Split everything into quads (each triangle into 3, each quad into 4).
  4. Smooth, keeping boundary nodes on the outline.
- The alternative is a structured interior grid with a boundary-fitted layer; uniform squares suit adaptive refinement.

**Gmsh and Triangle licences**
- [V] Gmsh 4.15.2 is GPL-2+, and its exception covers only Netgen, METIS, OpenCASCADE and ParaView. Building it into closed-source software needs a commercial licence.
- [J] Linking Gmsh statically or dynamically makes the combined program GPL. Running `gmsh.exe` as a separate process on files does not; ship its licence and a source offer.
- [V] Triangle may not be distributed commercially without the author's licence.

**(b) Tool surfaces from STEP without a CAD add-in**
- [V] OpenCASCADE (OCCT) 8.0, released May 2026, is LGPL-2.1 with an exception (per the 7.9 docs; I assume unchanged). Its `BRepMesh_IncrementalMesh` takes a linear (chordal) deflection and an angular deflection.
- [V] Rust options:
  - `opencascade` 0.3.0: LGPL, little use.
  - `cadrum` 0.9.3: MIT bindings that download a prebuilt static OCCT 8.0.2 for MSVC. It was created in March 2026 and has had 45 releases since.
  - `truck-stepio` 0.3.0 (2024): its docs say STEP input will come "further down the road".
  - Formlabs `foxtrot`: experimental, last pushed in 2022.
- **Recommendation [J]:** a small C++ `step2mesh.exe` built against the OCCT DLLs once in CI and called as a subprocess, so the main app stays `cargo build`-only. Evaluate `cadrum` alongside it and check that it exposes surface parameters and normals.

**(c) Exact vertex normals**
- [V] `BRepLib_ToolTriangulatedShape::ComputeNormals` evaluates the CAD surface at each node's UV coordinates. `Poly_Triangulation::ComputeNormals` only averages facet normals.
- [M] Flip normals on faces with reversed orientation.
- [J] Keep duplicate vertices across sharp edges.
- [V] For smooth contact, use Nagata patches; the Neto/Oliveira/Menezes/Alves group at Coimbra applied them to forming tools.

**Links:** [spade refinement](https://docs.rs/spade/latest/spade/struct.RefinementParameters.html), [Gmsh licence](https://gmsh.info/LICENSE.txt), [OCCT ComputeNormals](https://dev.opencascade.org/doc/refman/html/class_b_rep_lib___tool_triangulated_shape.html), [cadrum](https://docs.rs/crate/cadrum/latest/source/README.md), [Nagata thesis](https://estudogeral.uc.pt/handle/10316/23876)

## 5. Result and project files

**Recommendation [J]**
- A custom chunked binary file: a header, a JSON manifest (`serde_json`), a chunk table, and compressed per-state arrays.
- Read it memory-mapped with `memmap2` 0.9.12 and `bytemuck` 1.25.
- Compress with `zstd` 0.14.5 (BSD-3; compiles its bundled C source with MSVC) or the pure-Rust `lz4_flex` 0.14.2 (MIT). Byte-shuffle float arrays before compressing.
- Ship a ~50-line numpy reader for students.

**Why**
- [V] `hdf5-metno` 0.15.4 needs a system HDF5 install or a CMake-based static build.
- [V] `hdf5-pure` was created in March 2026 and has had 61 releases; too young.
- [M] netCDF has the same C-library problem.
- [V] `zarrs` 0.23.14 (pure Rust, MIT/Apache) is the best standard alternative if Python access matters. [J] Use its sharding option: thousands of small files are slow under Defender scanning.
- [V] `arrow` 60.2 is built for tables and is heavy.

**ParaView export:** [V] `vtkio` released 0.7.0-rc2 in 2026, five years after 0.6.3, so development has stalled. [J] Write `.vtu` (appended raw data) and `.pvd` files ourselves.

## 6. Another solver's files (removed)

This section covered reading and writing another solver's input and result files. FormSim does neither, so it is left out. One idea from it is kept in ARCHITECTURE.md: a result set is a list of mesh epochs, each a mesh plus its states.

## 7. Packaging and distribution

**Recommendation [J]**
- Build a single exe with the C runtime linked statically ([M] `-C target-feature=+crt-static`) and with icon and version information embedded.
- Install per user and auto-update with **Velopack** 1.2.161 (MIT, has a Rust SDK). [V] Its packaging tool `vpk` is a .NET global tool. Updates can come from GitHub Releases or any static web host.
- [V] Alternative: an MSIX package in the Microsoft Store. Microsoft re-signs it, students see no SmartScreen prompts, and the developer account is free.
- [V] If university IT insists on an MSI: `cargo-wix` 0.3.9 in its "Modern" WiX v4+ mode; its default is the legacy WiX v3.

**Code signing and SmartScreen [V] (Microsoft Learn, November 2026)**
- Azure Artifact Signing costs about $9.99/month. EU organizations qualify; individuals only in the US and Canada.
- OV certificates cost $150–300/year, and since 2023 the key must sit on hardware.
- EV certificates have not bypassed SmartScreen since 2024. Velopack's docs still say they do; trust Microsoft.
- SignPath Foundation signs open-source projects for free.
- SUNET TCS lists code-signing certificates for members, but a 2025 note says they will come "later, for a per-certificate fee". Ask university IT.

**Defender false positives**
- [V] The same `!ml` detection hit Cursor's `irm | iex` installer; forum replies blame the pattern, which ClickFix malware also uses.
- [J] Ship no script one-liners and no packers such as UPX. Sign and timestamp every exe and DLL, and submit each release to Microsoft's malware submission portal.

**WiX [V]:** v3 and v4 lost support in February 2025; v6 is supported until February 2027. The maintenance fee applies only above US$10k revenue, and v7 makes you accept the licence explicitly.

**Links:** [code-signing options](https://learn.microsoft.com/windows/apps/package-and-deploy/code-signing-options), [Velopack signing](https://docs.velopack.io/packaging/signing), [Cursor Defender case](https://forum.cursor.com/t/cursor-cli-installation-gets-blocked-by-windows-defender/168461), [WiX fee](https://docs.firegiant.com/wix/osmf/), [cargo-wix](https://github.com/volks73/cargo-wix)

## Proposed dependencies

```toml
faer = "0.24"
nalgebra = "0.35"
metis = "0.2"
rayon = "1.12"
spade = "2.15"
robust = "1.2"
glam = "0.34"
eframe = "0.38"
egui_plot = "0.39"
rfd = "0.18"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
memmap2 = "0.9"
bytemuck = "1.25"
zstd = "0.14"
lz4_flex = "0.14"
velopack = "1.2"
pulp = { version = "0.22", optional = true }
pardiso-wrapper = { version = "0.1", optional = true, features = ["mkl"] }
# Later: egui-baseview = "0.9" (SolidWorks embedding), cadrum = "0.9" (evaluate), zarrs = "0.23" (if Python access needed)
```

[J] Commit `Cargo.lock`. Use `cargo-deny` to allow only MIT, Apache, BSD and Zlib licences, and `cargo-about` to generate the third-party notices.

## Avoid
- `std::simd` (nightly only).
- HDF5 or netCDF C bindings, and `hdf5-pure` for now.
- Triangle.
- Linking Gmsh into the program.
- Blossom V or Concorde code ([M] non-commercial terms).
- `truck-stepio` or `foxtrot` for real STEP files.
- `vtkio` as a core dependency.
- `ultraviolet` (one release since 2023).
- MKL as the default solver.
- Atomics for scattering f64 forces.
- AMG for shells in v1.
- `irm | iex` installers, UPX, and unsigned binaries.
- Buying an EV certificate to get past SmartScreen.
- WiX v3 (cargo-wix's default mode).
- Bevy, or a two-language Tauri stack, for this app.
