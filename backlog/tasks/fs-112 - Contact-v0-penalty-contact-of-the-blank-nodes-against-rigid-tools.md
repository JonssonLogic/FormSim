---
id: FS-112
title: 'Contact v0: penalty contact of the blank nodes against rigid tools'
status: Done
assignee:
  - '@implementer-b'
created_date: '2026-12-13T18:08:19Z'
updated_date: '2026-12-24T22:58:33Z'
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
The contact pass of M1 in `formsim-contact`: one-way penalty contact of the blank's nodes against the tools' triangle meshes, with the rules of `docs/theory/explicit.md#contact-in-m1` (ADR-0008 with M1's simplifications): the closest point through FS-107's hierarchy in the tool's own frame, the open-boundary and crossing rules, the gap with t0/2, the penalty stiffness 0.1 m/Δt², no damping and no friction, and the initial-penetration check. The explicit loop (FS-106) calls it once per time step; it is hot code and runs in parallel over the nodes. This task was split from the plan's FS-106 to keep each task to one crate. The scaffold (#22, merged as 93595a5) holds the types, the signatures, doc comments that settle every open point, and 29 acceptance tests; the work is the two function bodies and a benchmark.

**Requirements:** R-QA-01 (the contact rung of the verification ladder). R-PROC-03 (friction) comes with FS-224.

**Owned paths:** `crates/formsim-contact/src/penalty.rs` (the function bodies, and private helpers in it); `crates/formsim-contact/benches/` (new) with its `[[bench]]` entry in `crates/formsim-contact/Cargo.toml`. `crates/formsim-contact/tests/` may gain tests, but the scaffold's tests are only un-ignored, never changed. Shared files (implementer.md's hard rules): criterion's lines in Cargo.toml (a dev-dependency of formsim-contact, ADR-0003, and its `[workspace.dependencies]` entry if no merged task has added it yet) and Cargo.lock.

**Contracts:** none.

**Theory:** `docs/theory/explicit.md#contact-in-m1` (the five steps, why 0.1 m/Δt², the initial penetration, determinism); `docs/theory/geometry.md#normals` and `#bounding-volume-hierarchy`; ADR-0008.

**Interface:** the merged scaffold. The doc comments in `penalty.rs` settle the order within a node, the error that is reported, d = 0, the radius, the order of operations, the zero vectors, the empty inputs and the panics; follow them.

```rust
/// A tool's triangle mesh in its own frame, with its hierarchy, built once (tool.rs, complete).
pub struct ToolSurface { /* private */ }
impl ToolSurface {
    pub fn new(mesh: TriMesh) -> ToolSurface;
    pub fn mesh(&self) -> &TriMesh;
    pub fn bvh(&self) -> &Bvh;
}

/// A tool as the pass sees it: its surface and its current translation s(t)·a.
pub struct ContactTool<'a> { pub surface: &'a ToolSurface, pub translation: Vec3 }

/// The pass's results and its working memory, sized once for a mesh and a tool count (complete).
pub struct ContactForces { /* private */ }
impl ContactForces {
    pub fn new(n_nodes: usize, n_tools: usize) -> ContactForces;
    /// Each node's total force from the tools.
    pub fn node_forces(&self) -> &[Vec3];
    /// Each tool's total force on the blank; the force on the tool is its negative.
    pub fn tool_forces(&self) -> &[Vec3];
    /// The force of one tool on one node.
    pub fn force(&self, node: NodeId, tool: ToolId) -> Vec3;
}

/// To implement: explicit.md's five steps at one time, in parallel over the nodes.
pub fn contact_pass(
    nodes: &[Vec3], masses: &[f64], t0: f64, dt_next: f64,
    tools: &[ContactTool<'_>], forces: &mut ContactForces,
) -> Result<(), ContactError>;

/// A node at g < -0.01 t0 at t = 0, with its tool and gap.
pub struct Penetration { pub node: NodeId, pub tool: ToolId, pub gap: f64 }

/// To implement: the check at t = 0, with an infinite radius, in node order, then tool order.
pub fn initial_penetrations(nodes: &[Vec3], t0: f64, tools: &[ContactTool<'_>]) -> Vec<Penetration>;

pub enum ContactError {
    /// (x - p)·n < 0 within the radius; the lowest such node, and its first tool in tool order.
    Crossing { node: NodeId, tool: ToolId, distance: f64 },
    /// A node's position is NaN or infinite: the simulation has diverged.
    NotFinite { node: NodeId },
}
```

**Benchmark:** `benches/pass.rs` with criterion: a pass of 10 000 nodes against a tessellated sphere; the pull request records the numbers as the baseline (FS-235).

**Pitfalls:** those of `docs/theory/explicit.md#pitfalls` on contact, and:
- The normal is the feature's (face, edge or vertex pseudo-normal), oriented from the tool toward the blank; g > 0 is open. The gap is (q − p)·n − t0/2, not computed from the distance |q − p|: the two differ near an edge.
- Check the open boundary before the crossing: a node beside an open edge is not behind the surface.
- The query point is the node minus the tool's translation; the hierarchy is never rebuilt or moved.
- Compute k as `0.1 * mass / (dt_next * dt_next)`, g as d − t0/2 and the force as `n * (-k * g)`, and write +0.0 where there is no force: the tests compare bits.
- Each node writes only its own forces; the tool totals are `formsim_core::par::ordered_sum_n` over the nodes in node order, and several tools add up in tool order.
- With several crossing nodes, report the lowest node ID, so that the error does not depend on the thread count: `find_map_any` and `try_for_each` do not give it.
- With no tools, `par_chunks_mut(0)` panics: handle that case apart, as the doc comment says.
- The initial check tests each position before the query and skips a node that is not finite: with an infinite radius the query finds a point even for a node at infinity.
- Both functions check their inputs before the loop and panic, with messages that start with `contact_pass:` or `initial_penetrations:`, which the tests match.

**Out of scope:** the current thickness, tool offsets, damping and friction (FS-224); Nagata tools and candidate lists (FS-222, FS-223); the step loop and the energies (FS-106).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A node of mass 1e-8 t at a gap of -0.001 mm above a tool face (t0 = 1 mm), with the following step Δt = 3e-7 s, gets the force 11.1111111111111 N·n, with n the face normal pointing from the tool toward the blank (k = 0.1 m/Δt² = 11111.1111111111 N/mm, explicit.md#reference-values), within 1e-13 relative; the tool's total in `tool_forces`, the force the tool exerts on the blank, is the same vector
- [x] #2 A node at g > 0, at g = 0 exactly, or farther than t0 from the tool gets no force
- [x] #3 Crossing: a node with (x - p)·n < 0 within the radius returns ContactError::Crossing naming the node and the tool; with several crossing nodes the lowest node ID, in pools of 1 and 16 threads
- [x] #4 Open boundary: a node near a boundary edge, or a vertex on one, of an open tool surface gets no force even where its gap would be negative; a node at the same depth over an interior edge of that surface does
- [x] #5 Edge normal: a node near the convex edge between two faces at 90° gets its force along the edge's pseudo-normal (the bisector of the two face normals), not along either face normal
- [x] #6 Tool frame: a tool translated by d gives the same forces as the nodes translated by -d, within 1e-12 relative
- [x] #7 Several tools: a node pinched between two parallel tools gets the sum of both forces, added in tool order, and each tool's total is the ordered sum over the nodes
- [x] #8 Initial penetrations: with an infinite radius, nodes at g < -0.01 t0 against a feature not on an open boundary are listed in ascending order, including a node deep inside a closed tool; a node at g = -0.009 t0 is not listed
- [x] #9 Determinism: a pass of 10 000 random nodes (SplitMix64 seed 1) against a tessellated sphere and a plane gives bit-identical node forces and tool totals in pools of 1, 2, 3, 7 and 16 threads
- [x] #10 cargo xtask check passes
<!-- AC:END -->

## Definition of Done
<!-- DOD:BEGIN -->
- [x] #1 Acceptance tests pass, with the evidence in the pull request
- [x] #2 cargo xtask check is green
- [x] #3 No test deleted or weakened and no tolerance loosened without an ADR
- [x] #4 Public items documented; the theory chapter updated if a formula changed
- [x] #5 Handoff section in the pull request, with the follow-up work listed; the orchestrator records both
- [x] #6 CHANGELOG entry for user-visible changes; before/after benchmark for hot-code changes
<!-- DOD:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From FS-107's scaffold (#12): Bvh::closest must get the mesh the hierarchy was built from, so FS-112's scaffold keeps each tool's TriMesh and Bvh in one value. Every accepted mesh meets the fold rule (geometry.md, "Normals"), so the pseudo-normals of its interior edges and vertices have a direction. The exception in M1 is a vertex where two fans meet: its normal mixes the two (FS-222 detects such vertices in M2).

2026-12-19 · Opus 5.5 (orchestrator) · From FS-107's review: Bvh::closest returns None for a NaN radius or a NaN query point, without a signal, and treats a negative radius as its absolute value. The contact pass checks that node positions are finite (see also FS-257).

2026-12-24 · Opus 5.5 (orchestrator) · Scaffold merged as 93595a5 (#22), approved in round 2. The interface above is the scaffold's: ContactForces replaces ContactScratch and the output slices (clippy's limit of 7 arguments), ToolSurface pairs a mesh with its hierarchy, ContactError gains NotFinite, and both functions panic on a caller's bugs before their loop. The Crossing message names two tools closer than the blank's thickness and the element size, not the speed: the penalty gives way by 10 p Δt²/(ρ t0), whatever the speed.

2026-12-24 · Opus 5.5 (orchestrator) · Claimed. Branch: task/FS-112-penalty-contact. Agent: implementer-b. The verifier starts at the claim (numerics): verify/FS-112-penalty-contact.

2026-12-24 · Sonnet 5.5 · `contact_pass` and `initial_penetrations` in `crates/formsim-contact/src/penalty.rs`, plus `benches/pass.rs` with its `[[bench]]` entry and criterion as a dev-dependency (Cargo.lock updated) · all 29 scaffold tests pass (18 pass, 10 initial, 1 determinism); `cargo xtask check` green · design: a node's work is one `node_forces` call over `par_chunks_mut(n_tools)` zipped with the node totals, and the error is the lowest-node result of an associative `reduce`, so no allocation and no thread dependence; tool totals are `ordered_sum_n` per tool; the no-tools case is handled apart; `initial_penetrations` uses `flat_map_iter` and `collect`, which keeps node order; `node_forces` carries `#[allow(clippy::too_many_arguments)]` (8 arguments, private) · follow-up for FS-235: the baseline above, and the tool totals read `per_tool` with stride n_tools, which a profile may want transposed · none · `cargo test -p formsim-contact`; `cargo bench -p formsim-contact --bench pass`
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged as aa3a6f7 (#25), with the verifier's reference values as e0dc914 (#31). M1's penalty contact pass and the initial-penetration check, deterministic for any thread count, after two review rounds.
<!-- SECTION:FINAL_SUMMARY:END -->
