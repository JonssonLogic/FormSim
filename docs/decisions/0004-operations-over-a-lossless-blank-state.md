# ADR-0004: Operations over a lossless blank state

- Status: Accepted
- Date: 2026-12-12
- Needs owner: yes (architecture)
- Tasks: FS-003

## Context

Version 1 has one forming stage followed by springback (ADR-0001), but multi-operation
chains (draw, trim, restrike, flange) and trimming are expected later. If the first solver
assumes exactly one forming run, adding a second operation later means rewriting the solver,
the state hand-over and the results file. The decisions below cost little now and keep that
door open.

## Options

1. **Hard-wire forming then springback:** the simplest code, but chains and trimming later
   need a redesign of the state hand-over and of the results file.
2. **A process as a list of operations over a lossless blank state:** a little more structure
   now; later operations are new operation types.

## Decision

Option 2:

- **Process model:** a process is an ordered list of operations. Each operation turns a
  `BlankState` into a new `BlankState` plus results. Version 1 has two operation types,
  `[Forming, Springback]`; Trim, Restrike and Flange are added later as new types.
- **`BlankState` is lossless.** It holds everything the next operation needs to continue as
  if the run had not stopped: the mesh including its refinement tree, the nodal coordinates
  and rotations, the thickness, the stress, plastic strain and history variables at every
  integration point, the material axes, and the tool contact forces at the end of the
  operation (which springback releases). It is stored in full precision (f64), so a round
  trip through a `.fsstate` file is bit-exact.
- **Tool motion** is an enum: `Fixed`, `Prescribed(curve, axis)` and
  `ForceControlled(curve, axis, mass)`. Tools only translate in version 1; general rigid-body
  motion can be added as a new variant.
- **The mesh supports inserting and deleting elements.** Adaptive refinement needs it now and
  trimming later; both use the same state-mapping code.
- **Hot loops are pure functions over flat arrays,** with no trait objects inside them, so a
  SIMD or GPU path stays possible.
- **The results format can hold several operations and mesh epochs.** A mesh epoch is a mesh
  plus the states written on it; refinement starts a new epoch. Version 1 writes one results
  file per operation.

## Consequences

- The forming solver never assumes it starts from a flat, virgin blank: it starts from a
  `BlankState`, which for the first operation is built from the mesh and the material.
- Springback reads the formed `BlankState` and needs no state mapping, because it uses the
  same element and integration points (ADR-0006).
- `.fsstate` (a serialised `BlankState`) and `.fsres` are contracts (ADR-0002). FS-102 defines
  the container that both use, and FS-244 the serialised `BlankState`.
- Adaptivity and, later, trimming share the code that maps integration-point state from old
  elements to new ones.

## Approval

Accepted by the owner on 2026-12-12, in FS-003's pull request. The rules were accepted with
the plan on 2026-12-11.
