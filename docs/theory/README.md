# Theory manual

The implementers' theory manual: for each module, the formulas, algorithms, conventions,
reference values and pitfalls that its tasks implement. A task links the sections it
implements (the **Theory:** line of its description). The implementer follows them, the
reviewer checks the code against them, and the verifier computes reference values from them.

## Chapters

| Chapter | Content | Complete for | Tasks |
|---|---|---|---|
| [material.md](material.md) | Plane-stress elastoplasticity at an integration point: elasticity, von Mises, hardening, the return mapping | M1 | FS-104; M2: FS-201 to FS-207 |
| [shell.md](shell.md) | The one-point Belytschko–Tsay shell: frame, strain rates, through-thickness integration, forces, hourglass control, mass, time step | M1 | FS-105; M2: FS-211 to FS-213 |
| [explicit.md](explicit.md) | Central differences, the time step, tool motion, penalty contact, energies, output | M1 | FS-106; M2: FS-223, FS-224, FS-231 to FS-235, FS-243 |
| [geometry.md](geometry.md) | STL import, welding, normals, the bounding-volume hierarchy, the closest point | M1 | FS-107; M2: FS-221 to FS-223 |
| [mesh.md](mesh.md) | Structured blank meshes and their quality metrics | M1 | FS-103; M2: FS-241 to FS-244 |

Each chapter is completed just before its module starts, so the M2 sections and the
chapters for later milestones (springback, formability and the add-in) are written then.
Each chapter's table says which of its sections are complete.

## Conventions

The conventions of [ADR-0005](../decisions/0005-units-frames-precision-and-determinism.md)
hold in every chapter:

- **Units:** mm, tonne, s, N and MPa. Density is in t/mm³ (steel 7.85·10⁻⁹), energy in N·mm.
- **Voigt order:** (11, 22, 12) in the plane and (23, 31) for transverse shear. Strains use
  engineering shear γ12 = 2ε12; stresses use the tensor component σ12.
- **Frames:** the global frame; the element frame, corotational, with the shell normal as
  its third axis; and the material frame, with the rolling direction as axis 1.
- **Signs:** tension is positive, rotations follow the right-hand rule, and a contact gap is
  positive when open.
- **Precision:** f64 in the solver; f32 only in stored results.

**Notation:**

- A hat marks components in the element frame: x̂, v̂, θ̂.
- A time level follows the symbol: σn is σ at time tn, vn+1/2 the velocity at the half step.
- Node indices I, J run from 1 to 4, and a repeated index is summed; α and β stand for the
  in-plane directions x and y. xIJ = xI − xJ.
- Formulas are written in plain text, so that they read the same in an editor and on GitHub.

## Writing a chapter

- **Every formula has a source:** a paper or book in the chapter's references, or a
  derivation in the chapter itself. Chapters cite the published literature, never a
  commercial code's manual.
- **Every chapter ends with reference values, pitfalls and references.** Reference values
  come from a script in `tools/refcalc/`, computed in two independent ways where possible;
  the script names the chapter sections it follows.
- **Defaults the user can change, and acceptance tolerances,** belong in SPEC.md or an ADR;
  a chapter refers to them. An algorithm's own constants, which the user does not set (an
  iteration tolerance, a safeguard, a threshold for an error), belong in the chapter, with
  their reason.
- **A paper that is not openly available** goes in
  [papers-needed.md](../research/papers-needed.md), and the chapter says what waits for it.
- **When a formula changes,** the pull request that changes the code updates the chapter too
  (workflow.md).
