---
id: FS-264
title: The mesher refuses a mesh that does not fit in memory, instead of aborting
status: To Do
assignee: []
created_date: '2026-12-24T07:17:14Z'
updated_date: '2027-01-02T17:52:52Z'
labels:
  - tier-c
  - lane-geometry
milestone: m-2
dependencies:
  - FS-103
ordinal: 264000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
FS-103's mesher allocates its node and element arrays with `Vec::with_capacity`. For a mesh within the limit of 2³² nodes but beyond the machine's memory, the allocation fails and Rust aborts the process with "memory allocation of N bytes failed". That message has no cause and no fix (R-UX-01), and the app closes without a dialog. Such a mesh is easy to ask for: h = 0.01 mm on a 500 mm blank gives 2.5·10⁹ nodes, about 100 GB for the mesh alone. The owner decided on 2026-12-24 that such failures are reported, not prevented by a fixed limit or estimated in advance: the mesher reserves its arrays with `try_reserve_exact` and returns an error that gives the cause and the fix. The solver's setup gets the same rule in FS-270. The scaffold (#51) holds the variant `MeshError::OutOfMemory` with its message, the formatter `gigabytes`, the facade's entry `api.mesh.out_of_memory` with its mapping and sample, and the private helpers `mesh_bytes` and `reserve_mesh` with `todo!()` bodies and three ignored tests.

**Requirements:** R-UX-01 (every refusal gives the cause and the fix), R-MESH-01.

**Owned paths:** `crates/formsim-mesh/src/structured.rs`: the bodies of `mesh_bytes` and `reserve_mesh`, `grid`, `Rectangle::mesh` and `Circle::mesh`, and the scaffold's marks (two `expect(dead_code)` attributes and three `#[ignore = "FS-264"]`); `CHANGELOG.md`. The scaffold's parts in `crates/formsim-mesh/src/error.rs` and in `formsim-api` stay as merged.

**Contracts:** none: `formsim-mesh` is internal, and the string table gained its entry in the scaffold, a compatible change (ADR-0011).

**Theory:** `docs/theory/mesh.md`, "Rectangle" and "Circle", for the node and element counts.

**Interface** (the scaffold, merged):

```rust
pub enum MeshError {
    // InvalidSize and TooManyNodes as merged by FS-103, unchanged.
    /// The mesh's node and element arrays need more memory than the system can give.
    OutOfMemory { nodes: u64, bytes: u64 },
}

/// `bytes` in GB to 3 significant figures (formsim_mesh::gigabytes), implemented.
pub fn gigabytes(bytes: u64) -> String;

// Private, in structured.rs, with todo!() bodies:
fn mesh_bytes(nodes: usize, elements: usize) -> u64;
fn reserve_mesh(nodes: usize, elements: usize) -> Result<QuadMesh, MeshError>;
```

**Work, in order:**

1. `mesh_bytes`: each count times the `size_of` of its entry (`Vec3` for a node, `[NodeId; 4]` for an element), in u64 with `saturating_mul`, and the two products added with `saturating_add`.
2. `reserve_mesh`: an empty `QuadMesh`, then `try_reserve_exact(nodes)` on its node array and `try_reserve_exact(elements)` on its element array. Either refusal gives `MeshError::OutOfMemory { nodes: nodes as u64, bytes: mesh_bytes(nodes, elements) }`.
3. `grid` takes the reserved mesh as its first parameter and pushes into its arrays, instead of allocating arrays of its own.
4. `Rectangle::mesh` calls `reserve_mesh((nx + 1)·(ny + 1), nx·ny)` and hands the mesh to `grid`. `Circle::mesh` calls `reserve_mesh((N + 1)² + 4NM, N² + 4NM)` before `grid`, in place of its two `reserve_exact` calls, whose comment goes with them. The counts fit in `usize`, since `divisions` has refused more than 2³² nodes before.
5. Remove the two `expect(dead_code)` attributes and the three `#[ignore = "FS-264"]`, and add the line "A blank whose mesh does not fit in the computer's memory gives an error with the node count, the memory needed and the fix, instead of closing FormSim (FS-264)." to `CHANGELOG.md`, under "Unreleased" in a new section `### Fixed` after `### Added`.
6. `cargo xtask check`.

