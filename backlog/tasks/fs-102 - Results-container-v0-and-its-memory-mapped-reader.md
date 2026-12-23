---
id: FS-102
title: Results container v0 and its memory-mapped reader
status: Done
assignee:
  - '@implementer-a'
created_date: '2026-12-13T18:07:49Z'
updated_date: '2026-12-23T07:11:55Z'
labels:
  - tier-a
  - lane-results
  - contract
milestone: m-1
dependencies:
  - FS-005
ordinal: 102000
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The binary container behind `.fsres` (results) and `.fsstate` (blank states), in `formsim-results`: a writer that appends records while a run goes on, on its own thread, and a memory-mapped reader that reads them without copying, also from a file that a crash cut short (R-EXP-03). It also defines the M1 forming content (the mesh, the states and the histories that the explicit solver writes) and the derived thinning and thickness strain. The container is a contract: the implementer designs the layout within the requirements below, writes ADR-0010 with "Needs owner: yes" and a byte-level format reference, and the merge waits for the owner's approval. FS-106 writes through it, FS-109 and FS-113 display what it reads, and FS-244 adds the `BlankState` content of `.fsstate` in M2.

**Requirements:** R-EXP-03 (readable up to the last state before a crash), R-EXP-02 (the same run writes the same bytes), R-RES-03 (thinning and thickness, derived).

