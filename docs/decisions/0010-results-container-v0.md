# ADR-0010: Results container v0

- Status: Accepted
- Date: 2026-12-22
- Needs owner: yes (contract)
- Tasks: FS-102

## Context

Results (`.fsres`) and blank states (`.fsstate`) are contracts (ARCHITECTURE.md, "Contracts";
ADR-0002, ADR-0004). FS-102 defines the container that both use and the results content of
M1; FS-244 adds the blank-state content in M2. The forces at play:

- **A crash must not cost the states written** (R-EXP-03): a file that a crash or a kill cut
  short reads up to its last complete record. FormSim writes results while the run goes on.
- **The same run writes the same bytes** (R-EXP-02), so a file holds nothing that differs
  between runs: no timestamp, no path.
- **Reading without copying:** the viewer animates states of tens of megabytes. ADR-0003
  chose memmap2 and bytemuck, so every array must be a slice of the memory map, aligned for
  its element type.
- **Precision** (ADR-0005): results are stored as f32 after the solver's f64 work; blank states
  are f64 and must round-trip bit for bit.
- **Several operations and mesh epochs** (ADR-0004), although version 1 writes one of each per
  file.
- **One writer thread with a bounded queue** (ARCHITECTURE.md, "Threads and determinism"): the
  time loop waits only when the disk falls behind.
- **No new dependency without the owner:** the task allows memmap2, bytemuck and tracing,
  which ADR-0003 names.

## Options

The container:

1. **A custom container of checksummed records:** a short header, then records, each with a
   checksum, a tag, a length and a payload of aligned arrays. Appending is the natural
   operation; a reader finds the last complete record by walking the lengths and checking the
   checksums; every array is a slice of the map. Costs: about 2 900 lines of documented Rust
   for the container, the M1 content, the writer and the reader, and a format of FormSim's
   own, which other programs can read only through a written specification.
2. **A zip of `.npy` arrays (NumPy's `.npz`):** NumPy reads it directly. But a zip's
   directory is at its end, so a file cut by a crash has none, and finding its members means
   scanning for local headers; every append rewrites the directory; stored members are aligned
   only with padding tricks in the extra field; and it needs a zip crate, a new dependency.
3. **HDF5 (or netCDF-4 on top of it):** the common format of scientific data, readable by
   h5py, ParaView and MATLAB. But it is a C library with Rust bindings, hard to build on
   Windows, a crash during a write can leave the whole file unreadable unless its
   single-writer, multiple-reader mode is used with care, and its datasets are read through the
   library, not viewed in a map.
4. **Others, weighed briefly:** SQLite with arrays as BLOBs (robust journaling, but a C
   dependency and no views without copying); Apache Arrow's IPC file format (aligned and
   mappable, but its footer is written at the end and arrow-rs is a large dependency, and its
   tables fit the histories better than nested meshes and tools); Zarr (a folder of chunk
   files, not one file).

The checksum:

1. **CRC-32 of zlib and PNG (CRC-32/ISO-HDLC), written in the crate:** about 60 lines with a
   table-driven loop (slicing by 8); every language has it in its standard library or close to
   it (Python's `zlib.crc32`, Java's `CRC32`); it detects every error burst of up to 32 bits.