**Pitfalls:**

- Reserve both arrays before writing any node, so that a failure leaves nothing half built. What was reserved is freed when the arrays drop.
- No test may try to allocate 100 GB. The tests use counts whose bytes exceed `isize::MAX`, which `try_reserve_exact` refuses without allocating (its capacity overflow), so the real path is the same code with a count that the system refuses.
- Windows refuses a reservation beyond RAM plus the page file, so the failure is reported there. Linux with overcommit may accept a reservation that fails later, when the pages are touched. CI runs on Windows.
- No fixed node or memory limit beside FS-103's 2³²: the owner decided against one.

**Out of scope:** the solver's setup (FS-270); estimating the memory before the run, which the owner did not choose; FS-111's validation. The overflow of `Circle::divisions` for a radius above f64::MAX/π, about 5.7·10³⁰⁷ mm (the note of 2026-12-24), gives `TooManyNodes` whatever h is; the scaffold states it as a limit in the doc of `divisions`, since no blank comes near it, and no bound goes into the project schema.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Rectangle::mesh and Circle::mesh reserve their node and element arrays with reserve_mesh before writing any node, in place of Vec::with_capacity and reserve_exact (FS-264's description, work steps 3 and 4; checked in review)
- [ ] #2 reserve_mesh refuses arrays of more than isize::MAX bytes with MeshError::OutOfMemory carrying the node count and the bytes of both arrays, for the node array and for the element array, and with the bytes saturated at u64::MAX for usize::MAX / 8 nodes (a_refused_reservation_gives_out_of_memory_with_the_node_count_and_the_bytes)
- [ ] #3 A reservation that is granted gives empty arrays with exactly the capacity asked for (a_reservation_that_is_granted_gives_empty_arrays_with_exactly_that_room)
- [ ] #4 mesh_bytes counts both arrays with size_of and saturates at u64::MAX, for either product and for their sum (the_bytes_are_those_of_both_arrays_and_saturate_instead_of_overflowing)
- [ ] #5 OutOfMemory's message and the facade's api.mesh.out_of_memory name the node count, the memory in GB to 3 significant figures and the fix, a larger element size (the scaffold's tests out_of_memory_gives_the_count_the_memory_and_the_fix and gigabytes_have_three_significant_figures, and the facade's sample test, all unchanged)
- [ ] #6 Meshes that fit are unchanged: FS-103's tests and the facade's tests pass unchanged
- [ ] #7 The CHANGELOG line of work step 5, and cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Public items documented; the theory chapter updated if a formula changed
- [ ] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [ ] #6 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
- [ ] #7 Student-facing errors are dialogs with cause and fix; UI strings are in the string table
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
2026-12-24 · Opus 5.5 (orchestrator) · From FS-103's review (#26, merged as ff56c6f): Circle::divisions overflows for R above f64::MAX/π (about 5.7e307 mm): R 1e308 with h 5e307 should give (3, 1) and 28 nodes but gives TooManyNodes { u64::MAX }, and with h near f64::MAX the quotient is inf/inf = NaN, which .max(2.0) turns into N = 2. Physical bounds on the sizes in project validation would remove such inputs; that is a contract question for the owner (FS-101's schema, FS-111's validation), to settle when this task is detailed.

2026-12-25 · Opus 5.5 (orchestrator) · From FS-106 (#34, merged as cfb6baa; reference values #33, b02c417; ADR-0012): the solver's setup follows the same rule in FS-270.

2027-01-02 · Opus 5.5 (orchestrator) · Detailed against its scaffold, #51 (round 1 for review): the work in order, the owned paths and seven criteria. The Circle::divisions overflow of 2026-12-24 is settled without a contract change: the scaffold states it as a limit in the doc, since no blank comes near it. DoD #7 stays: the task gives a student-facing error, whose entry the scaffold adds.
<!-- SECTION:NOTES:END -->
