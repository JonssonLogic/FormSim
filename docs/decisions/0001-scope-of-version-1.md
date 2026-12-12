# ADR-0001: Scope of version 1

- Status: Accepted
- Date: 2026-12-12
- Needs owner: yes (scope)
- Tasks: FS-003

## Context

FormSim is meant for teaching and research: accurate enough for research, simple enough for
students in a sheet-metal forming course. Its first users are students who today set up,
run and post-process forming simulations with three commercial tools, a licence VPN and
version-specific scripts. FormSim has to replace that chain for the course's exercises and
stay open to research use later.

A clear scope keeps the agents from building features nobody asked for, and keeps the
architecture open where the owner expects to grow. The owner set the scope when the plan was
accepted on 2026-12-11; this ADR records it in the repository.

## Options

1. **A teaching tool only:** one punch, one blankholder, von Mises, no springback. Fast to
   build, but too weak for research and for the course's multi-punch exercise.
2. **Version 1 as below:** one forming stage with several tools, anisotropic plasticity,
   springback and the course's results, with the architecture ready for more.
3. **A general forming code:** multi-operation chains, trimming, solid-shells and advanced
   hardening from the start. Years of work before the course can use it.

## Decision

Option 2.

**In version 1:**

- **Process:** one forming stage, followed automatically by springback. A die, several
  punches (moving in sequence or overlapping) and several blankholders. Each tool is fixed,
  follows a prescribed motion, or is force-controlled. Coulomb friction. An optional
  symmetry plane. Solve-level presets.
- **Model:** shell elements only. Plane-stress elastoplasticity with von Mises, Hill48 and
  Barlat Yld89 yield functions and isotropic hardening (tabulated, Swift, Voce,
  Hockett–Sherby, Swift–Voce), with a rolling direction. A material library that starts with
  the course's materials.
- **Solvers:** explicit forming with adaptive refinement (refine only); implicit static
  springback with 3-2-1 supports.
- **Geometry:** `.fsgeo` files from CAD adapters, STEP and IGES through a separate converter,
  STL and OBJ. Tool roles are assigned explicitly, never inferred from names.
- **Results:** at least the list in SPEC.md (R-RES), including the forming limit diagram,
  energies, added mass, tool forces, springback and the deviation from the CAD part.
- **Clients:** a desktop app, a SOLIDWORKS 2026 add-in that picks the faces, a command line
  with JSON project files, and a Python package.
- **Distribution:** a signed per-user installer for Windows, with auto-update.

**Not in version 1, but the architecture keeps room for it (ADR-0004):** multi-operation
chains, trimming, Yld2000-2d, Chaboche and Yoshida–Uemori kinematic hardening, a modulus
that falls with plastic strain, the Marciniak–Kuczynski forming limit curve, selective mass
scaling, strain-rate effects, pressure-dependent friction, draw beads, gravity, one-step
inverse, automatic springback compensation, solid-shells, a GPU path, and the viewer
embedded in SOLIDWORKS.

**Version 1.x, after the pilot:** draw-in, section cuts with probing and strain paths, run
comparison, a SOLIDWORKS colorizer for the deviation, and a Swedish UI translation.

**Not planned:** reading or writing other simulation codes' input or result files. FormSim's
own formats, the Python package and the exports (VTU, CSV, STL/OBJ, PNG, MP4) are its
interfaces.

## Consequences

- A feature outside this list needs a new ADR that the owner approves before any task is
  written for it.
- The "not in version 1" list constrains the architecture now: the process model, the blank
  state, tool motions and the results file must not rule these features out (ADR-0004).
- SPEC.md lists the requirements of version 1 with IDs; each requirement traces to tasks and
  tests.

## Approval

Accepted by the owner on 2026-12-12, in FS-003's pull request. The scope itself was accepted
with the plan on 2026-12-11.
