//! What the acceptance tests share: temporary files, the records of the round-trip file
//! (SplitMix64, seed 1), an implementation of the format reference `docs/formats/results.md`
//! that is independent of the crate's (to build expected files and to find records and arrays
//! in written ones), sinks for the writer, and comparisons.

#![allow(dead_code, reason = "each test file uses a part of the helpers")]

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process;
use std::sync::{Arc, Condvar, Mutex, OnceLock, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use formsim_core::testing::SplitMix64;
use formsim_results::{
    Header, HistoryChunk, HistoryRecord, MeshRecord, MeshView, OperationKind, OperationRecord,
    ResultsWriter, StateRecord, StateView, ToolMesh, WriteSummary,
};

// ------------------------------------------------------------------------------------------
// Temporary files

/// This test process's temporary folder for results files. Every process has its own, so that
/// test runs side by side in one worktree do not remove each other's files; what earlier runs
/// left behind is removed once it is a day old. The folder's name holds the process ID and the
/// time of the first call, in ns: Windows reuses process IDs soon, and a new process must not
/// take the folder of an old one, which another run may be removing.
pub fn temp_dir() -> PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("formsim-results");
        remove_old_entries(&root);
        let start = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |time| time.as_nanos());
        let dir = root.join(format!("process-{}-{start}", process::id()));
        fs::create_dir_all(&dir).expect("the temporary folder can be created");
        dir
    })
    .clone()
}

/// Removes the files and folders in `root` that have not changed for a day. One that cannot be
/// removed (because a run still uses it) stays until a later run.
fn remove_old_entries(root: &Path) {
    const DAY: Duration = Duration::from_secs(24 * 60 * 60);
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        let old = metadata
            .modified()
            .ok()
            .and_then(|modified| modified.elapsed().ok())
            .is_some_and(|age| age > DAY);
        if old {
            let path = entry.path();
            let removed = if metadata.is_dir() {
                fs::remove_dir_all(&path)
            } else {
                fs::remove_file(&path)
            };
            // A failure leaves the entry for a later run, which tries again.
            drop(removed);
        }
    }
}

/// A path in the temporary folder with no file at it. Each test uses its own names.
pub fn fresh_path(name: &str) -> PathBuf {
    let path = temp_dir().join(name);
    match fs::remove_file(&path) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => panic!("cannot remove {}: {error}", path.display()),
    }
    path
}

/// Writes `bytes` to a fresh file called `name` and returns its path.
pub fn file_with(name: &str, bytes: &[u8]) -> PathBuf {
    let path = fresh_path(name);
    fs::write(&path, bytes).expect("the test file can be written");
    path
}

// ------------------------------------------------------------------------------------------
// The round-trip file: a mesh, 5 states and 100 history rows, from SplitMix64 with seed 1

/// The number of integration points through the thickness.
pub const NIP: usize = 7;
/// Three quads in a strip, counterclockwise about +Z: nodes 0 to 3 along the bottom edge, 4
/// to 7 along the top.
pub const ELEMENTS: [[u32; 4]; 3] = [[0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6]];
/// The number of nodes of [`ELEMENTS`].
pub const N_NODES: usize = 8;
/// The number of tools.
pub const N_TOOLS: usize = 2;
/// The rows of the five history records: 100 in all, in chunks of different sizes.
pub const HISTORY_CHUNKS: [usize; 5] = [1, 9, 20, 30, 40];

/// The records of the round-trip file. The writer writes the operation, the mesh, and then
/// state k followed by history record k, for k = 0 to 4.
#[derive(Clone, Debug)]
pub struct Sample {
    pub operation: OperationRecord,
    pub mesh: MeshRecord,
    pub states: Vec<StateRecord>,
    pub history: Vec<HistoryRecord>,
}

/// Random bit patterns: every f32 and f64 is a random pattern of bits, so that NaNs with
/// payloads, infinities, subnormals and −0 must come back bit for bit too.
struct Bits(SplitMix64);

impl Bits {
    fn f32(&mut self) -> f32 {
        f32::from_bits((self.0.next_u64() >> 32) as u32)
    }

    fn f64(&mut self) -> f64 {
        f64::from_bits(self.0.next_u64())
    }

