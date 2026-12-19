---
id: FS-112
title: 'Contact v0: penalty contact of the blank nodes against rigid tools'
status: To Do
assignee: []
created_date: '2026-12-13T18:08:19Z'
updated_date: '2026-12-19T21:18:29Z'
labels:
  - tier-b
  - lane-explicit
  - numerics
milestone: m-1
dependencies:
  - FS-107
ordinal: 112000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The contact pass of M1 in `formsim-contact`: one-way penalty contact of the blank's nodes against the tools' triangle meshes, with the rules of `docs/theory/explicit.md#contact-in-m1` (ADR-0008 with M1's simplifications): the closest point through FS-107's hierarchy in the tool's own frame, the open-boundary and crossing rules, the gap with t0/2, the penalty stiffness 0.1 m/Δt², no damping and no friction, and the initial-penetration check. The explicit loop (FS-106) calls it once per time step; it is hot code and runs in parallel over the nodes. This task was split from the plan's FS-106 to keep each task to one crate. The scaffold (`FS-112: Scaffold`, written after FS-107's scaffold) holds the types, the signatures and the acceptance tests; the work is the function bodies and a benchmark.

**Requirements:** R-QA-01 (the contact rung of the verification ladder). R-PROC-03 (friction) comes with FS-224.

**Owned paths:** `crates/formsim-contact/src/penalty.rs` (the function bodies, and private helpers in it); `crates/formsim-contact/benches/` (new) with its `[[bench]]` entry in `crates/formsim-contact/Cargo.toml`. `crates/formsim-contact/tests/` may gain tests, but the scaffold's tests are only un-ignored, never changed. Shared files (implementer.md's hard rules): criterion's lines in Cargo.toml (a dev-dependency of formsim-contact, ADR-0003, and its `[workspace.dependencies]` entry if no merged task has added it yet) and Cargo.lock.

**Contracts:** none.

**Theory:** `docs/theory/explicit.md#contact-in-m1` (the five steps, why 0.1 m/Δt², the initial penetration, determinism); `docs/theory/geometry.md#normals` and `#bounding-volume-hierarchy`; ADR-0008.

**Interface:** the scaffold, merged before this task is Ready; planned (names as merged):

```rust
/// A rigid tool as the pass sees it: its mesh and hierarchy, built in the tool's own frame,
/// and its current translation s(t)·a.
pub struct ContactTool<'a> { pub mesh: &'a TriMesh, pub bvh: &'a Bvh, pub translation: Vec3 }

/// The pass of explicit.md#contact-in-m1 at one time, in parallel over the nodes: for each
/// node and each tool in tool order, the closest point within the radius t0 of the node
/// moved into the tool's frame, the open-boundary and crossing rules, the gap
/// g = (x - p)·n - t0/2 and, for g < 0, the force -k g n with k = 0.1 m/Δt², Δt the step
/// that follows. Overwrites `node_forces` with each node's total and `tool_forces` with
/// each tool's total force on the blank, an ordered sum over the nodes.
pub fn contact_pass(
    nodes: &[Vec3], masses: &[f64], t0: f64, dt_next: f64, tools: &[ContactTool<'_>],
    scratch: &mut ContactScratch, node_forces: &mut [Vec3], tool_forces: &mut [Vec3],
) -> Result<(), ContactError>;

/// Per-node, per-tool forces, sized once for a mesh and a tool count, so the pass does not allocate.
pub struct ContactScratch { /* ... */ }

/// At t = 0, with an infinite radius: every node with g < -0.01 t0 against a feature that is
/// not on an open boundary, ascending by node, with its tool and gap.
pub fn initial_penetrations(nodes: &[Vec3], t0: f64, tools: &[ContactTool<'_>]) -> Vec<Penetration>;

pub enum ContactError {
    /// (x - p)·n < 0 within the radius: the node's mid-surface has passed through the tool
    /// surface. The lowest such node; the caller adds the step.
    Crossing { node: NodeId, tool: ToolId, distance: f64 },
}
```

**Benchmark:** `benches/pass.rs` with criterion: a pass of 10 000 nodes against a tessellated sphere; the pull request records the numbers as the baseline (FS-235).

**Pitfalls:** those of `docs/theory/explicit.md#pitfalls` on contact, and:
- The normal is the feature's (face, edge or vertex pseudo-normal), oriented from the tool toward the blank; g > 0 is open.
- Check the open boundary before the crossing: a node beside an open edge is not behind the surface.
- The query point is the node minus the tool's translation; the hierarchy is never rebuilt or moved.
- Each node writes only its own forces; the tool totals are `formsim_core::par::ordered_sum_n` over the nodes in node order, and several tools add up in tool order.
- With several crossing nodes, report the lowest node ID, so that the error does not depend on the thread count.

**Out of scope:** the current thickness, tool offsets, damping and friction (FS-224); Nagata tools and candidate lists (FS-222, FS-223); the step loop and the energies (FS-106).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A node of mass 1e-8 t at a gap of -0.001 mm above a tool face (t0 = 1 mm), with the following step Δt = 3e-7 s, gets the force 11.1111111111111 N·n, with n the face normal pointing from the tool toward the blank (k = 0.1 m/Δt² = 11111.1111111111 N/mm, explicit.md#reference-values), within 1e-13 relative; the tool's total in `tool_forces`, the force the tool exerts on the blank, is the same vector
- [ ] #2 A node at g > 0, at g = 0 exactly, or farther than t0 from the tool gets no force
- [ ] #3 Crossing: a node with (x - p)·n < 0 within the radius returns ContactError::Crossing naming the node and the tool; with several crossing nodes the lowest node ID, in pools of 1 and 16 threads
- [ ] #4 Open boundary: a node near a boundary edge, or a vertex on one, of an open tool surface gets no force even where its gap would be negative; a node at the same depth over an interior edge of that surface does
- [ ] #5 Edge normal: a node near the convex edge between two faces at 90° gets its force along the edge's pseudo-normal (the bisector of the two face normals), not along either face normal
- [ ] #6 Tool frame: a tool translated by d gives the same forces as the nodes translated by -d, within 1e-12 relative
- [ ] #7 Several tools: a node pinched between two parallel tools gets the sum of both forces, added in tool order, and each tool's total is the ordered sum over the nodes
- [ ] #8 Initial penetrations: with an infinite radius, nodes at g < -0.01 t0 against a feature not on an open boundary are listed in ascending order, including a node deep inside a closed tool; a node at g = -0.009 t0 is not listed
- [ ] #9 Determinism: a pass of 10 000 random nodes (SplitMix64 seed 1) against a tessellated sphere and a plane gives bit-identical node forces and tool totals in pools of 1, 2, 3, 7 and 16 threads
- [ ] #10 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [ ] #1 Acceptance tests pass, with the evidence in the pull request
- [ ] #2 cargo xtask check is green
- [ ] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [ ] #4 Public items documented; the theory chapter updated if a formula changed
- [ ] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [ ] #6 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From FS-107's scaffold (#12): Bvh::closest must get the mesh the hierarchy was built from, so FS-112's scaffold keeps each tool's TriMesh and Bvh in one value. Every accepted mesh meets the fold rule (geometry.md, "Normals"), so the pseudo-normals of its interior edges and vertices have a direction. The exception in M1 is a vertex where two fans meet: its normal mixes the two (FS-222 detects such vertices in M2).

2026-12-19 · Opus 5.5 (orchestrator) · From FS-107's review: Bvh::closest returns None for a NaN radius or a NaN query point, without a signal, and treats a negative radius as its absolute value. The contact pass checks that node positions are finite (see also FS-257).
<!-- SECTION:NOTES:END -->
