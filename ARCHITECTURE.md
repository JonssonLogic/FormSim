# FormSim architecture

How FormSim is built: its components, how data flows between them, the contracts between
them, and the rules every module follows for threads, determinism, errors and performance.
[SPEC.md](SPEC.md) says what FormSim must do. The ADRs in
[docs/decisions/](docs/decisions/) record the decisions behind this page, and the theory
chapters in `docs/theory/` (FS-004) give the formulas.

## Overview

```text
SOLIDWORKS add-in (C#) ──.fsgeo──►  FormSim app (Rust, egui + wgpu)
STEP/IGES ─► formsim-occt.exe ─.fsgeo─►  setup · role picking · mesh preview · run manager · viewer
STL/OBJ, other CAD adapters ───►
Python (formsim package), CLI + JSON ──► formsim-api (projects, meshing, runs, results; the app uses it too)
                                         │ project folder (formsim-project.json)
                                         ▼
                                formsim (the solver process, headless)
                                explicit forming → formed.fsstate → implicit springback
                                         │ forming.fsres / springback.fsres
                                         ▼
                                viewer · exports (VTU, CSV, STL, MP4) · numpy arrays in Python
```

FormSim is a headless engine with thin clients
([ADR-0002](docs/decisions/0002-headless-engine-with-thin-clients.md)). The engine is a
Rust workspace; the desktop app, the command line and the Python package all call its facade,
`formsim-api`. STEP and IGES go through a separate converter process, and the SOLIDWORKS
add-in only picks faces.

**Two kinds of run.** `formsim-api` runs a project either in the calling process or in a
child `formsim` process, the executable of the `formsim-cli` crate. A child run turns the
child's progress output into the same progress callbacks, so its clients see no difference.

- The command line runs in its own process: it is the solver process.
- The app uses child runs, so a solver crash cannot take down the app. The app never starts
  processes itself; the facade does.
- The Python package runs in-process. FS-410 may add child runs.

## Components

### The Rust workspace

Each crate is one work lane. A crate may depend only on the crates in its row; a task that
needs a new edge says so in its description, and the reviewer checks it.

| Crate | Responsibility | May depend on |
|---|---|---|
| `formsim-core` | Math types, IDs, units, errors, deterministic parallel helpers (gather, ordered reduction), test utilities (finite-difference checks, a seeded random generator) | – |
| `formsim-model` | The project schema (versioned JSON with migrations), operations, validation | core |
| `formsim-geom` | `.fsgeo` and STL/OBJ input and output, Nagata patches, bounding-volume hierarchy, closest-point and projection queries | core |
| `formsim-results` | The `.fsres`/`.fsstate` container and its memory-mapped reader, the derived variables that need only the results (strains, thinning), exporters | core |
| `formsim-mesh` | Blank mesher, quality metrics, the adaptive quadtree mesh, and the `BlankState` with its state mapping | core, geom, results |
| `formsim-material` | Yield functions, hardening, return mapping, material axes, the material library, curve fitting | core |
| `formsim-element` | Shell elements (one-point and 2×2 modes), the C0 triangle, mass, critical time step, tangents | core, material |
| `formsim-contact` | Penalty contact, friction, contact search | core, geom |
| `formsim-formability` | Forming limit curves, zone classification, area statistics | core |
| `formsim-explicit` | The time loop, tool kinematics, blankholder force control, mass scaling, the adaptivity driver, energies | core, model, geom, results, mesh, material, element, contact |
| `formsim-implicit` | Sparse assembly, the faer solver wrapper, Newton's method, the springback procedure | core, model, results, mesh, material, element |
| `formsim-render` | The wgpu renderer, independent of eframe, so that it can be embedded in SOLIDWORKS later | core, results |
| `formsim-api` | The engine facade: projects, meshing, runs with progress callbacks, results, and the derived variables that need other crates (forming limit zones, deviation from CAD) | every crate above except render |
| `formsim-cli` | The headless runner: single runs, batches, benchmarks | api |
| `formsim-app` | The eframe desktop app | api, render |
| `formsim-py` | PyO3 bindings behind `pip install formsim` | api |
| `xtask` | Development tasks: `check`, `status`, `doctor`, `setup`, `deny-scan`, later `bench` and `release` | – |

### External dependencies