    fn below(&mut self, n: usize) -> u32 {
        u32::try_from(self.0.next_u64() % n as u64).expect("n is small")
    }

    fn f32s(&mut self, n: usize) -> Vec<f32> {
        (0..n).map(|_| self.f32()).collect()
    }

    fn f64s(&mut self, n: usize) -> Vec<f64> {
        (0..n).map(|_| self.f64()).collect()
    }

    fn rows<const N: usize>(&mut self, n: usize) -> Vec<[f32; N]> {
        (0..n)
            .map(|_| std::array::from_fn(|_| self.f32()))
            .collect()
    }

    fn tool(&mut self, name: &str, n_vertices: usize, n_triangles: usize) -> ToolMesh {
        ToolMesh {
            name: name.into(),
            vertices: self.rows(n_vertices),
            triangles: (0..n_triangles)
                .map(|_| std::array::from_fn(|_| self.below(n_vertices)))
                .collect(),
        }
    }
}

/// The records of the round-trip file, drawn from SplitMix64 with seed 1.
pub fn sample() -> Sample {
    let mut bits = Bits(SplitMix64::new(1));
    // Two tools of different sizes, so that a mix-up of their offsets shows; the second name
    // is not ASCII.
    let tools = vec![bits.tool("punch", 5, 4), bits.tool("die ø50", 4, 2)];
    let operation = OperationRecord {
        kind: OperationKind::FORMING,
        tools,
    };
    let mesh = MeshRecord {
        integration_points: NIP as u32,
        nodes: bits.rows(N_NODES),
        elements: ELEMENTS.to_vec(),
        initial_thickness: bits.f32s(ELEMENTS.len()),
    };
    let points = ELEMENTS.len() * NIP;
    let states = (0..5)
        .map(|_| StateRecord {
            time: bits.f64(),
            nodes: bits.rows(N_NODES),
            thickness: bits.f32s(ELEMENTS.len()),
            stress: bits.rows(points),
            plastic_strain: bits.f32s(points),
            transverse_shear: bits.rows(ELEMENTS.len()),
            tool_positions: bits.rows(N_TOOLS),
        })
        .collect();
    let history = HISTORY_CHUNKS
        .iter()
        .map(|&rows| HistoryRecord {
            time: bits.f64s(rows),
            time_step: bits.f32s(rows),
            kinetic_energy: bits.f32s(rows),
            internal_energy: bits.f32s(rows),
            hourglass_energy: bits.f32s(rows),
            contact_energy: bits.f32s(rows),
            tool_work: bits.f32s(rows),
            external_work: bits.f32s(rows),
            balance_error: bits.f32s(rows),
            tool_forces: bits.rows(rows * N_TOOLS),
            tool_strokes: bits.f32s(rows * N_TOOLS),
        })
        .collect();
    Sample {
        operation,
        mesh,
        states,
        history,
    }
}

/// Hands the sample's records to `writer` in the order of the round-trip file.
pub fn write_records(writer: &mut ResultsWriter, sample: &Sample) {
    writer
        .write_operation(sample.operation.clone())
        .expect("the operation is accepted");
    writer
        .write_mesh(sample.mesh.clone())
        .expect("the mesh is accepted");
    for (state, rows) in sample.states.iter().zip(&sample.history) {
        writer
            .write_state(state.clone())
            .expect("the state is accepted");
        writer
            .write_history(rows.clone())
            .expect("the history rows are accepted");
    }
}

/// Writes the round-trip file to `path`.
pub fn write_sample(path: &Path, sample: &Sample) -> WriteSummary {
    let mut writer = ResultsWriter::create(path, Header::RESULTS).expect("the writer starts");
    write_records(&mut writer, sample);
    writer.finish().expect("the writer finishes")
}

// ------------------------------------------------------------------------------------------
// The format reference, implemented again from docs/formats/results.md

