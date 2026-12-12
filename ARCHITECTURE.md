# FormSim architecture

How FormSim is built: its components, how data flows between them, the contracts between
them, and the rules every module follows for threads, determinism, errors and performance.
[SPEC.md](SPEC.md) says what FormSim must do. The ADRs in
[docs/decisions/](docs/decisions/) record the decisions behind this page, and the theory
chapters in [docs/theory/](docs/theory/) give the formulas.

## Overview

```text
SOLIDWORKS add-in (C#) ──.fsgeo──►  FormSim app (Rust, egui + wgpu)
STEP/IGES ─► formsim-occt.exe ─.fsgeo─►  setup · role picking · mesh preview · run manager · viewer
STL/OBJ, other CAD adapters ───►
Python (formsim package), CLI + JSON ──► formsim-api (projects, meshing, runs, results; the app uses it too)
                                         │ project folder (formsim-project.json)
                                         ▼
                                formsim-cli (solver process, can run headless)
                                explicit forming → formed.fsstate → implicit springback
                                         │ forming.fsres / springback.fsres
                                         ▼
                                viewer · exports (VTU, CSV, STL, MP4) · numpy arrays in Python
```

FormSim is a headless engine with thin clients
([ADR-0002](docs/decisions/0002-headless-engine-with-thin-clients.md)). The engine is a
Rust workspace; the desktop app, the command line and the Python package all call its facade,
`formsim-api`. Runs execute in a separate `formsim-cli` process, so a solver crash cannot
take down the app. STEP and IGES go through a separate converter process, and the SOLIDWORKS
add-in only picks faces.

## Components

### The Rust workspace

Each crate is one work lane. A crate may depend only on the crates in its row; a task that
needs a new edge says so in its description, and the reviewer checks it.

| Crate | Responsibility | May depend on |
|---|---|---|
| `formsim-core` | Math types, IDs, units, errors, deterministic parallel helpers (gather, ordered reduction), test utilities (finite-difference checks, a seeded random generator) | – |
| `formsim-model` | The project schema (versioned JSON with migrations), operations, validation | core |
| `formsim-geom` | `.fsgeo` and STL/OBJ input and output, Nagata patches, bounding-volume hierarchy, closest-point and projection queries | core |
| `formsim-results` | The `.fsres`/`.fsstate` container and its memory-mapped reader, derived variables, exporters | core |
| `formsim-mesh` | Blank mesher, quality metrics, the adaptive quadtree mesh, and the `BlankState` with its state mapping | core, geom, results |
| `formsim-material` | Yield functions, hardening, return mapping, material axes, the material library, curve fitting | core |
| `formsim-element` | Shell elements (one-point and 2×2 modes), the C0 triangle, mass, critical time step, tangents | core, material |
| `formsim-contact` | Penalty contact, friction, contact search | core, geom |
| `formsim-formability` | Forming limit curves, zone classification, area statistics | core |
| `formsim-explicit` | The time loop, tool kinematics, blankholder force control, mass scaling, the adaptivity driver, energies | core, model, geom, results, mesh, material, element, contact |
| `formsim-implicit` | Sparse assembly, the faer solver wrapper, Newton's method, the springback procedure | core, model, results, mesh, material, element |
| `formsim-render` | The wgpu renderer, independent of eframe, so that it can be embedded in SOLIDWORKS later | core, results |
| `formsim-api` | The engine facade: projects, meshing, runs with progress callbacks, results | every crate above except render |
| `formsim-cli` | The headless runner: single runs, batches, benchmarks | api |
| `formsim-app` | The eframe desktop app | api, render |
| `formsim-py` | PyO3 bindings behind `pip install formsim` | api |
| `xtask` | Development tasks: `check`, `status`, `doctor`, `setup`, `deny-scan`, later `bench` and `release` | – |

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
- A results file holds several operations and mesh epochs (a mesh plus the states written on
  it).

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

**Versioning:** every file format starts with a magic string and a format version. Readers
reject versions they do not know with a clear error. Project files are migrated forward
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
- **Random numbers** (tests, property tests, initial perturbations) come from the seeded
  generator in `formsim_core::testing`.
- **Numbering** of nodes and elements is deterministic, including the children made by
  refinement.
- **Thread count:** the command line's `--threads` option sets the size of rayon's pool. The
  app never blocks its UI thread: runs are subprocesses, and results load on a background
  thread.
- **Output** is written by one writer thread with a bounded queue, in the order the states
  were produced, so writing does not stall the time loop.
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
  step or iteration. Hot loops are pure functions over flat arrays, with no trait objects, no
  heap allocation after the first step, and no panics.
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

## Testing and validation

The verification ladder (R-QA-01), from the bottom:

1. unit tests in every crate;
2. material-point tests (`formsim-material`);
3. single-element tests (`formsim-element`);
4. patch tests and the shell obstacle course (`formsim-element`, `formsim-implicit`);
5. contact tests (`formsim-contact`);
6. forming benchmarks: the U-channel, the S-rail and earing in cup drawing, reported in
   `docs/validation/`.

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
