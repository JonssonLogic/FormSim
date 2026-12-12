# ADR-0002: A headless engine with thin clients

- Status: Proposed
- Date: 2026-12-12
- Needs owner: yes (architecture)
- Tasks: FS-003

## Context

Four clients need the same capabilities: the desktop app, the command line, the Python
package and, for picking faces, the SOLIDWORKS add-in (SPEC.md, R-API and R-CAD). Forming
runs take minutes to hours, so a crash in the solver must not take the user's setup with it,
and a run must be cancellable. Reading STEP and IGES needs Open CASCADE, which is LGPL and
large. FormSim is built by AI agents in parallel lanes, so components need narrow interfaces
that one agent can work behind without knowing the rest.

## Options

1. **One program:** the solver runs inside the GUI. Simple, but a solver crash loses the
   session, scripting has to go through the GUI, and the lanes share one large crate.
2. **A headless engine with thin clients:** an engine library with one facade that every
   client calls; the solver runs as a separate process; the converter is its own executable.
3. **A client–server engine:** a background service with a network API. Flexible, but more
   moving parts (ports, lifetimes, authentication) than a single-user desktop tool needs.

## Decision

Option 2.

- **Engine:** a Rust workspace with one crate per lane (ARCHITECTURE.md lists them). The
  facade `formsim-api` is the only entry point for clients: projects, meshing, runs with
  progress callbacks, and results.
- **Clients:**
  - `formsim-app`, the desktop app (egui), calls only `formsim-api` and the renderer.
  - `formsim-cli` runs projects headless and in batches. The app starts runs as `formsim-cli`
    subprocesses, so a solver crash cannot take down the app, and a run can be cancelled.
  - `formsim-py`, the Python package, wraps `formsim-api` with PyO3.
- **Converters:** `formsim-occt` turns STEP and IGES into `.fsgeo` in its own process. It
  keeps the LGPL Open CASCADE out of FormSim's binaries (ADR-0003), and its crashes out of the
  app. The kernel behind it can be replaced without touching FormSim.
- **CAD adapters:** the SOLIDWORKS add-in only picks faces and roles, writes `.fsgeo` and
  starts the app. Other CAD systems can get adapters that write the same format.
- **Project folder:** `formsim-project.json`, `geometry.fsgeo`, and one folder per run under
  `runs/` with its results, the formed state and its log.
- **Contracts** between the components change only through an ADR, a review and the owner's
  approval: the `.fsgeo` format, the `formsim-project.json` schema, the `.fsres` and
  `.fsstate` formats, and the public API of `formsim-api` (and of the Python package, once it
  is released).

## Consequences

- Everything the app can do exists in `formsim-api` first, so it can be scripted (R-API).
  A task that adds an app feature adds or uses a facade function; the app never calls a
  solver crate directly.
- Progress, cancellation and logs cross a process boundary: the run manager reads the CLI's
  progress output and the run's log.
- File formats are versioned contracts. Old projects and results must stay readable, through
  migrations (the project schema) or version checks (results).
- The facade is a bottleneck for changes: its first version (FS-111) is a contract, and later
  changes need an ADR.

## Approval

Pending: the owner reviews this ADR in FS-003's pull request. The architecture itself was
accepted with the plan on 2026-12-11.