/// The magic string, byte by byte from the format reference.
pub const MAGIC: [u8; 12] = [
    0x89, b'F', b'O', b'R', b'M', b'S', b'I', b'M', 0x0D, 0x0A, 0x1A, 0x0A,
];
pub const TAG_END: u32 = 1;
pub const TAG_OPERATION: u32 = 2;
pub const TAG_MESH: u32 = 3;
pub const TAG_STATE: u32 = 4;
pub const TAG_HISTORY: u32 = 5;
/// The content kind of results files.
pub const KIND_RESULTS: u32 = 1;
/// The element-type codes of the format reference.
pub const CODE_U8: u32 = 1;
pub const CODE_U32: u32 = 2;
pub const CODE_F32: u32 = 6;
pub const CODE_F64: u32 = 7;

/// An array to encode: its element type, its columns and its values in row-major order.
#[derive(Clone, Debug)]
pub enum Arr {
    U8(Vec<u8>),
    U32(u32, Vec<u32>),
    F32(u32, Vec<f32>),
    F64(u32, Vec<f64>),
}

impl Arr {
    fn code(&self) -> u32 {
        match self {
            Self::U8(_) => CODE_U8,
            Self::U32(..) => CODE_U32,
            Self::F32(..) => CODE_F32,
            Self::F64(..) => CODE_F64,
        }
    }

    fn columns(&self) -> u32 {
        match self {
            Self::U8(_) => 1,
            Self::U32(columns, _) | Self::F32(columns, _) | Self::F64(columns, _) => *columns,
        }
    }

    fn len(&self) -> usize {
        match self {
            Self::U8(values) => values.len(),
            Self::U32(_, values) => values.len(),
            Self::F32(_, values) => values.len(),
            Self::F64(_, values) => values.len(),
        }
    }

    fn le_bytes(&self) -> Vec<u8> {
        match self {
            Self::U8(values) => values.clone(),
            Self::U32(_, values) => values.iter().flat_map(|v| v.to_le_bytes()).collect(),
            Self::F32(_, values) => values.iter().flat_map(|v| v.to_le_bytes()).collect(),
            Self::F64(_, values) => values.iter().flat_map(|v| v.to_le_bytes()).collect(),
        }
    }
}

/// Rows of N values, flattened row by row.
pub fn flat<T: Copy, const N: usize>(rows: &[[T; N]]) -> Vec<T> {
    rows.iter().flatten().copied().collect()
}