[ADR-0003](docs/decisions/0003-technology-stack-and-licences.md) chooses the external crates
and their licence policy. A task may add one of them to the crates named here without
further approval; any other dependency, or another crate using one of these, is named in the
task description and checked by the reviewer.

| External crate | Used by |
|---|---|
| nalgebra, rayon, serde, thiserror | `formsim-core`, and any crate that depends on it |
| serde_json | `formsim-model`, `formsim-geom`, `formsim-material` (the material library), `formsim-api` |
| memmap2, bytemuck, lz4_flex | `formsim-results`, `formsim-geom` |
| spade, robust | `formsim-mesh` |
| faer | `formsim-implicit` |
| tracing | every crate except `formsim-core` |
| wgpu | `formsim-render`, `formsim-app` |
| eframe (egui), egui_plot, rfd, the `windows` crate (MP4 export), velopack | `formsim-app` |
| clap | `formsim-cli`, `xtask` |
| PyO3 (built with maturin) | `formsim-py` |
| approx, proptest, criterion | any crate, as dev-dependencies |

### Outside the workspace

- `addins/solidworks/`: the C# add-in (`net48`, x64), plus an export library without a
  SOLIDWORKS dependency, so that CI can test it, and an exporter command line used by tests.
- `tools/formsim-occt/`: the STEP/IGES → `.fsgeo` converter on Open CASCADE (LGPL), as its
  own executable with its licence notice and a source offer
  ([ADR-0003](docs/decisions/0003-technology-stack-and-licences.md)).
- `tools/refcalc/`: the verifier's reference-value scripts (Python and numpy).
- `python/`: packaging, examples and notebooks for the `formsim` Python package.
- `benchmarks/`: public benchmark models, such as the S-rail tools and the multi-punch demo.

## Data flow

1. **Geometry in.** The add-in or the converter writes `geometry.fsgeo`: tool and blank faces
   as triangle meshes with exact vertex normals, the blank's outline loops, and face groups.
   STL and OBJ are read directly.
2. **Project.** `formsim-project.json` holds the roles (explicit selections of faces or
   bodies), the material, thickness and rolling direction, the tool motions, friction, the
   symmetry plane, the solve level and the process: an ordered list of operations.
3. **Mesh.** The blank mesher turns the outline into an all-quad mesh. The first
   `BlankState` is built from the mesh, the thickness and the material.
4. **Forming.** The explicit solver runs the forming operation: tool kinematics, contact,
   adaptive refinement, mass scaling. It writes `forming.fsres` while it runs and
   `formed.fsstate` at the end.
5. **Springback.** The implicit solver reads `formed.fsstate`, releases the tool contact
   forces and writes `springback.fsres`.
6. **Results.** The viewer, the exporters and the Python package read the `.fsres` files
   through the memory-mapped reader. Derived variables, such as the forming limit zones, are
   computed when the results are read, so changing a parameter needs no rerun.
   `formsim-results` computes those that need only the results; `formsim-api` computes those
   that need other crates, such as the zones (`formsim-formability`) and the deviation from
   CAD (`formsim-geom`).

**The project folder:**

```text
<project>/
  formsim-project.json
  geometry.fsgeo
  runs/<timestamp>/
    forming.fsres
    formed.fsstate
    springback.fsres
    log.txt
```

## The process model

From [ADR-0004](docs/decisions/0004-operations-over-a-lossless-blank-state.md):

- A process is an ordered list of operations. Each turns a `BlankState` into a new
  `BlankState` plus results. Version 1 has `[Forming, Springback]`; Trim, Restrike and
  Flange come later as new operation types.
- `BlankState` is lossless and f64: the mesh with its refinement tree, coordinates and
  rotations, thickness, stress, plastic strain and history at every integration point, the
  material axes, and the tool contact forces at the end of the operation.
- Tool motion is `Fixed`, `Prescribed(curve, axis)` or `ForceControlled(curve, axis, mass)`.
- The mesh supports inserting and deleting elements; adaptivity and, later, trimming share
  the state-mapping code.
- The results format can hold several operations and mesh epochs (a mesh plus the states
  written on it). Version 1 writes one file per operation, as in the project folder above.

## Contracts

These change only through an ADR, a review and the owner's approval
([workflow.md](docs/process/workflow.md), "Contracts and decisions"). Each gets its own ADR
when its first version is written.

