# Decisions

Architecture decision records (ADRs): one file per decision, numbered in order. Each records
the context, the options, the decision and its consequences, and who approved it.

| ADR | Decision | Status |
|---|---|---|
| [0001](0001-scope-of-version-1.md) | Scope of version 1 | Accepted |
| [0002](0002-headless-engine-with-thin-clients.md) | A headless engine with thin clients | Accepted |
| [0003](0003-technology-stack-and-licences.md) | Technology stack and licence policy | Accepted |
| [0004](0004-operations-over-a-lossless-blank-state.md) | Operations over a lossless blank state | Accepted |
| [0005](0005-units-frames-precision-and-determinism.md) | Units, frames, precision and determinism | Accepted |
| [0006](0006-corotational-shell-in-two-modes.md) | A corotational shell element in two modes | Accepted |
| [0007](0007-explicit-forming-then-implicit-springback.md) | Explicit forming, then implicit springback | Accepted |
| [0008](0008-penalty-contact-on-smoothed-tools.md) | Penalty contact on smoothed rigid tools | Accepted |
| [0009](0009-project-schema-v0.md) | Project schema, version 0 | Accepted |
| [0010](0010-results-container-v0.md) | Results container v0 | Accepted |
| [0011](0011-formsim-api-v0.md) | formsim-api v0, the engine facade | Accepted |
| [0012](0012-energy-test-with-kirchhoff-rotation-rates.md) | The energy test starts with Kirchhoff rotation rates | Accepted |
| [0013](0013-energy-checks-at-a-contact-onset.md) | Energy checks at a contact onset | Accepted |

**Writing an ADR:** copy [the template](../process/templates/adr.md) to
`NNNN-short-title.md` with the next free number, and follow "Decisions" in
[orchestrator.md](../process/orchestrator.md). Anything that changes a contract, the scope or
a tolerance needs the owner ("Needs owner: yes"); `cargo xtask status` lists such ADRs under
"Waiting for you" while they are Proposed. Add the new ADR to the table above.

Later ADRs come with the tasks that need them: for example the project schema (FS-101), the
results container (FS-102), the `.fsgeo` format (FS-221), the material formulation, the
add-in's registration route (FS-510) and the STEP/IGES converter (FS-520).