/// CRC-32 bit by bit: reflected polynomial 0xEDB88320, initial value and final XOR
/// 0xFFFFFFFF.
pub fn crc32_bitwise(bytes: &[u8]) -> u32 {
    let mut crc = !0_u32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

fn pad8(bytes: &mut Vec<u8>) {
    while !bytes.len().is_multiple_of(8) {
        bytes.push(0);
    }
}

/// A record: the CRC-32 of the bytes after it, the tag, the payload length, and the payload,
/// which is the array count, a 16-byte directory entry per array, and the arrays, each padded
/// to a multiple of 8 bytes.
pub fn record_bytes(tag: u32, arrays: &[Arr]) -> Vec<u8> {
    let mut payload = (arrays.len() as u64).to_le_bytes().to_vec();
    for array in arrays {
        let rows = (array.len() / array.columns() as usize) as u64;
        payload.extend(array.code().to_le_bytes());
        payload.extend(array.columns().to_le_bytes());
        payload.extend(rows.to_le_bytes());
    }
    for array in arrays {
        pad8(&mut payload);
        payload.extend(array.le_bytes());
    }
    pad8(&mut payload);
    let mut covered = tag.to_le_bytes().to_vec();
    covered.extend((payload.len() as u64).to_le_bytes());
    covered.extend(payload);
    let mut record = crc32_bitwise(&covered).to_le_bytes().to_vec();
    record.extend(covered);
    record
}

/// A file: the 24-byte header (magic string, version 0, the content kind, 4 zero bytes), the
/// records, and, if `closed`, the END record.
pub fn file_bytes(kind: u32, records: &[Vec<u8>], closed: bool) -> Vec<u8> {
    let mut file = MAGIC.to_vec();
    file.extend(0_u32.to_le_bytes());
    file.extend(kind.to_le_bytes());
    file.extend([0_u8; 4]);
    for record in records {
        file.extend(record);
    }
    if closed {
        file.extend(record_bytes(TAG_END, &[]));
    }
    file
}

/// The OPERATION record's arrays: the kind, the names' bytes and offsets, the vertices and
/// their offsets, the triangles and their offsets.
pub fn operation_arrays(operation: &OperationRecord) -> Vec<Arr> {
    let tools = &operation.tools;
    let offsets = |lengths: Vec<usize>| {
        let mut offsets = vec![0_u32];
        for len in lengths {
            offsets.push(offsets.last().expect("starts with 0") + len as u32);
        }
        offsets
    };
    vec![
        Arr::U32(1, vec![operation.kind.0]),
        Arr::U8(tools.iter().flat_map(|t| t.name.bytes()).collect()),
        Arr::U32(1, offsets(tools.iter().map(|t| t.name.len()).collect())),
        Arr::F32(3, tools.iter().flat_map(|t| flat(&t.vertices)).collect()),
        Arr::U32(1, offsets(tools.iter().map(|t| t.vertices.len()).collect())),
        Arr::U32(3, tools.iter().flat_map(|t| flat(&t.triangles)).collect()),
        Arr::U32(
            1,
            offsets(tools.iter().map(|t| t.triangles.len()).collect()),
        ),
    ]
}

/// The MESH record's arrays: NIP, the nodes, the elements, the initial thickness.
pub fn mesh_arrays(mesh: &MeshRecord) -> Vec<Arr> {
    vec![
        Arr::U32(1, vec![mesh.integration_points]),
        Arr::F32(3, flat(&mesh.nodes)),
        Arr::U32(4, flat(&mesh.elements)),
        Arr::F32(1, mesh.initial_thickness.clone()),
    ]
}

/// The STATE record's arrays: the time, the nodes, the thickness, the in-plane stress, ε̄p,
/// the transverse shear, the tool positions.
pub fn state_arrays(state: &StateRecord) -> Vec<Arr> {
    vec![
        Arr::F64(1, vec![state.time]),
        Arr::F32(3, flat(&state.nodes)),
        Arr::F32(1, state.thickness.clone()),
        Arr::F32(3, flat(&state.stress)),
        Arr::F32(1, state.plastic_strain.clone()),
        Arr::F32(2, flat(&state.transverse_shear)),
        Arr::F32(3, flat(&state.tool_positions)),
    ]
}

/// The HISTORY record's arrays: the time, Δt, Ekin, Eint, Ehg, Ec, Wtool, Wext, the balance
/// error, the tool forces, the tool strokes.
pub fn history_arrays(rows: &HistoryRecord) -> Vec<Arr> {
    vec![
        Arr::F64(1, rows.time.clone()),
        Arr::F32(1, rows.time_step.clone()),
        Arr::F32(1, rows.kinetic_energy.clone()),
        Arr::F32(1, rows.internal_energy.clone()),
        Arr::F32(1, rows.hourglass_energy.clone()),
        Arr::F32(1, rows.contact_energy.clone()),
        Arr::F32(1, rows.tool_work.clone()),
        Arr::F32(1, rows.external_work.clone()),
        Arr::F32(1, rows.balance_error.clone()),
        Arr::F32(3, flat(&rows.tool_forces)),
        Arr::F32(1, rows.tool_strokes.clone()),
    ]
}

/// The records of the round-trip file, without the END record.
pub fn sample_records(sample: &Sample) -> Vec<Vec<u8>> {
    let mut records = vec![
        record_bytes(TAG_OPERATION, &operation_arrays(&sample.operation)),
        record_bytes(TAG_MESH, &mesh_arrays(&sample.mesh)),
    ];
    for (state, rows) in sample.states.iter().zip(&sample.history) {
        records.push(record_bytes(TAG_STATE, &state_arrays(state)));
        records.push(record_bytes(TAG_HISTORY, &history_arrays(rows)));
    }
    records
}

/// The bytes of the round-trip file, from the format reference alone.
pub fn reference_file(sample: &Sample) -> Vec<u8> {
    file_bytes(KIND_RESULTS, &sample_records(sample), true)
}

/// A record found by [`parse_file`].
#[derive(Clone, Debug)]
pub struct RawRecord {
    /// The record's first byte in the file.
    pub offset: usize,
    pub tag: u32,
    pub payload_len: usize,
    pub arrays: Vec<RawArray>,
}

impl RawRecord {
    /// The byte after the record.
    pub fn end(&self) -> usize {
        self.offset + 16 + self.payload_len
    }
}

/// An array found by [`parse_file`].
#[derive(Clone, Debug)]
pub struct RawArray {
    pub code: u32,
    pub columns: u32,
    pub rows: u64,
    /// The array's first byte in the file.
    pub offset: usize,
    /// Its length in bytes.
    pub len: usize,
}

fn le_u32(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().expect("4 bytes"))
}

