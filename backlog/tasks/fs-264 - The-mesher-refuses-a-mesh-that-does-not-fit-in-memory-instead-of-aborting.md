---
id: FS-264
title: The mesher refuses a mesh that does not fit in memory, instead of aborting
status: To Do
assignee: []
created_date: '2026-12-24T07:17:14Z'
updated_date: '2026-12-25T02:20:59Z'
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
FS-103's mesher allocates its node and element arrays with `Vec::with_capacity`. For a mesh within the limit of 2³² nodes but beyond the machine's memory, the allocation fails and Rust aborts the process with "memory allocation of N bytes failed". That message has no cause and no fix (R-UX-01), and the app closes without a dialog. Such a mesh is easy to ask for: h = 0.01 mm on a 500 mm blank gives 2.5·10⁹ nodes, about 100 GB for the mesh alone. The owner decided on 2026-12-24 that such failures are reported, not prevented by a fixed limit or estimated in advance: the mesher reserves its arrays with `try_reserve_exact` and returns an error that gives the cause and the fix. The solver's setup gets the same rule in a task filed when FS-106 is Done.

**Requirements:** R-UX-01 (every refusal gives the cause and the fix), R-MESH-01.

**Owned paths:** `crates/formsim-mesh/src/structured.rs` (the allocations in `Rectangle::mesh` and `Circle::mesh`, and a private helper for them); `crates/formsim-mesh/src/error.rs` (the new variant, its message and its unit test); `crates/formsim-mesh/tests/`. If FS-111 is Done when this task starts: the arm for the new variant in `formsim-api`'s error mapping, and its message in the string table, which FS-111's exhaustive match requires.

**Contracts:** none: `formsim-mesh` is internal. The facade's string table gains an entry, a compatible change (ADR-0011).

**Theory:** `docs/theory/mesh.md`, "Rectangle" and "Circle", for the node and element counts.

**Interface:**

```rust
pub enum MeshError {
    // InvalidSize and TooManyNodes as merged by FS-103, unchanged.
    /// The mesh's node and element arrays need more memory than the system can give.
    OutOfMemory {
        /// The mesh's node count.
        nodes: u64,
        /// The bytes the node and element arrays need together.
        bytes: u64,
    },
}
```

The message names the node count and the memory in GB, and the fix: a larger element size.

**Pitfalls:**
- Reserve both arrays before writing any node, so that a failure leaves nothing half built. What was reserved is freed when the `Vec` drops.
- Compute `bytes` in u64 from the counts and `size_of`, with saturating arithmetic, so that it cannot overflow.
- Windows refuses a reservation beyond RAM plus the page file, so the failure is reported there. Linux with overcommit may accept a reservation that fails later, when the pages are touched. CI runs on Windows.
- No fixed node or memory limit beside FS-103's 2³²: the owner decided against one.
- A test must not try to allocate 100 GB. Test the mapping through the private helper with a capacity that `try_reserve_exact` refuses without allocating (its capacity overflow), and leave the real path to a test marked `#[ignore]` that is run by hand.

**Out of scope:** the solver's setup (a task after FS-106); estimating the memory before the run, which the owner did not choose; FS-111's validation.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Rectangle::mesh and Circle::mesh reserve their node and element arrays with try_reserve_exact before writing any node; a refused reservation returns MeshError::OutOfMemory with the mesh's node count and the bytes of both arrays (a unit test drives the private helper with a capacity of usize::MAX / 8, which try_reserve_exact refuses without allocating)
- [ ] #2 OutOfMemory's message names the node count, the memory in GB to 3 significant figures and the fix, a larger element size (a unit test of the message)
- [ ] #3 bytes saturates at u64::MAX instead of overflowing (a unit test with counts near u64::MAX)
- [ ] #4 Meshes that fit are unchanged: FS-103's tests pass unchanged
- [ ] #5 If FS-111 is Done: the facade maps OutOfMemory to a message ID with the cause and the fix, and its test of the mapping covers the new variant
- [ ] #6 cargo xtask check passes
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
<!-- SECTION:NOTES:END -->