| Contract | Defined by | Read and written by |
|---|---|---|
| `.fsgeo`: geometry from CAD adapters and converters | FS-221 | `formsim-geom`; the add-in's export library; `formsim-occt` |
| `formsim-project.json`: the project schema, versioned, with migrations | FS-101 (v0), FS-501 (v1) | `formsim-model` |
| `.fsres` and `.fsstate`: results and blank states | FS-102 (container), FS-244 (`BlankState`) | `formsim-results`, `formsim-mesh` |
| The public API of `formsim-api` | FS-111 (v0) | the app, the CLI, the Python package |
| The Python package `formsim`, once released | FS-410 | users' scripts and notebooks |

**Versioning:** every binary format starts with a magic string and a format version, and
every JSON format carries a version field at its top level. Readers reject versions they do
not know with a clear error. Project files are migrated forward
(FS-501); results and states are never rewritten in place.

## Public APIs

**`formsim-api`** is the only API that clients use. FS-111 designs its first version; this
sketch shows its shape, not its signatures:

```rust
// Illustration only: FS-111 defines the real API, and its ADR makes it a contract.
let project = Project::open(folder)?;          // read and migrate formsim-project.json
let report = project.validate();               // problems, each with a cause and a fix
let preview = project.mesh()?;                 // mesh, quality report, time step, estimate
let run = project.run(options, |progress| { /* stage, time, energies; may cancel */ })?;
let results = Results::open(run.forming_results())?;  // memory-mapped
```

Everything the app does goes through this facade (R-API-01), so the command line and Python
can do it too.

**The Python package** wraps the facade with PyO3. Results come out as numpy arrays without
copies where the memory layout allows.

**Internal crate APIs** are not contracts, but they are shared between lanes: a change to a
public item of another task's crate is named in the task description.

## Threads and determinism

From [ADR-0005](docs/decisions/0005-units-frames-precision-and-determinism.md): results are
bit-identical for any number of threads.

- **Parallel loops** use rayon. They write disjoint outputs and never accumulate into shared
  floating-point values.
- **Scattered sums** (element forces to nodes) use two passes: each element writes its
  contributions to its own slots, then each node sums its slots in a fixed order
  (`formsim_core::par::gather`). No atomics and no graph colouring, so refinement needs no
  recolouring.
- **Reductions** (energies, total forces) sum fixed-size chunks in order, then the chunk sums
  in order (`formsim_core::par::ordered_sum`). Never `par_iter().sum()`.
- **No hash order:** nothing that affects results iterates over a `HashMap` or `HashSet`.
- **Random numbers** (tests, initial perturbations) come from the seeded generator in
  `formsim_core::testing`. Property tests use proptest's own generator, made repeatable by a
  fixed seed and proptest's regression files.
- **Numbering** of nodes and elements is deterministic, including the children made by
  refinement.
- **Thread count:** the command line's `--threads` option sets the size of rayon's pool. The
  app never blocks its UI thread: its runs are child processes, and results load on a
  background thread.
- **The sparse solver:** springback factorises with faer, whose parallel factorisation nobody
  has yet checked for bit-identical results across thread counts. FS-302 tests it; if it is
  not bit-identical, FS-302 runs faer with a parallelism that does not depend on `--threads`.
- **Output** is written by one writer thread with a bounded queue, in the order the states
  were produced, so writing rarely stalls the time loop: only when the queue is full.
- **Tests:** each crate with parallel code has a test that runs with 1 and 16 threads and
  compares bit for bit. FS-005 provides the helpers; FS-235 tests the whole solver.

## Precision and units

All solver state is f64; stored results are f32, except `.fsstate`, which is f64. Units are
mm, tonne, s, N and MPa throughout; imports convert at the boundary. Stresses and strains are
in the material frame, in Voigt order (11, 22, 12), with engineering shear strain γ12. The
details are in ADR-0005.

## Error handling

- **Library crates** return `Result` with their own error enums (`thiserror`). They never
  panic on user input; a panic is a bug in FormSim.
- **Hot loops** do not return errors per item. A loop records failures in preallocated
  per-item status, and the caller checks it after the pass and reports the failure with the
  lowest element or node number, so the report is deterministic too.