fn le_u64(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(bytes[at..at + 8].try_into().expect("8 bytes"))
}

/// The records of a complete, valid file, the END record included, read by the format
/// reference: each record's checksum is checked, and each array's offset follows from the
/// rule that it starts at the first multiple of 8 after the previous one.
pub fn parse_file(bytes: &[u8]) -> Vec<RawRecord> {
    assert_eq!(bytes[..12], MAGIC, "the magic string");
    assert_eq!(le_u32(bytes, 12), 0, "format version 0");
    let mut records = Vec::new();
    let mut offset = 24;
    while offset < bytes.len() {
        let crc = le_u32(bytes, offset);
        let tag = le_u32(bytes, offset + 4);
        let payload_len = le_u64(bytes, offset + 8) as usize;
        assert_eq!(
            crc32_bitwise(&bytes[offset + 4..offset + 16 + payload_len]),
            crc,
            "the checksum of the record at {offset}"
        );
        let payload = offset + 16;
        let count = le_u64(bytes, payload) as usize;
        let mut position = 8 + 16 * count;
        let mut arrays = Vec::new();
        for index in 0..count {
            let at = payload + 8 + 16 * index;
            let code = le_u32(bytes, at);
            let columns = le_u32(bytes, at + 4);
            let rows = le_u64(bytes, at + 8);
            let size = match code {
                1 => 1,
                2 | 4 | 6 => 4,
                3 | 5 | 7 => 8,
                _ => panic!("unknown element type {code} in the record at {offset}"),
            };
            position = position.next_multiple_of(8);
            let len = rows as usize * columns as usize * size;
            arrays.push(RawArray {
                code,
                columns,
                rows,
                offset: payload + position,
                len,
            });
            position += len;
        }
        assert_eq!(
            position.next_multiple_of(8),
            payload_len,
            "the arrays fill the payload of the record at {offset}"
        );
        records.push(RawRecord {
            offset,
            tag,
            payload_len,
            arrays,
        });
        offset += 16 + payload_len;
        if tag == TAG_END {
            break;
        }
    }
    assert_eq!(offset, bytes.len(), "nothing after the END record");
    records
}

// ------------------------------------------------------------------------------------------
// Sinks for the writer

/// A byte buffer that the writer's thread fills and the test reads.
#[derive(Clone, Debug, Default)]
pub struct SharedBuffer(Arc<Mutex<Vec<u8>>>);

