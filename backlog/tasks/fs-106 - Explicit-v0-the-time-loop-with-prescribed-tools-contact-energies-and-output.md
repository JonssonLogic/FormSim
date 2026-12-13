---
id: FS-106
title: 'Explicit v0: the time loop with prescribed tools, contact, energies and output'
status: To Do
assignee: []
created_date: '2026-12-13T18:08:07Z'
updated_date: '2026-12-13T18:09:31Z'
labels:
  - tier-a
  - lane-explicit
  - numerics
milestone: m-1
dependencies:
  - FS-102
  - FS-103
  - FS-105
  - FS-112
ordinal: 106000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The forming solver's time loop of `docs/theory/explicit.md` in `formsim-explicit`: central differences with the lumped mass and a variable time step, rigid tools that are fixed or follow the stroke with smooth ramps, FS-112's penalty contact, clamped degrees of freedom, the energies and their balance, the failure checks, and output through FS-102's writer, with a progress callback that can cancel. It takes its own input types, not the project file: FS-111 maps a project to them, so this task does not wait for the schema's approval. It is the integration point of M1's numerical lanes, and on the critical path (FS-105 → FS-106 → FS-211).

**Requirements:** R-EXP-01 (energies; an elastic run conserves energy; the balance closes), R-EXP-02 (bit-identical for any thread count), R-PROC-01 (fixed and prescribed tools with smooth ramps), R-QA-01 (the contact rung through FS-112).

**Owned paths:** `crates/formsim-explicit/` (all of it); in the root `Cargo.toml`, new entries under `[workspace.dependencies]` only; `Cargo.lock`.

**Contracts:** none. It writes the M1 forming content that FS-102's format reference defines, and FS-111 builds on its public API: after the merge, changes to it are named in the task that makes them.