- **Error enums** of the workspace's crates are not `#[non_exhaustive]` (the owner's decision
  of 2026-12-23). One match per enum lists every variant, with no wildcard arm, and gives each
  its message ID: in the facade (FS-111), and in the app for formsim-render's `RenderError`
  (FS-113). A new variant then stops that match from compiling until it has an ID.
- **User-facing errors** come out of `formsim-api` as diagnostics: a message ID from the
  string table, the cause, and the fix (R-UX-01). The app shows them as dialogs; the command
  line prints them and exits with a non-zero status.
- **Solver failures** (divergence, an inverted element, excessive added mass) end the run
  cleanly: the results file keeps every state written so far (R-EXP-03), and `log.txt` says
  what failed, where and when.
- **Logging** uses `tracing`. The command line writes each run's log to its run folder.

## Performance

Accuracy comes first, but every choice weighs speed, and performance is measured from the
start (R-QA-02).

- **Hot code** is the loops that run for every element, node or contact pair in each time
  step or iteration. Hot loops are pure functions over flat arrays, with no trait objects and
  no panics. They do not allocate: their buffers are sized before the loop and resized only
  between steps, when refinement or a candidate-list rebuild changes their size.
- **Contact search** is amortised: candidate lists are refreshed only when a node's travel
  relative to the tool exceeds half the margin.
- **Springback:** the sparse factorisation reuses its symbolic phase across Newton
  iterations. FS-302 records the time for 300,000 degrees of freedom on a laptop.
- **Benchmarks:** each crate with hot code has `cargo bench` benchmarks. A change to hot code
  shows its before and after numbers in the pull request. `cargo xtask bench` (FS-601) keeps
  the history in `docs/validation/bench-history.csv` and flags a slowdown above 5 %.
- **The reference case** for performance work is the S-rail at the Standard level (FS-253,
  FS-605).
- **GPU work** is deferred, because consumer GPUs run f64 slowly; the kernels stay portable.

### Performance budget

The budget covers four numbers, measured on the owner's reference laptop and recorded in
`docs/validation/bench-history.csv`:

- the wall time of the S-rail forming run at the Lecture level and at the Standard level;
- the peak memory of the Standard-level run;
- the springback solve time for 300,000 degrees of freedom.

There are no numbers yet. FS-253 proposes them after the first S-rail measurements, and
FS-605 revisits them. Because a budget acts as a tolerance, the owner approves each number,
and a change to one needs an ADR. Until the budget exists, the regression rule above (no
slowdown above 5 %) is the only performance gate.

## Testing and validation

The verification ladder (R-QA-01), from the bottom:

1. unit tests in every crate;
2. material-point tests (`formsim-material`);
3. single-element tests (`formsim-element`);
4. patch tests and the shell obstacle course (`formsim-element`, `formsim-implicit`);
5. contact tests (`formsim-contact`);
6. forming benchmarks: the U-channel, the S-rail and earing in cup drawing, reported in
   `docs/validation/`;
7. physical forming tests, when they become available (FS-604).

- Reference values come from the task, the theory chapter or the verifier's scripts in
  `tools/refcalc/`, never from the code's own output.
- Tangents and gradients are checked against central finite differences
  (`formsim_core::testing`).
- Public validation uses published benchmarks and analytical solutions only (R-QA-03).
- Each milestone has a demo script in `docs/validation/` that the owner runs.

## Milestones and the critical path

| Milestone | Content |
|---|---|
| M0 | Foundation and process: repository, process kit, this page, SPEC.md, the ADRs, `formsim-core` |
| M1 | A walking skeleton: a dome-stretch test runs end to end and is shown in the viewer |
| M2 | The forming solver: anisotropic materials, the accurate shell, smooth tools and contact, adaptivity, the S-rail |
| M3 | Springback: tangents, the sparse solver, Newton's method, the U-channel |
| M4 | The viewer at full results parity, and the Python package |
| M5 | The setup app, the SOLIDWORKS add-in and the STEP/IGES converter |
| M6 | Validation and performance |
| M7 | Installer and the course pilot |

**Critical path:** FS-005 → FS-105 → FS-106 → FS-211 → FS-224 → FS-243 → FS-252 → FS-305 →
FS-307 → the pilot. The orchestrator prefers tasks on this path when it picks work.