impl SharedBuffer {
    pub fn bytes(&self) -> Vec<u8> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl Write for SharedBuffer {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let mut bytes = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        bytes.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A destination that takes `limit` bytes and then fails every write, as a full disk does, or
/// with another kind of error.
#[derive(Clone, Debug)]
pub struct FailingSink {
    pub buffer: SharedBuffer,
    pub limit: usize,
    pub kind: io::ErrorKind,
}

/// The text of [`FailingSink`]'s error.
pub const SINK_FULL: &str = "the test sink is full";

impl FailingSink {
    /// A sink that is full after `limit` bytes.
    pub fn new(limit: usize) -> Self {
        Self::with_kind(limit, io::ErrorKind::StorageFull)
    }

    /// A sink that fails with an error of `kind` after `limit` bytes.
    pub fn with_kind(limit: usize, kind: io::ErrorKind) -> Self {
        Self {
            buffer: SharedBuffer::default(),
            limit,
            kind,
        }
    }
}

impl Write for FailingSink {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let mut bytes = self.buffer.0.lock().unwrap_or_else(PoisonError::into_inner);
        let room = self.limit - bytes.len();
        if room == 0 {
            return Err(io::Error::new(self.kind, SINK_FULL));
        }
        let taken = room.min(buf.len());
        bytes.extend_from_slice(&buf[..taken]);
        Ok(taken)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A destination that takes `limit` bytes, then fails twice, with the errors "failure 1" and
/// "failure 2", and from then on takes every byte again, as a disk on which someone frees
/// space. A writer that goes on after its first error writes bytes after the gap, or ends with
/// a later error than the first.
#[derive(Clone, Debug)]
pub struct RecoveringSink {
    pub buffer: SharedBuffer,
    pub limit: usize,
    failures: Arc<Mutex<usize>>,
}

impl RecoveringSink {
    pub fn new(limit: usize) -> Self {
        Self {
            buffer: SharedBuffer::default(),
            limit,
            failures: Arc::default(),
        }
    }

    /// The writes that failed so far.
    pub fn failures(&self) -> usize {
        *self.failures.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Write for RecoveringSink {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let mut bytes = self.buffer.0.lock().unwrap_or_else(PoisonError::into_inner);
        let room = self.limit.saturating_sub(bytes.len());
        if room == 0 {
            let mut failures = self.failures.lock().unwrap_or_else(PoisonError::into_inner);
            if *failures < 2 {
                *failures += 1;
                return Err(io::Error::new(
                    io::ErrorKind::StorageFull,
                    format!("failure {}", *failures),
                ));
            }
            bytes.extend_from_slice(buf);
            return Ok(buf.len());
        }
        let taken = room.min(buf.len());
        bytes.extend_from_slice(&buf[..taken]);
        Ok(taken)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// A gate that is closed until [`open`](Self::open).
#[derive(Clone, Debug, Default)]
pub struct Gate(Arc<(Mutex<bool>, Condvar)>);

impl Gate {
    pub fn open(&self) {
        let (open, changed) = &*self.0;
        *open.lock().unwrap_or_else(PoisonError::into_inner) = true;
        changed.notify_all();
    }

    fn wait(&self) {
        let (open, changed) = &*self.0;
        let mut is_open = open.lock().unwrap_or_else(PoisonError::into_inner);
        while !*is_open {
            is_open = changed
                .wait(is_open)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }
}

/// A destination whose every write waits until its gate opens, as a disk that has fallen
/// behind, and then goes to `inner`.
#[derive(Clone, Debug, Default)]
pub struct GateSink<W> {
    pub gate: Gate,
    pub inner: W,
}

impl<W: Write> Write for GateSink<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.gate.wait();
        self.inner.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

// ------------------------------------------------------------------------------------------
// Comparisons

/// Asserts that `slice` lies inside `map`: the reader handed out a view, not a copy.
pub fn assert_in_map<T>(map: &[u8], slice: &[T], what: &str) {
    let map = map.as_ptr_range();
    let slice = slice.as_ptr_range();
    let (start, end) = (slice.start.cast::<u8>(), slice.end.cast::<u8>());
    assert!(
        map.start <= start && end <= map.end,
        "{what} is not a slice of the memory map"
    );
}

pub fn bits(values: &[f32]) -> Vec<u32> {
    values.iter().map(|value| value.to_bits()).collect()
}

pub fn bits64(values: &[f64]) -> Vec<u64> {
    values.iter().map(|value| value.to_bits()).collect()
}

pub fn row_bits<const N: usize>(rows: &[[f32; N]]) -> Vec<[u32; N]> {
    rows.iter().map(|row| row.map(f32::to_bits)).collect()
}

/// Asserts that the mesh and its operation's tools hold the sample's values bit for bit, in
/// slices of the map.
pub fn assert_mesh(mesh: &MeshView<'_>, sample: &Sample, map: &[u8]) {
    let expected = &sample.mesh;
    assert_eq!(
        mesh.integration_points,
        expected.integration_points as usize
    );
    assert_eq!(
        row_bits(mesh.nodes),
        row_bits(&expected.nodes),
        "mesh nodes"
    );
    assert_eq!(mesh.elements, expected.elements.as_slice(), "elements");
    assert_eq!(
        bits(mesh.initial_thickness),
        bits(&expected.initial_thickness),
        "initial thickness"
    );
    assert_in_map(map, mesh.nodes, "the mesh's nodes");
    assert_in_map(map, mesh.elements, "the elements");
    assert_in_map(map, mesh.initial_thickness, "the initial thickness");
    let operation = &mesh.operation;
    assert_eq!(operation.kind, sample.operation.kind);
    assert_eq!(operation.n_tools(), sample.operation.tools.len());
    assert_eq!(operation.tools().len(), sample.operation.tools.len());
    for (k, (tool, expected)) in operation.tools().zip(&sample.operation.tools).enumerate() {
        assert_eq!(tool.name, expected.name, "tool {k}'s name");
        assert_eq!(
            row_bits(tool.vertices),
            row_bits(&expected.vertices),
            "tool {k}'s vertices"
        );
        assert_eq!(
            tool.triangles,
            expected.triangles.as_slice(),
            "tool {k}'s triangles"
        );
        assert_in_map(map, tool.name.as_bytes(), "a tool's name");
        assert_in_map(map, tool.vertices, "a tool's vertices");
        assert_in_map(map, tool.triangles, "a tool's triangles");
    }
}

/// Asserts that a state holds the expected values bit for bit, in slices of the map.
pub fn assert_state(state: &StateView<'_>, expected: &StateRecord, map: &[u8], what: &str) {
    assert_eq!(
        state.time.to_bits(),
        expected.time.to_bits(),
        "{what}: time"
    );
    assert_eq!(
        row_bits(state.nodes),
        row_bits(&expected.nodes),
        "{what}: nodes"
    );
    assert_eq!(
        bits(state.thickness),
        bits(&expected.thickness),
        "{what}: thickness"
    );
    assert_eq!(
        row_bits(state.stress),
        row_bits(&expected.stress),
        "{what}: stress"
    );
    assert_eq!(
        bits(state.plastic_strain),
        bits(&expected.plastic_strain),
        "{what}: plastic strain"
    );
    assert_eq!(
        row_bits(state.transverse_shear),
        row_bits(&expected.transverse_shear),
        "{what}: transverse shear"
    );
    assert_eq!(
        row_bits(state.tool_positions),
        row_bits(&expected.tool_positions),
        "{what}: tool positions"
    );
    assert_in_map(map, state.nodes, "a state's nodes");
    assert_in_map(map, state.thickness, "a state's thickness");
    assert_in_map(map, state.stress, "a state's stress");
    assert_in_map(map, state.plastic_strain, "a state's plastic strain");
    assert_in_map(map, state.transverse_shear, "a state's transverse shear");
    assert_in_map(map, state.tool_positions, "a state's tool positions");
}

/// Asserts that a history chunk holds the expected rows bit for bit, in slices of the map.
pub fn assert_history(chunk: &HistoryChunk<'_>, expected: &HistoryRecord, map: &[u8], what: &str) {
    assert_eq!(bits64(chunk.time), bits64(&expected.time), "{what}: time");
    let columns = [
        (chunk.time_step, &expected.time_step, "time step"),
        (
            chunk.kinetic_energy,
            &expected.kinetic_energy,
            "kinetic energy",
        ),
        (
            chunk.internal_energy,
            &expected.internal_energy,
            "internal energy",
        ),
        (
            chunk.hourglass_energy,
            &expected.hourglass_energy,
            "hourglass energy",
        ),
        (
            chunk.contact_energy,
            &expected.contact_energy,
            "contact energy",
        ),
        (chunk.tool_work, &expected.tool_work, "tool work"),
        (
            chunk.external_work,
            &expected.external_work,
            "external work",
        ),
        (
            chunk.balance_error,
            &expected.balance_error,
            "balance error",
        ),
        (chunk.tool_strokes, &expected.tool_strokes, "tool strokes"),
    ];
    for (found, expected, name) in columns {
        assert_eq!(bits(found), bits(expected), "{what}: {name}");
        assert_in_map(map, found, name);
    }
    assert_eq!(
        row_bits(chunk.tool_forces),
        row_bits(&expected.tool_forces),
        "{what}: tool forces"
    );
    assert_in_map(map, chunk.time, "the history's time");
    assert_in_map(map, chunk.tool_forces, "the tool forces");
}