**Theory:** `docs/theory/explicit.md`, every section from "Equations of motion" to "Pitfalls"; `docs/theory/shell.md#mass-and-rotary-inertia` and `#time-step`; ADR-0004 (tool motion), ADR-0005 (units, determinism), ADR-0007 and ADR-0008 (with M1's simplifications, explicit.md#contact-in-m1).

**Interface:** the implementer designs it; FS-111 needs, in some form:

```rust
/// The stroke with half-cosine ramps (explicit.md#tool-motion); S > 0, V > 0, tr >= 0, S >= V·tr.
pub struct Stroke { /* S, V, tr */ }
impl Stroke {
    pub fn new(length: f64, speed: f64, ramp: f64) -> Result<Self, ExplicitError>;
    pub fn end(&self) -> f64;              // T = S/V + tr
    pub fn position(&self, t: f64) -> f64; // s(t), evaluated directly, never integrated
    pub fn velocity(&self, t: f64) -> f64; // s′(t)
}
pub enum Motion { Fixed, Prescribed { axis: Vec3, stroke: Stroke } }

/// Everything a forming run needs, in solver terms: the mesh, t0, density, material, shell
/// parameters, clamped degrees of freedom, tools (triangle meshes from FS-107 with their
/// motions), the end time, the time-step factor and the output times.
pub struct FormingSetup { /* ... */ }

pub enum Control { Continue, Cancel }
/// Time, step, Δt, the energies and the balance error.
pub struct Progress { /* ... */ }

/// Runs to the end time or until cancelled; writes the states and histories through the
/// writer. A failure ends the run with an error that names the node or element and the
/// step; every state written before it stays readable.
pub fn run(setup: &FormingSetup, writer: &mut ResultsWriter,
           progress: impl FnMut(&Progress) -> Control) -> Result<RunSummary, ExplicitError>;
```

The pieces of the loop (the central-difference updates of steps 2, 4, 8 and 9, the energy increments) are functions over flat arrays, so that tests can drive them with one degree of freedom or one node. A start option gives initial velocities for the energy and stability tests; the project file does not expose it.

**Benchmark:** a criterion benchmark of one time step on a 100 × 100 mesh with one tool; the pull request records the numbers as the baseline (FS-235).

**Pitfalls:** those of `docs/theory/explicit.md#pitfalls`, and:
- The penalty stiffness uses the step that follows: Δt_{1/2} at the start, Δt_{n+3/2} in step 7.
- Every sum over nodes or elements (energies, tool forces) is `formsim_core::par::ordered_sum`; the element forces reach the nodes through `gather`; never `par_iter().sum()`.
- Fixed degrees of freedom are zeroed in v_{n+1/2}, in a_{n+1} and in v_{n+1}.
- Single-element dynamic tests use a time-step factor of at most 0.79: at 0.9 a free element diverges.
- After a failure, finish the writer so that the states written so far stay readable (R-EXP-03).
- The progress callback runs on the solver's thread: call it at a bounded rate, not every step of a large mesh.

**Out of scope:** friction, damping, offsets and the current thickness in contact (FS-224); several punches in sequence and force control (FS-231); mass scaling (FS-232); symmetry planes (FS-233); full energy accounting with sliding energy (FS-234); adaptivity (FS-243); springback (M3); reading project files (FS-111).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Stroke (explicit.md#reference-values): S 30 mm, V 2000 mm/s, tr 5 ms give s and s′ at tr/3, tr, T/2, T - tr, T - tr/3 and T + tr equal to explicit.md's table within 1e-12 relative (1e-9 mm/s absolute where s′ = 0); s(tr) = V·tr/2 and s(T - tr) = S - V·tr/2 within 1e-15 relative; S < V·tr is rejected
- [ ] #2 One degree of freedom through the loop's steps 2, 4, 8 and 9, with x″ = -ω²x, ω = 1000 rad/s, x0 = 1 mm and v0 = 0: Δt = 1e-4 s gives x100 = -0.836794927110388 mm within 1e-12 relative; ωΔt = 2.036468 gives |x_{n+1}/x_n| tending to 1.464262 within 1e-6; the variable steps Δtk = 1e-4 (0.8 + 0.2 frac(0.6180339887498949 k)) s for k = 0..199 give x200 = 0.663096476596069 mm within 1e-12 relative (explicit.md#reference-values)
- [ ] #3 Penalty bounce of explicit.md#reference-values through the loop and FS-112's contact pass (m = 1e-8 t, wall speed 1000 mm/s, t0 = 1 mm, constant Δt = 3e-7 s): contact for 9 steps, the node leaves at 2.0048668310 V within 1e-9 relative, Wtool = 0.02004866831 N·mm within 1e-9 relative, and after the separation Ekin = Wc within 1e-12 relative and Ec = -4.879e-5 N·mm within 1e-3 relative
- [ ] #4 Energy (R-EXP-01): an elastic, clamped 8 × 8 plate (10 × 10 mm, t 1 mm, NIP 3) started with the transverse velocity v_z = 100 sin(πx/10) sin(πy/10) mm/s keeps Ekin + Eint + Ehg constant within 1e-3 relative over 5000 steps, with a balance error below 1e-3 at every step
- [ ] #5 Clamped degrees of freedom stay exactly zero, bit for bit, in v_{n+1/2}, a_{n+1} and v_{n+1} at every step of a run, for clamped translations only and for all six
- [ ] #6 Stability (explicit.md#central-differences): a single free elastic square started in its dilatation mode stays bounded over 10 000 steps at a time-step factor of 0.79; at 0.9 its amplitude grows and the run stops with an error within 200 steps
- [ ] #7 Dome smoke test: a circular blank (R 25 mm, h 5 mm, 108 elements; mesh.md), t0 1 mm, the BH250 curve, rim clamped, pressed 5 mm at 2000 mm/s by a sphere of radius 10 mm tessellated with four-fold symmetry, runs to the end with a balance error below 1 %, the largest thinning within 5 mm of the pole, and thinning at nodes that a 90° rotation maps onto each other equal within 1 % of the largest thinning
- [ ] #8 Output: states at t = 0, at the first step at or after each output time and at the end; FS-102's reader gives them back with their times, node coordinates, thicknesses, integration-point stresses and ε̄p, transverse shear and tool positions; the histories hold the time step, the energies, the balance error and each tool's force and stroke at least as often as the states
- [ ] #9 Failure checks (explicit.md#central-differences): a non-finite acceleration, an element with a corner Jacobian <= 0, a time step below 1 % of the first and a node that crosses a tool surface each stop the run with an error that names the node or element (and the tool) and the step; afterwards the results file opens and holds every state written before the failure
- [ ] #10 Initial penetration: a node with g < -0.01 t0 at t = 0 against a feature that is not on an open boundary stops the run before the first step with an error that lists the nodes (explicit.md#contact-in-m1)
- [ ] #11 A run whose hardening is evaluated past the last table point reports one beyond-table warning in its summary, not one per point or step (material.md#hardening)
- [ ] #12 Progress and cancel: the callback receives the time, the step, Δt and the energies at a bounded rate; returning Cancel ends the run after the current step, with the outcome Cancelled and the states written so far readable
- [ ] #13 Determinism (R-EXP-02): the dome smoke test gives byte-identical results files in rayon pools of 1, 2, 3, 7 and 16 threads
- [ ] #14 cargo xtask check passes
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
