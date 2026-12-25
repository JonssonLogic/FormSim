---
id: FS-106
title: 'Explicit v0: the time loop with prescribed tools, contact, energies and output'
status: Done
assignee:
  - '@implementer-a'
created_date: '2026-12-13T18:08:07Z'
updated_date: '2026-12-25T02:21:11Z'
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
The forming solver's time loop of `docs/theory/explicit.md` in `formsim-explicit`: central differences with the lumped mass and a variable time step, rigid tools that are fixed or follow the stroke with smooth ramps, FS-112's penalty contact, clamped degrees of freedom, the energies and their balance, the failure checks, and output through FS-102's writer, with a progress callback that can cancel. It takes its own input types, not the project file: FS-111 maps a project to them, so this task does not wait for the schema's approval. It is the integration point of M1's numerical lanes, and on ARCHITECTURE.md's critical path (FS-105 → FS-106 → FS-211), the order in which the orchestrator prefers work; the path is a priority, not a chain of dependencies.

**Requirements:** R-EXP-01 (energies; an elastic run conserves energy; the balance closes), R-EXP-02 (bit-identical for any thread count), R-PROC-01 (fixed and prescribed tools with smooth ramps), R-QA-01 (the contact rung through FS-112).

**Owned paths:** `crates/formsim-explicit/` (all of it). Shared files (implementer.md's hard rules): the Cargo.toml lines and Cargo.lock for rayon, tracing and criterion (a dev-dependency, ADR-0003, with its `[workspace.dependencies]` entry if no merged task has added it yet).

**Contracts:** none. It writes the M1 forming content that FS-102's format reference defines, and FS-111 builds on its public API: after the merge, changes to it are named in the task that makes them.

**Theory:** `docs/theory/explicit.md`, every section from "Equations of motion" to "Pitfalls"; `docs/theory/shell.md#mass-and-rotary-inertia` and `#time-step`; ADR-0004 (tool motion), ADR-0005 (units, determinism), ADR-0007 and ADR-0008 (with M1's simplifications, explicit.md#contact-in-m1).

**Interface:** the implementer designs it; FS-111 needs, in some form:

```rust
/// The stroke with half-cosine ramps (explicit.md#tool-motion); S > 0, V > 0, tr >= 0, S >= V·tr.
/// With tr = 0 there are no ramps: s(t) = V·t up to T, and s′ = V before T and 0 from T.
pub struct Stroke { /* S, V, tr */ }
impl Stroke {
    pub fn new(length: f64, speed: f64, ramp: f64) -> Result<Self, ExplicitError>;
    pub fn end(&self) -> f64;              // T = S/V + tr
    pub fn position(&self, t: f64) -> f64; // s(t), evaluated directly, never integrated
    pub fn velocity(&self, t: f64) -> f64; // s′(t)
}
/// `axis` has unit length: whatever builds a Motion checks or normalises it, never the loop.
pub enum Motion { Fixed, Prescribed { axis: Vec3, stroke: Stroke } }

/// Everything a forming run needs, in solver terms: the mesh, t0, density, material, shell
/// parameters, clamped degrees of freedom, tools (triangle meshes from FS-107 with their
/// motions), the end time, the time-step factor and the output times.
pub struct FormingSetup { /* ... */ }

pub enum Control { Continue, Cancel }
/// Time, step, Δt, the energies and the balance error.
pub struct Progress { /* ... */ }

/// Runs to the end time or until cancelled; writes the mesh (with the tools' meshes), the
/// states and the histories through the writer, which it borrows: the caller finishes the
/// writer after `run` returns, whatever the outcome. A failure ends the run with an error that
/// names the node or element and the step; every state handed to the writer before it stays
/// readable once the caller has finished the writer.
pub fn run(setup: &FormingSetup, writer: &mut ResultsWriter,
           progress: impl FnMut(&Progress) -> Control) -> Result<RunSummary, ExplicitError>;
```

The pieces of the loop (the central-difference updates of steps 2, 4, 8 and 9, the energy increments) are functions over flat arrays, so that tests can drive them with one degree of freedom or one node. A start option gives initial velocities for the energy and stability tests; the project file does not expose it.

**Benchmark:** a criterion benchmark of one time step on a 100 × 100 mesh with one tool; the pull request records the numbers as the baseline (FS-235).

**Pitfalls:** those of `docs/theory/explicit.md#pitfalls`, and:
- The first step is the time-step factor times the smallest Δte of FS-105's `time_steps` at x0; later steps take the Δte that FS-105's `step` returns at x_{n+1}.
- The penalty stiffness uses the step that follows: Δt_{1/2} at the start, Δt_{n+3/2} in step 7.
- FS-112's contact (merged scaffold): build each tool's `ToolSurface` once, before the loop; in each step make the `ContactTool`s with the current translations s(t)·a, and pass one `ContactForces`, sized once for the mesh and the tool count. `contact_pass` panics on a translation that is not finite, so compute s(t) only from a validated `Stroke`.
- Call FS-112's `initial_penetrations` once, before the first step, and stop the run if it lists a node (AC #10). Without it, a node behind a tool within t0 at t = 0 comes back from the first `contact_pass` as a Crossing, with a message about the wrong cause.
- Every sum over nodes or elements (energies, tool forces) is `formsim_core::par::ordered_sum`; the element forces reach the nodes through `gather`; never `par_iter().sum()`.
- Fixed degrees of freedom are zeroed in v_{n+1/2}, in a_{n+1} and in v_{n+1}.
- Single-element dynamic tests use a time-step factor of at most 0.79: at 0.9 a free element diverges.
- A ramp time of 0 is valid (FS-101 allows tr ≥ 0, and AC #3's wall moves at V from the start), but explicit.md's ramp formulas give (tr/π)·sin(πt/tr) = 0·sin(0/0) = NaN there: with tr = 0, s(t) = V·t on [0, T] and s = S after it; s′ = V on [0, T) and 0 from T.
- Elastic tests (AC #4 and #6) use the von Mises material with a hardening table at σy = 10⁶ MPa, which no point reaches.
- After a failure, `run` returns the error and leaves the writer to the caller, which finishes it, so that the states written so far stay readable (R-EXP-03); FS-111 does that for a run, and this task's own tests do it after `run` returns.
- The progress callback runs on the solver's thread: call it at a bounded rate, not every step of a large mesh.

**Out of scope:** friction, damping, offsets and the current thickness in contact (FS-224); several punches in sequence and force control (FS-231); mass scaling (FS-232); symmetry planes (FS-233); full energy accounting with sliding energy (FS-234); adaptivity (FS-243); springback (M3); reading project files (FS-111).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Stroke (explicit.md#reference-values): S 30 mm, V 2000 mm/s, tr 5 ms give s and s′ at tr/3, tr, T/2, T - tr, T - tr/3 and T + tr equal to explicit.md's table within 1e-12 relative (1e-9 mm/s absolute where s′ = 0); s(tr) = V·tr/2 and s(T - tr) = S - V·tr/2 within 1e-15 relative; with tr = 0 (S 30 mm, V 2000 mm/s, T = 15 ms), s(0) = 0, s(T/2) = 15 mm within 1e-15 relative, s′ = 2000 mm/s at 0 and T/2, s′(T + 1 ms) = 0 and nothing is NaN; with S = V·tr (S 10 mm, V 2000 mm/s, tr 5 ms, no constant-speed phase), s(tr) = 5 mm and s(T) = 10 mm within 1e-15 relative; S < V·tr is rejected
- [x] #2 One degree of freedom through the loop's steps 2, 4, 8 and 9, with x″ = -ω²x, ω = 1000 rad/s, x0 = 1 mm and v0 = 0: Δt = 1e-4 s gives x100 = -0.836794927110388 mm within 1e-12 relative; ωΔt = 0.9·2√1.28 = 2.0364675298172568 (a single free square at the factor 0.9) gives |x41/x40| = 1.46426220702802 within 1e-12 relative, the larger root of λ² - (2 - ω²Δt²)λ + 1 = 0 (explicit.md's 2.036468 and 1.464262 are this pair rounded; the unrounded pair computed by the orchestrator, and by step 40 the ratio is within 3e-14 of the root); the variable steps Δtk = 1e-4 (0.8 + 0.2 frac(0.6180339887498949 k)) s for k = 0..199 give x200 = 0.663096476596069 mm within 1e-12 relative (explicit.md#reference-values)
- [x] #3 Penalty bounce of explicit.md#reference-values through the loop and FS-112's contact pass (m = 1e-8 t, wall speed 1000 mm/s from the start, a stroke with tr = 0, t0 = 1 mm, constant Δt = 3e-7 s): contact for 9 steps, the node leaves at 2.0048668310 V within 1e-9 relative, Wtool = 0.02004866831 N·mm within 1e-9 relative, and after the separation Ekin = Wc within 1e-12 relative and Ec = -4.879e-5 N·mm within 1e-3 relative
- [x] #4 Energy (R-EXP-01, ADR-0012): an elastic, clamped 8 × 8 plate (10 × 10 mm, t 1 mm, NIP 3; E 207 000 MPa, ν 0.28, ρ 7.85e-9 t/mm³ and a hardening table at σy = 10⁶ MPa; all six degrees of freedom of the boundary nodes clamped), started at the free nodes with the transverse velocity v_z = 100 sin(πx/10) sin(πy/10) mm/s and the Kirchhoff rotation rates ω_x = ∂v_z/∂y = 10π sin(πx/10) cos(πy/10) rad/s and ω_y = −∂v_z/∂x = −10π cos(πx/10) sin(πy/10) rad/s, and run at a time-step factor of 0.2, keeps Ekin + Eint + Ehg within 1e-3 relative of Ekin(0) over 5000 steps, with a balance error below 1e-3 at every step; Ekin(0), which now holds rotary kinetic energy, equals the verifier's value. The verifier's reference gives 2.07e-4 for the largest deviation and 2.85e-4 for the largest balance error. Why the limits fit: with whole-step velocities, central differences make a mode's energy oscillate by (ωΔt)²/4 relative (checked by the orchestrator on one degree of freedom), 1.35e-4 for the 8 × 8 BT plate's first mode alone (ω1 ≈ 4.98e5 rad/s, Δt ≈ 4.7e-8 s) at this factor, but 2.74e-3 at the default 0.9; the start also feeds higher bending modes, so the plate's modal bound is 2.17e-4 (the verifier). A start with v_z only also excites the rotation-against-shear modes, and its balance error reaches 1.52e-3 (ADR-0012)
- [x] #5 Clamped degrees of freedom stay exactly zero, bit for bit, in v_{n+1/2}, a_{n+1} and v_{n+1} at every step of a run, for clamped translations only and for all six
- [x] #6 Stability (explicit.md#central-differences): a single free elastic square (σy = 10⁶ MPa) started in its dilatation mode stays bounded over 10 000 steps at a time-step factor of 0.79; at 0.9 its amplitude grows and the run stops with an error within 200 steps
- [x] #7 Dome smoke test: a circular blank (R 25 mm, h 5 mm, 108 elements; mesh.md), t0 1 mm, the BH250 curve, rim clamped, pressed 5 mm at 2000 mm/s by a sphere of radius 10 mm tessellated with four-fold symmetry, runs to the end with a balance error (explicit.md#energies, itself a ratio) below 0.01 at every history row, because the penalty contact alone leaves 0.24 % of Wtool in the bounce of AC #3 and plasticity on a coarse mesh adds to it; the largest thinning within 5 mm of the pole; and thinning at nodes that a 90° rotation maps onto each other equal within 1 % of the largest thinning (absolute), because rounding differs between the rotated nodes and plasticity can amplify it
- [x] #8 Output: states at t = 0, at the first step at or after each output time and at the end; FS-102's reader gives back the mesh with the tools' triangle meshes, and the states with their times, node coordinates, thicknesses, integration-point stresses and ε̄p, transverse shear and tool positions; the histories hold the time step, the energies, the balance error and each tool's force and stroke at least as often as the states
- [x] #9 Failure checks (explicit.md#central-differences): a non-finite acceleration, an element with a corner Jacobian <= 0, a time step below 1 % of the first and a node that crosses a tool surface each stop the run with an error that names the node or element (and the tool) and the step; afterwards, once the test has finished the writer, the results file opens and holds every state written before the failure
- [x] #10 Initial penetration: a node with g < -0.01 t0 at t = 0 against a feature that is not on an open boundary stops the run before the first step with an error that lists the nodes (explicit.md#contact-in-m1), found with FS-112's initial_penetrations; the message tells the two cases apart, and a test has a node of each: a gap below -t0/2 puts the node behind the tool's surface (fix: check the tool's normals and its position), and a gap from -t0/2 to -0.01 t0 puts the blank within half its thickness of the tool (fix: move the tool or the blank apart)
- [x] #11 A run whose hardening is evaluated past the last table point reports one beyond-table warning in its summary, not one per point or step (material.md#hardening)
- [x] #12 Progress and cancel: the callback receives the time, the step, Δt and the energies at a bounded rate; returning Cancel ends the run after the current step, with the outcome Cancelled, and once the test has finished the writer the states written so far are readable
- [x] #13 Determinism (R-EXP-02): the dome smoke test gives byte-identical results files in rayon pools of 1, 2, 3, 7 and 16 threads
- [x] #14 cargo xtask check passes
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
2026-12-23 · Opus 5.5 (orchestrator) · From FS-101 (#16, ADR-0009 accepted): take the end time from Project::end_time after validate reports no problem. A ramp time of 0 is valid and means no ramp: explicit.md's ramp formulas are 0/0 at tr = 0, so evaluate s(t) = V t up to T = S/V, then S (FS-260 updates the theory).

2026-12-23 · Opus 5.5 (orchestrator) · From FS-102 (#18, merged as ad9c8d4; ADR-0010 accepted): write through ResultsWriter: an OPERATION with the tools, a MESH, then STATE and HISTORY records, with integration points in ascending ζ (−1 at the bottom, +1 at the top), handing the writer owned copies. Times are f64.

2026-12-23 · Opus 5.5 (orchestrator) · From FS-105 (#20, merged as 6b70d15; reference values #19, 2b68d15): use step, time_steps (at x0), lumped_mass, ElementStates and StepOutputs::beyond_table (one warning per run, criterion 11). Validate the density, t0 and Δt before the run, and reject an element whose Δte at x0 is not finite and positive. The element pass does not check an element's own state (t, σ23, σ31, Q) for finite values (FS-262).

2026-12-24 · Opus 5.5 (orchestrator) · Owner decision: a large allocation that fails is reported with its cause and fix (try_reserve), not left to abort the process, and there is no fixed memory limit. FS-264 does it for the mesher; the solver's setup follows in a task filed when FS-106 is Done.

2026-12-24 · Opus 5.5 (orchestrator) · From FS-112's scaffold (#22, merged as 93595a5) and its review: two pitfalls (the contact types, and initial_penetrations before the first step), and criterion 10's message now tells a node behind the surface from a blank too close to the tool.

2026-12-24 · Opus 5.5 (orchestrator) · From FS-260 (#28, merged as d08a148) and its review: explicit.md now states the case tr = 0 (s = V t up to T = S/V, then S; s' = V before T and 0 from T on). In f64, V·(S/V) is not always exactly S: with S = 7 mm and V = 1500 mm/s it is 8.9e-16 mm over. The stroke must give exactly s = S and s' = 0 at t = T and after, for any tr; test it with such cases.

2026-12-25 · Opus 5.5 (orchestrator) · Claimed. Branch: task/FS-106-explicit-loop. Agent: implementer-a. The verifier starts at the claim (numerics): verify/FS-106-explicit-loop.

2026-12-25 · Opus 5.5 (orchestrator) · The verifier's reference values are pull request #33 (tools/refcalc/fs_106_explicit_loop.py, 52 second-way checks; 29 task values agree, 4 differ, all in AC #4). Finding 1, for the owner: in the verifier's reference, a correct linearised BT plate with AC #4's w-only start reaches a balance error of 1.52e-3, above the criterion's 1e-3 first at step 25; the start excites rotation-against-shear modes (6 to 6.7e6 rad/s). With Kirchhoff rotation rates at the start the maximum is 2.85e-4, and with factor 0.1 it is 3.74e-4 (the full table is in #33). A tolerance or criterion change needs an ADR and the owner's decision. Finding 2: the criterion's ω ≈ 5.6e5 is the thin-plate value; the 8×8 BT plate has ω1 = 4.98e5, so (ω1Δt)²/4 is 1.35e-4 at factor 0.2 and 2.74e-3 at 0.9 (the explanation only). Finding 3: AC #6's stop at factor 0.9 relies on round-off seeding the deviatoric mode (it grew about 1.83 per step after the dilatation settled into a period-2 cycle); explicit.md's 1.46 per step holds only in the linear phase. The implementer was told not to change the tolerance, the setup or the implementation to pass AC #4, and to report its measured maximum.

2026-12-25 · Opus 5.5 (implementer-a) · The explicit forming loop in `formsim-explicit`: `Stroke` and `Motion` (motion.rs); the loop's pieces over flat arrays (pieces.rs); `FormingSetup`, `Clamp`, `Fixed`, `Tool` and their validation with `SetupError` (setup.rs, error.rs); `Solver` with the start, steps 1 to 10 and the failure checks (solver.rs); `run` with the output schedule, history rows, progress and cancel, `RunSummary`, `Outcome`, `Warning` (run.rs, output.rs); `Energies` (energy.rs); a one-step benchmark (benches/step.rs) · 59 tests pass and 1 is ignored: criterion 4's balance-error limit (`tests/energy.rs::the_balance_error_stays_below_1e_3_at_every_step`, 1.5224e-3 at step 1248, first at or above 1e-3 at step 25, as in the verifier's reference); the energy drift of criterion 4 is met (8.42e-4); `cargo xtask check` green; benchmark baseline 4.11 ms per step · follow-up work: (1) the owner decides criterion 4's balance-error limit (ADR), then the test's `#[ignore]` goes; (2) the solver's setup with `try_reserve` for its large allocations (owner decision of 2026-12-24, a task filed when FS-106 is Done); (3) a diverging run whose Δt grows with its elements can pass its end time before a failure check fires (`tests/stability.rs`: at the factor 0.9 a 1 ms run "completes" at step 174, the element collapses at step 176), so a stop on a balance error far above 1 or on Δt growth is worth an owner decision; and the stop itself rests on round-off (the verifier's finding 3), so a change in the order of the floating-point operations, as in FS-235, can move step 176, or remove the stop if the square's symmetry then survives exactly; (4) explicit.md could say that the balance error can reach twice the relative energy drift (its denominator is about half the total energy when energy moves between kinetic and internal) and that its largest value sits at the first contact, when the energies are small (the dome: 2.37 % in step 991 over all steps, 0.55 % at most at the history rows); (5) a clockwise element passes the start check, since its frame comes from its own diagonals: orientation against the blank's normal is the mesher's guarantee, and a check is needed if meshes come from elsewhere; (6) the dome tests take about 100 s of the suite in a debug build (the element pass costs about 26 µs per element and step there): an `opt-level` for the numerics crates in the dev profile would cut the suite's time (root Cargo.toml, owner decision); (7) FS-262 (the element pass does not check the element state for finite values) stays open · open questions: criterion 4's balance-error limit · `cargo test -p formsim-explicit`; `cargo test -p formsim-explicit --test energy -- --include-ignored`; `cargo bench -p formsim-explicit --bench step`; `cargo xtask check -q`

2026-12-25 · Opus 5.5 (orchestrator) · Waiting for the owner: criterion 4's balance-error limit. The implementer (#34) measured what the verifier (#33) computed: with the w-only start the largest balance error is 1.5224e-3 (step 1248), at or above 1e-3 first at step 25; the drift part is met (8.42e-4). Options, from the verifier's table: keep the start and raise the limit (to about 2e-3), start with Kirchhoff rotation rates (2.85e-4), or run the test at factor 0.1 (3.74e-4). The decision goes into an ADR; then the test's #[ignore] goes. Also for the owner (the handoff's follow-up 3): a diverging run whose Δt grows can pass its end time before a failure check fires; a stop on a balance error far above 1 or on Δt growth would catch it. The round 1 review waits for the next session (the owner's request of 2026-12-25), and can run before the decision: it names the concerns of the DONE_WITH_CONCERNS report.

2026-12-25 · Opus 5.5 (orchestrator) · Owner decision, ADR-0012 (#35, merged as 345ce02): criterion 4 starts the plate with the transverse velocity and the Kirchhoff rotation rates (ω_x = ∂v_z/∂y, ω_y = −∂v_z/∂x); the limits (1e-3) and the factor (0.2) stay. Criterion 4 is amended, and its explanation now uses the BT plate's ω1 = 4.98e5 rad/s (the verifier's finding 2). The setup's start option needs rotation rates as well as translations; the verifier adds checks for the new start's Ekin(0), deviation and balance error to #33; the test then loses its #[ignore]. Also decided: the divergence stop (a run whose Δt grows can pass its end time before a failure check fires) becomes a follow-up task when FS-106 is Done, not a change to FS-106. The previous session's implementer and verifier cannot be resumed: their branches were freed (no uncommitted work), and new agents take them after the round 1 verdict.

2026-12-25 · Opus 5.5 (orchestrator) · The verifier's update for ADR-0012 is #33 at 73fd15b (only tools/refcalc/): Ekin(0) = 1.0096227030817449213e-3 N·mm (9.8125e-4 translational and 2.8372703081744921e-5 rotary, over the 49 free nodes); at the factor 0.2 over 5000 steps the largest deviation is 2.0683691891e-4 (step 4379) and the largest balance error 2.8459107728e-4 (step 4423); a sign error in the rotation rates gives a balance error of 5.05e-3 and slopes as rates 2.38e-3, with Ekin(0) unchanged, so only the balance error catches them. Criterion 4's explanation now says that 1.35e-4 is the first mode alone and the plate's modal bound is 2.17e-4.

2026-12-25 · Opus 5.5 (orchestrator) · Round 1: #34 (head d1de850) changes requested; #33 (head 84ddd1c) approve. Must fix: (1) criterion 3 does not run through the loop: tests/penalty_bounce.rs rebuilds it from the pieces, and two wrong solvers (step 7's stiffness from the wrong Δt; Wtool from one end of the step) pass all 59 tests; a single rigid element through Solver::step gives the reference values; (2) no test checks the Δt of the penalty stiffness (Δt1/2 at the start, Δtn+3/2 in step 7) or the trapezoidal Wtool: a step-by-step replay on the pressed plate of tests/output.rs. Should fix: the tool axis checked for unit length (setup.rs:269), two tests that hang instead of failing, a stepped test with two tools, Δt1/2 underflowing to 0, comments that claim more than the code. The reviewer confirmed criterion 4's measurement (1.52237e-3 at step 1248, first at or above 1e-3 at step 25). The previous implementer cannot be resumed, so a new implementer-a continues the branch with round 1's points and ADR-0012's criterion 4; no escalation (the first such verdict). #33's 73fd15b (ADR-0012) is re-reviewed in round 2.

2026-12-25 · Opus 5.5 (orchestrator) · Round 2: #34 approved at 4858bb5 (the round 1 points fixed; criterion 4 with ADR-0012's start: deviation 2.0683695534e-4 in step 4379, balance error 2.8459130645e-4 in step 4423, against the verifier's 2.0683691891e-4 and 2.8459107728e-4); #33 approved at 73fd15b. Merged #33 as b02c417 and #34 as cfb6baa. Filed FS-270 (the solver's allocations with try_reserve), FS-271 (a diverging run stops instead of completing) and FS-272 (element orientation); notes on FS-111, FS-230, FS-235, FS-262 and FS-264. For the owner: an opt-level for the numerics crates in the dev profile (root Cargo.toml) would cut the dome tests' 100 s in a debug build.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged as cfb6baa (#34); reference values b02c417 (#33). The explicit forming loop with prescribed tools, penalty contact, energies, failure checks, output and cancel; criterion 4 follows ADR-0012.
<!-- SECTION:FINAL_SUMMARY:END -->
