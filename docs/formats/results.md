# Results and blank-state files: the container, version 0

This document specifies, byte by byte, the files that FormSim writes for results (`.fsres`)
and blank states (`.fsstate`): the container that both share, and the results content of
version 1 of FormSim (M1's forming results). It is enough to write a reader in another
language; the last section has one in Python. [ADR-0010](../decisions/0010-results-container-v0.md)
records the decision and the options weighed. The blank-state content of `.fsstate` files
comes with FS-244.

The container and the results content are contracts (ARCHITECTURE.md, "Contracts"): a change
to anything in this document goes through a task with the `contract` label, and the section
"Changes" says which changes need a new format version.

## Conventions

- **Byte order:** little-endian, for every integer and floating-point value.
- **Types:** `u8`, `u32`, `u64`, `i32`, `i64` are unsigned and signed integers of 8 to 64
  bits; `f32` and `f64` are IEEE 754 binary32 and binary64.
- **Offsets** count bytes from the start of the file, unless a table says otherwise.
- **Append only:** FormSim creates a new file (it never overwrites one), appends each record
  once, and never changes a byte it has written.
- **No run-specific bytes:** a file holds no timestamp, path, user or host name, and its
  padding is zeros, so the same records always give the same bytes (R-EXP-02).

## The file header

A file starts with a 24-byte header.

| Offset | Size | Type | Field |
|---|---|---|---|
| 0 | 12 | bytes | The magic string `89 46 4F 52 4D 53 49 4D 0D 0A 1A 0A`: a byte above 127, `FORMSIM`, CR LF, Ctrl-Z, LF |
| 12 | 4 | u32 | The format version: 0 |
| 16 | 4 | u32 | The content kind: 1 for results (`.fsres`), 2 for a blank state (`.fsstate`) |
| 20 | 4 | | Reserved: written as zeros, ignored by readers |

As in PNG, the magic string shows a file that a transfer has treated as text: the high byte
does not survive a 7-bit channel, and the CR LF and LF change under line-ending conversion.

A reader checks the header in this order:

1. If the file's first bytes (up to 12) are not the start of the magic string, the file is
   not a FormSim file.
2. If the file is shorter than 24 bytes, it is incomplete: the run that wrote it stopped
   before it finished the header.
3. If the format version is not one the reader knows, it rejects the file, and names the
   version found and the versions it reads.
4. A reader of one content kind rejects files of other kinds; it does not try to read them.

## Records

From offset 24, the file is a sequence of records, without gaps. Each record starts at a
multiple of 8.

| Offset in the record | Size | Type | Field |
|---|---|---|---|
| 0 | 4 | u32 | The CRC-32 of the record's bytes from offset 4 to its end: the tag, the payload length and the payload |
| 4 | 4 | u32 | The tag: the record type |
| 8 | 8 | u64 | L, the payload length, a multiple of 8 |
| 16 | L | | The payload |

**The checksum** is the CRC-32 of zlib, PNG and Ethernet (CRC-32/ISO-HDLC): the polynomial
0x04C11DB7 in its reflected form 0xEDB88320, the initial value 0xFFFFFFFF, and a final XOR with
0xFFFFFFFF. Its check value, the CRC of the nine ASCII bytes `123456789`, is 0xCBF43926.
Python's `zlib.crc32`, Java's `java.util.zip.CRC32` and .NET's `System.IO.Hashing.Crc32`
compute it.

### The payload

The payload is an array directory and the arrays.

| Offset in the payload | Size | Type | Field |
|---|---|---|---|
| 0 | 8 | u64 | n, the number of arrays |
| 8 + 16i | 4 | u32 | The element type code of array i (table below) |
| 12 + 16i | 4 | u32 | The columns of array i: values per row, at least 1 |
| 16 + 16i | 8 | u64 | The rows of array i |
| 8 + 16n | | | The arrays, in order |

- Array i starts at the first multiple of 8 at or after the end of array i − 1 (of the
  directory, for array 0), counted from the start of the payload. Its length is
  rows × columns × the element size, and its values are in row-major order.
- The bytes between arrays, and after the last array, are zeros.
- L is the first multiple of 8 at or after the end of the last array (8 + 16n for a record
  without arrays).

The payload starts 16 bytes after its record, and records start at multiples of 8, so every
array starts at a multiple of 8 from the start of the file. A reader that maps the file into
memory (where the map starts at a page boundary) can view each array in place as a slice of
its element type, without copying.

| Code | Element type | Size in bytes |
|---|---|---|
| 1 | u8 | 1 |
| 2 | u32 | 4 |
| 3 | u64 | 8 |
| 4 | i32 | 4 |
| 5 | i64 | 8 |
| 6 | f32 | 4 |
| 7 | f64 | 8 |

### Tags

| Tag | Record | Defined in |
|---|---|---|
| 0 | Reserved; never written | |
| 1 | END: the writer closed the file | this section |
| 2 | OPERATION | "Results content" |
| 3 | MESH | "Results content" |
| 4 | STATE | "Results content" |
| 5 | HISTORY | "Results content" |
| 6 and above | Free: a new record type takes the next free tag, and is added to this table | |

**The END record** has no arrays: its payload is n = 0 and L = 8. FormSim writes it when its
writer finishes normally, and nothing after it. A file without an END record was not
finished: the run crashed, was killed or stopped early, or it still runs.

### Reading the records

A reader reads the records in order from offset 24. It checks each record in this order, and
the first check that fails ends the reading:

1. At least 16 bytes remain, for the record header. Otherwise the record is **cut short**.
2. L is a multiple of 8. Otherwise the record is **damaged**.
3. The file holds all 16 + L bytes of the record. Otherwise the record is **cut short**.
4. The checksum matches. Otherwise the record is **damaged**.
5. The directory fits the payload: its 8 + 16n bytes fit in L, every element type code is in
   the table above, every array has at least 1 column and ends within the payload, and L is
   the first multiple of 8 at or after the end of the last array. Otherwise the record is
   **damaged**.
6. If the tag is END, the file is **closed**, and the reading ends after this record.

The records before the one at which the reader stopped are complete and valid, and the reader
uses them; the END record of a closed file is not one of them. The reader reports as ignored
the bytes from the first byte of the record at which it stopped to the end of the file, or, for
a closed file, the bytes after the END record.

- **Closed:** the writer finished the file. FormSim writes nothing after the END record, so a
  closed file with ignored bytes was changed after FormSim closed it.
- **Cut short:** the file is cut, as a crash or a run that still writes leaves it.
- **Damaged:** the file is damaged from the record at which the reader stopped.

A record is complete only when all its bytes are in the file, and the checksum covers every one
of them, so a record that the writer was still writing reads as cut short or as damaged, never
as valid. The checksum can be checked only once L is trusted, so a record whose L was damaged
so that it reaches past the end of the file reads as cut short, not as damaged: check 3 comes
before check 4. The records read are the same either way; only the reported end differs.

A reader skips records whose tag it does not know.

## Results content (content kind 1)

### Record order

A results file holds one or more operations (ADR-0004), each with one or more mesh epochs (a
mesh and the states written on it; adaptive refinement starts a new epoch). Version 1 of
FormSim writes one operation and one epoch per file.

- **OPERATION** starts an operation: its kind and its tools.
- **MESH** starts a mesh epoch in the current operation. It needs an OPERATION before it.
- **STATE** is a state of the current mesh epoch. It needs a MESH after the current
  OPERATION.
- **HISTORY** holds rows of the current operation's histories. It needs an OPERATION before
  it.

Records of other tags may appear anywhere, and a results reader skips them. A known record
may have more arrays than the tables list; readers ignore them.

A known record that breaks any of these rules ends the readable part of the file, as a damaged
record does:

- **Order:** the record order above.
- **Arrays:** every array that the tables below list is there, with the element type, the
  columns and the rows of its table.
- **Values:**
  - NIP is at least 1;
  - every node index of an element is less than N;
  - every vertex index of tool k's triangles is less than tool k's number of vertices;
  - every offsets array starts at 0, never falls, and ends at the number of rows of the array
    it indexes;
  - every tool's name is valid UTF-8.

The reader stops at such a record rather than skip it, because the records after it may depend
on it: a state after a skipped MESH would be read on the mesh before. FormSim's writer checks
the same rules before it writes a record, so only a faulty writer makes such a file.

The tables use N for the number of nodes, E for the number of elements and NIP for the number
of integration points through the thickness, from the current MESH; T for the number of tools
of the current OPERATION; and R for the number of rows of a HISTORY record.

### Units and frames

Units are mm, tonne, s, N and MPa (ADR-0005), so energies are in N·mm (mJ). Coordinates and
forces are in the global frame, except the tools' vertices in OPERATION, which are in each
tool's own frame: a state's tool positions move them into the global frame. Stresses are in
the material frame, which in M1 is the element frame. Results are f32, stored after the
solver's f64 work; times are f64, as the solver keeps them, because the time axis of a long run
needs resolution finer than a time step.

### OPERATION (tag 2)

| Array | Name | Type | Columns | Rows | Content |
|---|---|---|---|---|---|
| 0 | kind | u32 | 1 | 1 | What the operation does: 1 forming, 2 springback |
| 1 | name bytes | u8 | 1 | any | The tools' names in UTF-8, one after the other |
| 2 | name offsets | u32 | 1 | T + 1 | Tool k's name is bytes [o_k, o_k+1) of array 1 |
| 3 | vertices | f32 | 3 | any | Every tool's vertices (x, y, z) in mm, each in its tool's own frame |
| 4 | vertex offsets | u32 | 1 | T + 1 | Tool k's vertices are rows [o_k, o_k+1) of array 3 |
| 5 | triangles | u32 | 3 | any | Every tool's triangles, as indices into the tool's own vertices, counted from 0 |
| 6 | triangle offsets | u32 | 1 | T + 1 | Tool k's triangles are rows [o_k, o_k+1) of array 5 |

Each offsets array starts at 0, never decreases, and ends at the number of rows of the array
it indexes. Every vertex index of tool k's triangles is less than tool k's number of vertices.
The tools are numbered in this order in the states and histories. A reader keeps a kind it
does not know as its code.

### MESH (tag 3)

| Array | Name | Type | Columns | Rows | Content |
|---|---|---|---|---|---|
| 0 | integration points | u32 | 1 | 1 | NIP, at least 1 |
| 1 | node coordinates | f32 | 3 | N | The nodes' reference coordinates in mm; in M1, at t = 0 |
| 2 | elements | u32 | 4 | E | Four node indices each, counted from 0, counterclockwise about the shell normal (ADR-0005); every index is less than N |
| 3 | initial thickness | f32 | 1 | E | Each element's initial thickness t0 in mm |

### STATE (tag 4)

| Array | Name | Type | Columns | Rows | Content |
|---|---|---|---|---|---|
| 0 | time | f64 | 1 | 1 | The time in s |
| 1 | node coordinates | f32 | 3 | N | The nodes' coordinates in mm |
| 2 | thickness | f32 | 1 | E | Each element's thickness t in mm |
| 3 | in-plane stress | f32 | 3 | E × NIP | (σ11, σ22, σ12) in MPa at every integration point |
| 4 | plastic strain | f32 | 1 | E × NIP | The equivalent plastic strain ε̄p at every integration point |
| 5 | transverse shear | f32 | 2 | E | (σ23, σ31) in MPa per element |
| 6 | tool positions | f32 | 3 | T | Each tool's translation in mm from its own frame into the global frame |

The integration-point arrays are element-major: point k of element e is row e × NIP + k. The
points of an element are in ascending ζ, the thickness coordinate that is −1 at the bottom of
the shell and +1 at its top (ADR-0005). In M1 they are the Gauss–Legendre points of
`docs/theory/shell.md`, "Through-thickness integration", which lie strictly inside (−1, 1):
the first and the last point are not on the surfaces.

### HISTORY (tag 5)

| Array | Name | Type | Columns | Rows | Content |
|---|---|---|---|---|---|
| 0 | time | f64 | 1 | R | The time in s |
| 1 | time step | f32 | 1 | R | The time step Δt in s that ends at the row's time; at t = 0, the first step |
| 2 | kinetic energy | f32 | 1 | R | Ekin in N·mm |
| 3 | internal energy | f32 | 1 | R | Eint in N·mm |
| 4 | hourglass energy | f32 | 1 | R | Ehg in N·mm |
| 5 | contact energy | f32 | 1 | R | Ec in N·mm |
| 6 | tool work | f32 | 1 | R | Wtool in N·mm |
| 7 | external work | f32 | 1 | R | Wext in N·mm |
| 8 | balance error | f32 | 1 | R | The relative energy balance error |
| 9 | tool forces | f32 | 3 | R × T | The total force FT in N that each tool exerts on the blank |
| 10 | tool strokes | f32 | 1 | R × T | Each tool's stroke s(t) in mm |

The energies and the balance error are those of `docs/theory/explicit.md#energies`. In the tool
columns, tool j of row r is row r × T + j. A run writes its history rows in as many HISTORY
records as it likes; the rows of an operation are the rows of its HISTORY records in file
order.

## Blank-state content (content kind 2)

FS-244 defines the records of `.fsstate` files: a lossless blank state in f64 (ADR-0004,
ADR-0005). They use the container above unchanged, with tags registered in the table of tags.

## Changes

What a reader of format version 0 survives, and what needs a new format version:

- **No new version needed:**
  - a new record type, with a new tag: readers skip tags they do not know;
  - new arrays appended after the known arrays of a known record: readers ignore them;
  - a new operation kind code: readers keep codes they do not know;
  - a new content kind, with a new code: readers of other kinds reject its files by kind.
- **A new format version:**
  - any change to the file header, the record header, the directory, the alignment, the
    padding or the checksum;
  - a new element type code: a version-0 reader could not step over an array whose element
    size it does not know;
  - any change to the meaning, the order, the element type or the columns of an existing
    array, or to the rules of "Record order".

Every change to the results content is a contract change, the compatible ones included: the
task that makes it carries the `contract` label and updates this document.

## Example

The smallest closed results file is 48 bytes: the header of a results file and the END
record, whose CRC-32 is 0x19A13F84.

```text
offset  bytes
     0  89 46 4F 52 4D 53 49 4D   magic string
     8  0D 0A 1A 0A 00 00 00 00   magic string; format version 0
    16  01 00 00 00 00 00 00 00   content kind 1 (results); reserved
    24  84 3F A1 19 01 00 00 00   END record: CRC-32; tag 1
    32  08 00 00 00 00 00 00 00   payload length 8
    40  00 00 00 00 00 00 00 00   payload: 0 arrays
```

A minimal reader in Python, with the standard library only. It lists the complete, valid
records of a file, each with its arrays as (element type code, columns, rows, offset in the
file, bytes); a production reader also checks the directory as "Reading the records" says, and
the rules of "Record order".

```python
import struct
import zlib

MAGIC = b"\x89FORMSIM\r\n\x1a\n"
SIZE = {1: 1, 2: 4, 3: 8, 4: 4, 5: 8, 6: 4, 7: 8}  # element type code: bytes per value


def read(path):
    """The content kind and the complete, valid records of a container file, version 0."""
    data = open(path, "rb").read()
    if len(data) < 24 or data[:12] != MAGIC:
        raise ValueError("not a complete FormSim file")
    version, kind = struct.unpack_from("<II", data, 12)
    if version != 0:
        raise ValueError(f"format version {version}; this reader reads version 0")
    offset, records = 24, []
    while offset + 16 <= len(data):
        crc, tag, length = struct.unpack_from("<IIQ", data, offset)
        end = offset + 16 + length
        if length % 8 or end > len(data) or zlib.crc32(data[offset + 4 : end]) != crc:
            break  # cut short or damaged: the records before it are complete
        if tag == 1:
            break  # END: the writer closed the file
        payload = offset + 16
        (count,) = struct.unpack_from("<Q", data, payload)
        position, arrays = 8 + 16 * count, []
        for i in range(count):
            code, columns, rows = struct.unpack_from("<IIQ", data, payload + 8 + 16 * i)
            position = (position + 7) // 8 * 8  # each array starts at a multiple of 8
            size = rows * columns * SIZE[code]
            start = payload + position
            arrays.append((code, columns, rows, start, data[start : start + size]))
            position += size
        records.append((tag, arrays))
        offset = end
    return kind, records
```

The bytes in the list are copies. NumPy views an array in place, without a copy, in a map of
the file, from the array's offset:

```python
import mmap
import numpy

with open(path, "rb") as file:
    mm = mmap.mmap(file.fileno(), 0, access=mmap.ACCESS_READ)
# An f32 array (code 6) of `rows` rows and `columns` columns, at `offset` in the file:
values = numpy.frombuffer(mm, dtype="<f4", count=rows * columns, offset=offset)
values = values.reshape(rows, columns)
```