2. **CRC-32C (Castagnoli):** better error detection for some patterns and a hardware
   instruction on x86, but fewer standard libraries have it (Python's does not).
3. **A fast hash such as xxHash64:** fast, but a dependency or more code, and not in other
   languages' standard libraries.
4. **No checksum:** a cut file still reads by its lengths, but a record torn by a crash of the
   operating system, or damaged later, would read as valid.

Compression: none in version 0, as the task requires, so that every array is a slice of the
map.

## Decision

A custom container (option 1) with CRC-32/ISO-HDLC (checksum option 1). The layout is in
[`docs/formats/results.md`](../formats/results.md), byte by byte; in short:

- **Byte order:** little-endian throughout.
- **File header,** 24 bytes: the magic string `89 46 4F 52 4D 53 49 4D 0D 0A 1A 0A`
  (`\x89FORMSIM\r\n\x1a\n`, built as PNG's is, so that a text-mode transfer shows), the
  format version (u32, 0), the content kind (u32: 1 results, 2 blank state) and 4 reserved
  zero bytes. A reader rejects a version it does not know and names the version found and the
  version it reads; a reader of one kind rejects the others.
- **Records,** each at a multiple of 8: the CRC-32 (u32) of everything after it in the record,
  the tag (u32), the payload length (u64, a multiple of 8), and the payload: the number of
  arrays (u64), a 16-byte directory entry per array (element type code u32, columns u32, rows
  u64), then the arrays, each starting at the next multiple of 8 and padded with zeros.
- **Alignment:** 8 bytes from the start of the file. A map starts at a page boundary, so
  every array is aligned for any element type (u8 to f64), and bytemuck views it in place.
- **Element types:** u8, u32, u64, i32, i64, f32 and f64.
- **The END record** (tag 1, no arrays) closes a file. `ResultsWriter::finish()` writes it; a
  writer dropped without `finish()` writes every record it was given but not the END record,
  so a reader can tell a finished run from one that crashed, was killed, failed or still runs.
  One case reads as cut without a crash: a record whose length field was damaged so that it
  reaches past the end of the file, because the checksum can be checked only once the length
  is trusted (point 4 below). FormSim writes nothing after the END record; bytes after it are
  not read, and are reported as ignored bytes of a closed file.
- **Reading:** the reader checks each record's length, checksum and array directory, in the
  order that the format reference gives, before it hands out a view, and stops at the first
  record that is cut short or fails a check, or after the END record. The records before it
  read as usual; the rest of the file is reported as ignored bytes. The results reader also
  checks the content rules (the record order; every known array's element type, columns and
  rows; NIP of at least 1, node and vertex indices within their meshes, offsets that start at
  0, never fall and end at their array's rows, and UTF-8 tool names), and a record that breaks
  them ends the readable part as a damaged record does, because only a faulty writer can
  produce it.
- **Writing:** append only. The writer creates a new file (never overwriting one), and its
  thread writes each record with one write and a flush, so a record leaves the process as soon
  as it is written. The queue holds 4 records by default. The thread keeps its first I/O error
  and stops; a later call returns that error, and so do the calls after it and `finish()`.
  The record whose write failed and the records still in the queue when the thread stopped
  are lost, although their calls returned Ok; the records written before stay readable. After
  the END record, `finish()` syncs the file to the disk, once per run (`File::sync_all`), so
  that an error that the operating system reports only then, such as a network drive that went
  away or a full quota, comes back from `finish()` instead of being lost when the file is
  closed. It comes back as its own error, `ResultsError::Sync`: every record and the END
  record were written, but the operating system could not confirm that the file reached the
  disk, so the message asks the user to open the file again once the drive is back. Records
  are not synced one by one: a crash of the process keeps every record written, while a power
  failure may lose the last records, which the checksum then shows.
- **Results content** (content kind 1), M1: OPERATION (tag 2: the operation's kind and its
  tools' names and triangle meshes in their own frames), MESH (tag 3: NIP, the reference node
  coordinates, the elements and t0), STATE (tag 4: the time, the node coordinates, the
  thickness, the in-plane stress and ε̄p at every integration point, the transverse shear per
  element, the tools' positions) and HISTORY (tag 5: the time, the time step, Ekin, Eint, Ehg,
  Ec, Wtool, Wext, the balance error, and each tool's force and stroke). The tools belong to
  the operation, so that a new mesh epoch does not repeat them; a state holds each tool's
  translation (tools only translate in version 1, ADR-0004). Times are f64, as the solver keeps
  them: at 50 ms, f32 times are 3.7 ns apart, about 4 % of a 0.1 µs time step, which would
  blur the histories' time axis. Everything else is f32 (ADR-0005).
- **Changes:** a version-0 reader survives a new record type with a new tag (it skips tags it
  does not know), new arrays appended to a known record (it ignores them), a new operation kind
  and a new content kind. A new format version is needed for any change to the header, the
  record framing, the directory, the alignment or the checksum, for a new element type, and
  for any change to the meaning, order, element type or columns of an existing array or to the
  content rules. Every change to the results content is a contract change, compatible or not:
  its task carries the `contract` label.

Points the owner may want to decide differently:

1. **END only from `finish()`:** dropping a writer could also write the END record, as zip and
   tar writers finish on drop. Leaving it out makes the END record mean "the run finished",
   which FS-113 needs for its note that a run did not finish.
2. **A record that breaks the content rules ends the readable part:** skipping it instead
   would read further, but could show states whose mesh is wrong.
3. **f64 times** in states and histories, against an all-f32 file.
4. **A damaged length field that reaches past the end of the file reads as cut, not as
   damaged:** the checksum covers the length, but it can be checked only once the length is
   trusted. A second CRC over the 16-byte record header would tell the two apart, but it
   changes the record framing, which only version 0 can still change without a new format
   version. This proposal keeps the framing: the records read are the same either way, and
   only the note differs.

## Consequences

- FS-106 writes through `ResultsWriter`: an OPERATION with the tools, a MESH, then STATE and
  HISTORY records. Integration points are in ascending ζ (−1 at the bottom of the shell, +1
  at its top). Its caller (FS-111) calls `finish()`.
- FS-111 maps each `ResultsError` variant to a message ID.
- FS-113 reads views without copying, and computes the derived variables of a state with the
  state's own mesh, `StateView::mesh`. It shows a note that the run did not finish when
  `Results::end()` is `FileEnd::Cut`, a note that the file is damaged when it is
  `FileEnd::Damaged` (the run may have finished, and a bit of its file flipped later), and a
  note that the file was changed after FormSim closed it when the end is `Closed` and
  `Results::ignored_bytes()` is not 0.
- FS-244 defines the blank-state records of `.fsstate` (content kind 2, f64 arrays) on the
  same container, through `ResultsWriter::write_record` and `Container`, with tags registered
  in the format reference.
- The format reference and the code must change together. The tests encode the reference
  independently of the crate and compare the writer's files with it byte for byte.
- Files are larger than compressed ones would be. A later format version may add compressed
  records (for example LZ4, a new dependency for the owner to approve); their arrays would
  then no longer be views of the map.

## Approval

Accepted by the owner on 2026-12-23, in FS-102's pull request (#18), after its third review:
the container, the results content, the sync after the END record with `ResultsError::Sync`,
and the four points of the Decision, as written.