**Owned paths:** `crates/formsim-results/` (all of it); `docs/decisions/0010-results-container-v0.md`; `docs/formats/results.md` (new). Shared files (implementer.md's hard rules): ADR-0010's row in `docs/decisions/README.md`; one CHANGELOG line; the Cargo.toml lines and Cargo.lock for memmap2, bytemuck and tracing (ADR-0003).

**Contracts:** the `.fsres`/`.fsstate` container, version 0, new, recorded in ADR-0010 (Needs owner: yes). The pull request carries the `contract` label.

**Theory:**
- ARCHITECTURE.md: "Contracts" (magic string and format version), "The process model" (several operations and mesh epochs), "Threads and determinism" (one writer thread with a bounded queue), "Precision and units" (f32 results, f64 states), "Error handling" (solver failures keep every state written).
- ADR-0005: f32 stored results, f64 `.fsstate`, the derived variables thinning (t0 − t)/t0 and ε3 = ln(t/t0).
- `docs/theory/explicit.md#output` and `#energies`: what M1 writes.

**Interface:** the implementer designs the API, and ADR-0010 fixes the file layout. FS-106 and FS-111 need this shape; names may change:

```rust
/// Appends records on a background thread with a bounded queue. The time loop (FS-106)
/// borrows it; its caller (FS-111, or a test) calls finish().
pub struct ResultsWriter { /* ... */ }
impl ResultsWriter {
    pub fn create(path: &Path, header: Header) -> Result<Self, ResultsError>;
    /// Blocks only while the queue is full. An error of the writer thread comes back from
    /// this call or a later one, or from finish(); it is never lost.
    pub fn write_state(&mut self, state: StateRecord) -> Result<(), ResultsError>;
    pub fn write_history(&mut self, rows: HistoryRecord) -> Result<(), ResultsError>;
    pub fn finish(self) -> Result<WriteSummary, ResultsError>;
}

/// A memory-mapped results file; arrays are borrowed from the map, not copied.
pub struct Results { /* ... */ }
impl Results {
    pub fn open(path: &Path) -> Result<Self, ResultsError>;
    pub fn n_states(&self) -> usize;
    /// None past the last state; an index never panics.
    pub fn state(&self, index: usize) -> Option<StateView<'_>>;   // &[f32] slices into the map
    /// The mesh and the tools' meshes, slices into the map.
    pub fn mesh(&self) -> MeshView<'_>;
    /// The history rows, slices into the map.
    pub fn history(&self) -> HistoryView<'_>;
    /// Bytes after the last complete, valid record (0 for a file closed normally).
    pub fn ignored_bytes(&self) -> u64;
}

pub fn thinning(t0: &[f32], t: &[f32], out: &mut [f32]);           // (t0 − t)/t0
pub fn thickness_strain(t0: &[f32], t: &[f32], out: &mut [f32]);   // ln(t/t0)
/// Each element's area |(x3 − x1) × (x4 − x2)|/2 (exact for a flat quad), from a state's nodes.
pub fn element_areas(nodes: &[[f32; 3]], elements: &[[u32; 4]], out: &mut [f32]);
/// The area-weighted mean of the adjacent elements' values, per node. The elements are the
/// node indices as stored (u32), viewed from the map without copying.
pub fn nodal_mean(elements: &[[u32; 4]], areas: &[f32], values: &[f32], out: &mut [f32]);
```

The container:
- starts with a magic string and a format version; a reader rejects versions it does not know;
- is a sequence of records, each with its type, its length and a checksum of its payload (CRC-32 written in the crate, or another check the ADR names; no new dependency without the owner);
- aligns every array so that the reader can view it as `&[f32]` or `&[f64]` with bytemuck, without copying;
- holds several operations and mesh epochs (a mesh and the states written on it); version 1 of FormSim writes one operation and one epoch per file;
- holds f32 arrays (results) and f64 arrays (`.fsstate`);
- contains no timestamp, no path and nothing else that differs between two runs of the same model, so the same run gives the same bytes;
- has no compression in version 0, so that every array is a slice into the map (AC #1);
- states its rule for changes in ADR-0010: which changes of the content a version-0 reader survives (for example a new record type that it skips) and which need a new format version. The forming content is part of the contract, so a later task that changes it carries the `contract` label.

The M1 forming content, defined in `docs/formats/results.md` (explicit.md#output):
- **Mesh:** the node coordinates at t = 0, the elements (four node IDs each), the initial thickness t0, the number of integration points, and each tool's name and triangle mesh in the tool's own frame (f32 vertices, u32 triangles), which FS-106 writes and FS-113 shows.
- **States:** the time, the node coordinates, the element thickness, the in-plane stress (σ11, σ22, σ12) and ε̄p at every integration point, the transverse shear stresses (σ23, σ31) per element, and each tool's position.
- **Histories:** the time, the time step, Ekin, Eint, Ehg, Ec, Wtool, Wext and the balance error (explicit.md#energies), and each tool's force and stroke.

**Pitfalls:**
- A record is complete only when all its bytes and its checksum are on disk: the reader checks the length and the checksum before it hands out a view, and stops at the first record that fails either.
- memmap2's `Mmap::map` is unsafe because another process may change the file; the writer never rewrites written bytes (append only), and the `unsafe` block says so in a `// SAFETY:` comment.
- The writer thread must not swallow I/O errors: keep the first error and return it from the next call and from `finish()`. Dropping a writer without `finish()` writes the queued records and joins the thread, as `finish()` does, logs an error through `tracing` instead of returning it, and never panics: a run that stops early keeps its states (R-EXP-03).
- A bounded queue (for example `std::sync::mpsc::sync_channel`) makes the time loop wait only when the disk falls behind; an unbounded one hides that and grows memory.
- f32 has 24 bits of mantissa: store results as f32 only after the solver's f64 work, never feed them back into the solver.
- Byte order: little-endian, stated in the format reference.

**Out of scope:** the `BlankState` content of `.fsstate` (FS-244); the derived variables of FS-402 (strains at the surfaces, major and minor strain); exporters (FS-407); the forming limit zones (FS-405).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A file with a mesh, 5 states and 100 history rows, filled with values from SplitMix64 (seed 1), reads back bit for bit, f32 and f64 arrays alike, and every array the reader returns is a slice into the memory map
- [x] #2 Truncation (R-EXP-03): the round-trip file cut at every byte offset from 0 to its full length never panics; a cut inside the header gives an error that says the file is incomplete, and every later cut opens, gives exactly the complete records and reports the remaining bytes as ignored
- [x] #3 A flipped bit in the payload of state 3 makes the reader stop before state 3 and report the ignored bytes; states 0 to 2 still read bit for bit
- [x] #4 A file with a wrong magic string or an unknown format version is rejected with an error that names what was found and what is supported
- [x] #5 Writing the same records twice gives byte-identical files, and the file contains no timestamp or path
- [x] #6 Every array starts at an offset aligned for its type (4 bytes for f32, 8 for f64, or more as the ADR states), checked over every array of the round-trip file
- [x] #7 The writer's errors reach the caller: with a destination that fails after N bytes (a test sink), the error comes back from a later write or from finish(), never as a panic and never dropped; with a sink that blocks, the producer blocks once the queue holds its capacity; a writer dropped without finish() still writes every queued record, and the file reads back complete
- [x] #8 The M1 forming content of docs/formats/results.md (mesh, states, histories) is written and read back field by field, for a mesh of 3 elements with 7 integration points and 2 tools, each tool with its name and a triangle mesh; state(n_states) returns None
- [x] #9 thinning and thickness_strain give 0.2 and ln 0.8 = -0.2231435513 for t0 = 2.5, t = 2.0 (both exact in f32), within 3e-8 absolute, two f32 ulps at these values, because the result is stored as f32; element_areas gives the rectangle (0,0,0), (3,0,0), (3,2,0), (0,2,0) the area 6 exactly; nodal_mean on two elements with areas 1 and 3 and values 0.125 and 0.375 gives the shared nodes 0.3125 exactly and the other nodes their element's value
- [x] #10 ADR-0010 (Needs owner: yes) records the layout, the checksum and the options weighed (for example a custom container, a zip of npy arrays, HDF5); docs/formats/results.md specifies the layout byte by byte, enough to write a reader in another language
- [x] #11 cargo xtask check passes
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
2026-12-15 · Opus 5.5 (orchestrator) · Claimed. Branch: task/FS-102-results-container. Agent: implementer-a.

2026-12-15 · Opus 5.5 (orchestrator) · The five-hour usage limit stopped the first implementer-a before it wrote anything, and its empty worktree was removed. Branch freed; a new implementer-a started on task/FS-102-results-container.

2026-12-22 · Opus 5.5 (implementer-a) · The `.fsres`/`.fsstate` container v0 in `formsim-results`: `container.rs` (header, checksummed records of aligned arrays, `Container` and `RecordView`), `crc.rs` (CRC-32), `content.rs` (the M1 records and the writer's checks), `writer.rs` (`ResultsWriter`), `reader.rs` (`Results` and its views), `derived.rs`; ADR-0010 and `docs/formats/results.md` · All 11 acceptance criteria met, 42 tests pass, cargo xtask check green; the truncation test takes about 4 s and the writer tests about 5 s in debug. The API differs from the task's sketch in two places: `Results::mesh()` returns `Option<MeshView>`, because a file cut before its MESH record has no mesh; and the writer has `write_operation`, `write_mesh` and `write_record` besides `write_state` and `write_history`. `Results::from_file` maps a file that is open already; the truncation test uses it because reopening a file just changed costs about 10 ms on Windows (an on-access scan), which made the test take 135 s · Follow-up: FS-106 writes an OPERATION with the tools, a MESH, then STATE and HISTORY records, with integration points from the bottom (ζ = −1) to the top, and hands the writer owned copies; FS-111 maps every `ResultsError` variant (including `Map`) to a message ID and calls `finish()` at the end of a run (a run that drops the writer instead leaves a file that reads as not finished); FS-113 shows its note when `Results::end()` is not `FileEnd::Closed`; FS-244 writes its blank-state records with `ResultsWriter::write_record` (tags from 6, registered in `docs/formats/results.md`) and reads them through `Container`. Possible later tasks: an fsync on `finish()` for durability after a power failure, and compressed records in a later format version · Open questions for the owner, from ADR-0010's Decision: (1) only `finish()` writes the END record, not a drop; (2) a record that breaks the content rules ends the readable part instead of being skipped; (3) times are f64 in an otherwise f32 file · `cargo test -p formsim-results`; `cargo xtask check -q`

2026-12-22 · Opus 5.5 (orchestrator) · Paused. #18's round 1 verdict requested changes at aeb877f: one Must fix (element_areas is tested only on parallelograms; add a trapezoid of area 7 and a triangle stored as [0,1,2,2] of area 3) and 11 Should fix points, mostly the contract text of docs/formats/results.md (every rule that stops the reader, the order of the checks, a damaged length reads as cut) and in the code one sync_all in finish(). The fix round has not started. For the owner with ADR-0010: the implementer's three questions (END only from finish(); a record that breaks the content rules ends the readable part; f64 times), which the reviewer agrees with, and a fourth: a damaged length field reads as cut, which the reviewer recommends documenting. Follow-ups to file at the merge: f64 times in ARCHITECTURE.md:224 once approved; decide #[non_exhaustive] for the four error enums before FS-111 maps them; the MESH record needs the integration rule once Lobatto comes (FS-211); a re-scan from the last good record for a live view; write the header in create(); FS-108 and FS-111 call finish() or drop the writer before exiting; FS-106 writes integration points from the bottom (ζ = −1) up; FS-244 registers its tags in results.md; compressed records in a later format version.

2026-12-23 · Opus 5.5 (orchestrator) · New session: the paused agents are gone. Branch freed; a new implementer-a continues on task/FS-102-results-container with round 1's fix round.

2026-12-23 · Opus 5.5 (orchestrator) · Round 1's fix round (dcad7af..05c5522) and round 2's (4657a44..60c04b0, with ResultsError::Sync) are pushed; 57 tests, CI green. Round 2 approved 05c5522 and round 3 approved 60c04b0, with one Should fix (the doc of Open at container.rs:463), which the implementer fixes. Waiting for the owner's approval of ADR-0010 before the merge.

2026-12-23 · Opus 5.5 (orchestrator) · The owner approved ADR-0010 as written: the container format, the sync after END with ResultsError::Sync, and the four points (END only from finish(); a record that breaks the content rules ends the readable part; f64 times; a damaged length that reaches past the end reads as cut). Next: the implementer's doc fix of Open, the orchestrator sets ADR-0010 Accepted on the branch, a scoped re-review, then the merge.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Merged as ad9c8d4 (#18), after four review rounds; the owner accepted ADR-0010. The .fsres/.fsstate container v0: checksummed, aligned, memory-mapped records, a writer thread with finish() and one sync, and a reader that reports Closed, Cut or Damaged. Follow-ups: FS-261, notes on FS-106, FS-108, FS-111, FS-113, FS-211 and FS-244.
<!-- SECTION:FINAL_SUMMARY:END -->
