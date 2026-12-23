//! The container below results and blank states: the file header, records with a checksum,
//! and arrays aligned for viewing in place (ADR-0010; `docs/formats/results.md` gives the
//! layout byte by byte).
//!
//! A file is the [`HEADER_LEN`]-byte header followed by records. A record is a 16-byte record
//! header (its CRC-32, its tag and its payload length) and a payload: a directory of arrays,
//! then the arrays, each starting at a multiple of [`ALIGN`] bytes from the start of the file,
//! so that a reader can view it in the memory map as a slice of its element type. Everything
//! is little-endian. A writer that closes the file ends it with an [`tag::END`] record.
//!
//! [`ResultsWriter`](crate::ResultsWriter) writes containers and [`Container`] reads them.
//! [`Results`](crate::Results) reads the forming content through a [`Container`]; other
//! content, such as the blank state of `.fsstate` files (FS-244), is written as [`Record`]s
//! and read through [`RecordView`]s.

use std::fmt;
use std::fs::File;
use std::path::Path;
use std::sync::Arc;

use memmap2::Mmap;

use crate::crc::crc32;
use crate::error::ResultsError;

/// The magic string at the start of every FormSim container file. As in PNG and HDF5, its
/// first byte is above 127, and a CR LF, a Ctrl-Z and an LF follow the name, so that a
/// transfer that treats the file as text changes it visibly.
pub const MAGIC: [u8; 12] = *b"\x89FORMSIM\r\n\x1a\n";

/// The format version that this crate writes and reads.
pub const FORMAT_VERSION: u32 = 0;

/// The length of the file header: the magic string, the format version (u32), the content
/// kind (u32) and 4 zero bytes.
pub const HEADER_LEN: usize = 24;

/// The length of a record header: the CRC-32 (u32), the tag (u32) and the payload length
/// (u64).
pub const RECORD_HEADER_LEN: usize = 16;

/// The alignment, in bytes from the start of the file, of every record and every array.
pub const ALIGN: usize = 8;

/// The record types (tags) of format version 0. Tags that a reader does not know mark
/// records that it skips (`docs/formats/results.md`, "Changes").
pub mod tag {
    /// The last record of a file whose writer closed it.
    pub const END: u32 = 1;
    /// Starts an operation: its kind and its tools' meshes.
    pub const OPERATION: u32 = 2;
    /// Starts a mesh epoch: a mesh, on which the states that follow it are written.
    pub const MESH: u32 = 3;
    /// A state of the current mesh epoch.
    pub const STATE: u32 = 4;
    /// Rows of the current operation's histories.
    pub const HISTORY: u32 = 5;
}

/// What a file holds, from its header. Codes that this version does not know are kept as they
/// are, so that an error can name them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ContentKind(pub u32);

impl ContentKind {
    /// The results of an operation: a `.fsres` file.
    pub const RESULTS: Self = Self(1);
    /// A blank state: a `.fsstate` file, whose content FS-244 defines.
    pub const BLANK_STATE: Self = Self(2);
}

impl fmt::Display for ContentKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::RESULTS => f.write_str("results (.fsres)"),
            Self::BLANK_STATE => f.write_str("a blank state (.fsstate)"),
            Self(code) => write!(
                f,
                "content of kind {code}, which this FormSim does not know"
            ),
        }
    }
}

/// The part of the file header that differs between files: the content kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    /// What the file holds.
    pub kind: ContentKind,
}

impl Header {
    /// The header of a results file (`.fsres`).
    pub const RESULTS: Self = Self {
        kind: ContentKind::RESULTS,
    };

    /// The header of a blank-state file (`.fsstate`).
    pub const BLANK_STATE: Self = Self {
        kind: ContentKind::BLANK_STATE,
    };

    /// The header's bytes.
    pub(crate) fn to_bytes(self) -> [u8; HEADER_LEN] {
        let mut bytes = [0_u8; HEADER_LEN];
        bytes[..12].copy_from_slice(&MAGIC);
        bytes[12..16].copy_from_slice(&FORMAT_VERSION.to_le_bytes());
        bytes[16..20].copy_from_slice(&self.kind.0.to_le_bytes());
        bytes
    }
}

/// The element type of an array, with its code in the array directory.
///
/// A new element type needs a new format version, because a version-0 reader could not step
/// over an array whose element size it does not know (`docs/formats/results.md`, "Changes").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DType {
    /// u8, code 1; for example the bytes of UTF-8 text.
    U8,
    /// u32, code 2; for example node and vertex indices.
    U32,
    /// u64, code 3.
    U64,
    /// i32, code 4.
    I32,
    /// i64, code 5.
    I64,
    /// f32, code 6: stored results (ADR-0005).
    F32,
    /// f64, code 7: times, and the blank state of `.fsstate` (ADR-0005).
    F64,
}

impl DType {
    /// The code of the element type in the array directory.
    pub const fn code(self) -> u32 {
        match self {
            Self::U8 => 1,
            Self::U32 => 2,
            Self::U64 => 3,
            Self::I32 => 4,
            Self::I64 => 5,
            Self::F32 => 6,
            Self::F64 => 7,
        }
    }

    /// The element type with the code `code`, if format version 0 defines one.
    pub const fn from_code(code: u32) -> Option<Self> {
        match code {
            1 => Some(Self::U8),
            2 => Some(Self::U32),
            3 => Some(Self::U64),
            4 => Some(Self::I32),
            5 => Some(Self::I64),
            6 => Some(Self::F32),
            7 => Some(Self::F64),
            _ => None,
        }
    }

    /// The size of one element, in bytes.
    pub const fn size(self) -> usize {
        match self {
            Self::U8 => 1,
            Self::U32 | Self::I32 | Self::F32 => 4,
            Self::U64 | Self::I64 | Self::F64 => 8,
        }
    }
}

impl fmt::Display for DType {
    /// The Rust name of the element type, for example `f32`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::U8 => "u8",
            Self::U32 => "u32",
            Self::U64 => "u64",
            Self::I32 => "i32",
            Self::I64 => "i64",
            Self::F32 => "f32",
            Self::F64 => "f64",
        })
    }
}

mod sealed {
    /// Keeps [`Element`](super::Element) to the types of [`DType`](super::DType).
    pub trait Sealed {}
}

/// A Rust type that arrays can hold: u8, u32, u64, i32, i64, f32 or f64.
pub trait Element: bytemuck::Pod + sealed::Sealed {
    /// The element type in the file.
    const DTYPE: DType;
}

macro_rules! element {
    ($($t:ty => $dtype:ident, $variant:ident;)*) => {
        $(
            impl sealed::Sealed for $t {}

            impl Element for $t {
                const DTYPE: DType = DType::$dtype;
            }

            impl From<Vec<$t>> for ArrayData {
                fn from(values: Vec<$t>) -> Self {
                    Self::$variant(values)
                }
            }
        )*
    };
}

element! {
    u8 => U8, U8;
    u32 => U32, U32;
    u64 => U64, U64;
    i32 => I32, I32;
    i64 => I64, I64;
    f32 => F32, F32;
    f64 => F64, F64;
}

/// The values of an [`Array`], in row-major order.
#[derive(Clone, Debug, PartialEq)]
pub enum ArrayData {
    /// u8 values.
    U8(Vec<u8>),
    /// u32 values.
    U32(Vec<u32>),
    /// u64 values.
    U64(Vec<u64>),
    /// i32 values.
    I32(Vec<i32>),
    /// i64 values.
    I64(Vec<i64>),
    /// f32 values.
    F32(Vec<f32>),
    /// f64 values.
    F64(Vec<f64>),
}

impl ArrayData {
    /// The element type.
    pub fn dtype(&self) -> DType {
        match self {
            Self::U8(_) => DType::U8,
            Self::U32(_) => DType::U32,
            Self::U64(_) => DType::U64,
            Self::I32(_) => DType::I32,
            Self::I64(_) => DType::I64,
            Self::F32(_) => DType::F32,
            Self::F64(_) => DType::F64,
        }
    }

    /// The number of values.
    pub fn len(&self) -> usize {
        self.bytes().len() / self.dtype().size()
    }

    /// Whether there are no values.
    pub fn is_empty(&self) -> bool {
        self.bytes().is_empty()
    }

    /// The values' bytes, little-endian.
    pub(crate) fn bytes(&self) -> &[u8] {
        match self {
            Self::U8(values) => values,
            Self::U32(values) => bytemuck::cast_slice(values),
            Self::U64(values) => bytemuck::cast_slice(values),
            Self::I32(values) => bytemuck::cast_slice(values),
            Self::I64(values) => bytemuck::cast_slice(values),
            Self::F32(values) => bytemuck::cast_slice(values),
            Self::F64(values) => bytemuck::cast_slice(values),
        }
    }
}

/// An array of a [`Record`]: rows of `columns` values each, in row-major order.
#[derive(Clone, Debug, PartialEq)]
pub struct Array {
    /// The number of values per row: at least 1, and a divisor of the number of values.
    pub columns: u32,
    /// The values.
    pub data: ArrayData,
}

/// A record of content that this crate does not define, for
/// [`ResultsWriter::write_record`](crate::ResultsWriter::write_record): its tag and its
/// arrays.
#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    /// The record type. The tags of [`tag`] are taken: their records have their own methods.
    pub tag: u32,
    /// The arrays, in order.
    pub arrays: Vec<Array>,
}

/// An array to encode: its element type, its shape and its bytes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ArrayRef<'a> {
    dtype: DType,
    columns: u32,
    rows: u64,
    bytes: &'a [u8],
}

impl<'a> ArrayRef<'a> {
    /// Rows of N values each.
    pub(crate) fn items<T: Element, const N: usize>(items: &'a [[T; N]]) -> Self {
        Self {
            dtype: T::DTYPE,
            columns: N as u32,
            rows: items.len() as u64,
            bytes: bytemuck::cast_slice(items),
        }
    }

    /// One value per row.
    pub(crate) fn column<T: Element>(values: &'a [T]) -> Self {
        Self {
            dtype: T::DTYPE,
            columns: 1,
            rows: values.len() as u64,
            bytes: bytemuck::cast_slice(values),
        }
    }

    /// An array of a [`Record`], whose columns the writer has checked: at least 1, and a
    /// divisor of the number of values.
    pub(crate) fn of(array: &'a Array) -> Self {
        Self {
            dtype: array.data.dtype(),
            columns: array.columns,
            rows: (array.data.len() / array.columns.max(1) as usize) as u64,
            bytes: array.data.bytes(),
        }
    }
}

/// Makes `buf` the record of `tag` with `arrays`: the record header, the array directory, and
/// the arrays, each padded with zeros to a multiple of [`ALIGN`] bytes.
pub(crate) fn encode_record(tag: u32, arrays: &[ArrayRef<'_>], buf: &mut Vec<u8>) {
    fn pad(buf: &mut Vec<u8>) {
        buf.resize(buf.len().next_multiple_of(ALIGN), 0);
    }

    buf.clear();
    buf.resize(RECORD_HEADER_LEN, 0);
    buf.extend_from_slice(&(arrays.len() as u64).to_le_bytes());
    for array in arrays {
        buf.extend_from_slice(&array.dtype.code().to_le_bytes());
        buf.extend_from_slice(&array.columns.to_le_bytes());
        buf.extend_from_slice(&array.rows.to_le_bytes());
    }
    for array in arrays {
        pad(buf);
        buf.extend_from_slice(array.bytes);
    }
    pad(buf);
    let payload_len = (buf.len() - RECORD_HEADER_LEN) as u64;
    buf[4..8].copy_from_slice(&tag.to_le_bytes());
    buf[8..16].copy_from_slice(&payload_len.to_le_bytes());
    let crc = crc32(&buf[4..]);
    buf[..4].copy_from_slice(&crc.to_le_bytes());
}

/// How a container file ends: where its reader stopped, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FileEnd {
    /// The reader came to the END record: the writer's
    /// [`finish`](crate::ResultsWriter::finish) closed the file, after writing every record it
    /// was given. FormSim writes nothing after the END record; bytes after it, which another
    /// program appended, are not read, and `ignored_bytes()` counts them, so a closed file
    /// with ignored bytes was changed after FormSim closed it.
    ///
    /// A run whose `finish()` returned [`ResultsError::Sync`] wrote its END record too, but
    /// the operating system could not confirm that the file reached the disk. If it did, the
    /// file reads as closed when it is opened again.
    Closed,
    /// The file ends without the END record, at a record boundary or inside a record: its
    /// writer did not finish. The run crashed or was killed, or it stopped early and dropped
    /// its writer (which writes every record it was given, but not the END record), or it
    /// still runs.
    ///
    /// A record whose length field was damaged so that the record reaches past the end of the
    /// file reads as cut too, not as damaged: the checksum can be checked only once the length
    /// is trusted. The records read are the same either way.
    Cut,
    /// The record that starts at `offset` fails its checksum or does not follow the format,
    /// so the file is damaged from there, and the reader stopped before that record.
    Damaged {
        /// The first byte of the record, counted from the start of the file.
        offset: u64,
        /// What is wrong with it.
        cause: String,
    },
}

/// What the array directory says about an array, and where the array lies in the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArrayInfo {
    /// The element type.
    pub dtype: DType,
    /// The number of values per row, at least 1.
    pub columns: u32,
    /// The number of rows.
    pub rows: u64,
    /// The array's first byte, counted from the start of the file: a multiple of [`ALIGN`].
    pub offset: u64,
}

/// An array of a scanned record: its information and its bytes' range in the file.
#[derive(Clone, Copy, Debug)]
struct ArrayEntry {
    info: ArrayInfo,
    start: usize,
    len: usize,
}

/// A complete, valid record found by [`scan`].
#[derive(Clone, Debug)]
struct RecordEntry {
    offset: usize,
    tag: u32,
    arrays: Vec<ArrayEntry>,
}

/// The header and the records of a container file, up to where it ends.
#[derive(Debug)]
struct Scan {
    kind: ContentKind,
    records: Vec<RecordEntry>,
    end: FileEnd,
    /// The end of the last complete, valid record (of the header if there is none).
    read_len: usize,
}

/// A container file, memory-mapped, with the index of its complete, valid records.
///
/// [`open`](Self::open) checks every record's length, checksum and array directory, in the
/// order of `docs/formats/results.md`, "Reading the records", and stops at the first record
/// that is cut short or fails a check, or after the END record; [`end`](Self::end) says why it
/// stopped, and [`ignored_bytes`](Self::ignored_bytes) how much of the file lies beyond. The
/// END record itself is not among the records.
pub struct Container {
    map: Mmap,
    scan: Scan,
}

impl Container {
    /// Maps the file at `path` and reads its header and the index of its records.
    ///
    /// # Errors
    ///
    /// [`ResultsError::Open`] if the file cannot be opened (for example, it is missing,
    /// FormSim may not read it, or, on Windows, it is a folder);
    /// [`ResultsError::Map`] if it opens but cannot be mapped (a device such as NUL, or,
    /// outside Windows, a folder);
    /// [`ResultsError::NotFormSim`] if it does not start with [`MAGIC`];
    /// [`ResultsError::Incomplete`] if it ends inside its header;
    /// [`ResultsError::UnsupportedVersion`] if its format version is not [`FORMAT_VERSION`].
    pub fn open(path: &Path) -> Result<Self, ResultsError> {
        let file = File::open(path).map_err(|source| ResultsError::Open {
            path: path.to_path_buf(),
            source: Arc::new(source),
        })?;
        Self::from_map(map(&file, Some(path))?)
    }

    /// Maps a file that is open already, with read access, and reads its header and the index
    /// of its records: for example a file that a run still writes, to read it again as it
    /// grows. The file may be closed afterwards; the map stays.
    ///
    /// # Errors
    ///
    /// [`ResultsError::Map`], without a path, if the file cannot be mapped (a handle without
    /// read access, for example), and the errors of [`open`](Self::open) about the file's
    /// header.
    pub fn from_file(file: &File) -> Result<Self, ResultsError> {
        Self::from_map(map(file, None)?)
    }

    fn from_map(map: Mmap) -> Result<Self, ResultsError> {
        let scan = scan(&map)?;
        Ok(Self { map, scan })
    }

    /// What the file holds, from its header.
    pub fn kind(&self) -> ContentKind {
        self.scan.kind
    }

    /// The whole file, as mapped: every array of every record is a slice of these bytes.
    pub fn bytes(&self) -> &[u8] {
        &self.map
    }

    /// The number of complete, valid records, the END record not counted.
    pub fn n_records(&self) -> usize {
        self.scan.records.len()
    }

    /// Record `index` in file order; None past the last one.
    pub fn record(&self, index: usize) -> Option<RecordView<'_>> {
        self.scan.records.get(index).map(|entry| self.view(entry))
    }

    /// The complete, valid records in file order.
    pub fn records(&self) -> impl ExactSizeIterator<Item = RecordView<'_>> + '_ {
        self.scan.records.iter().map(|entry| self.view(entry))
    }

    /// How the file ends: closed by its writer, cut short, or damaged.
    pub fn end(&self) -> &FileEnd {
        &self.scan.end
    }

    /// The bytes that the reader did not read: from the first byte of the record at which it
    /// stopped (cut short or damaged) to the end of the file, or, for a closed file, the bytes
    /// after the END record, which FormSim never writes. 0 for a file that FormSim closed and
    /// nothing changed afterwards.
    pub fn ignored_bytes(&self) -> u64 {
        (self.map.len() - self.scan.read_len) as u64
    }

    fn view<'a>(&'a self, entry: &'a RecordEntry) -> RecordView<'a> {
        RecordView {
            bytes: &self.map,
            offset: entry.offset,
            tag: entry.tag,
            arrays: &entry.arrays,
        }
    }
}

impl fmt::Debug for Container {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Container")
            .field("kind", &self.scan.kind)
            .field("len", &self.map.len())
            .field("records", &self.scan.records.len())
            .field("end", &self.scan.end)
            .finish()
    }
}

/// A complete, valid record of a [`Container`]: its tag and its arrays, as slices of the map.
#[derive(Clone, Copy)]
pub struct RecordView<'a> {
    bytes: &'a [u8],
    offset: usize,
    tag: u32,
    arrays: &'a [ArrayEntry],
}

impl<'a> RecordView<'a> {
    /// The record type.
    pub fn tag(&self) -> u32 {
        self.tag
    }

    /// The record's first byte, counted from the start of the file.
    pub fn offset(&self) -> u64 {
        self.offset as u64
    }

    /// The number of arrays.
    pub fn n_arrays(&self) -> usize {
        self.arrays.len()
    }

    /// What the directory says about array `index`, and where it lies; None past the last
    /// array.
    pub fn info(&self, index: usize) -> Option<ArrayInfo> {
        self.arrays.get(index).map(|entry| entry.info)
    }

    /// The bytes of array `index`, without the padding after it; None past the last array.
    pub fn raw(&self, index: usize) -> Option<&'a [u8]> {
        let entry = self.arrays.get(index)?;
        self.bytes
            .get(entry.start..entry.start.checked_add(entry.len)?)
    }

    /// Array `index` as a flat slice of its values in row-major order; None past the last
    /// array or if the array's element type is not `T`.
    pub fn array<T: Element>(&self, index: usize) -> Option<&'a [T]> {
        let entry = self.arrays.get(index)?;
        if entry.info.dtype != T::DTYPE {
            return None;
        }
        bytemuck::try_cast_slice(self.raw(index)?).ok()
    }

    /// Array `index` as a slice of rows of N values; None past the last array, or if the
    /// array's element type is not `T` or it does not have N columns.
    pub fn items<T: Element, const N: usize>(&self, index: usize) -> Option<&'a [[T; N]]> {
        let entry = self.arrays.get(index)?;
        if entry.info.dtype != T::DTYPE || entry.info.columns as usize != N {
            return None;
        }
        bytemuck::try_cast_slice(self.raw(index)?).ok()
    }
}

impl fmt::Debug for RecordView<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RecordView")
            .field("tag", &self.tag)
            .field("offset", &self.offset)
            .field("arrays", &self.arrays.len())
            .finish()
    }
}

/// Maps the whole file, read-only. A failure is a [`ResultsError::Map`] that names `path`, the
/// file's path where the caller knows it.
fn map(file: &File, path: Option<&Path>) -> Result<Mmap, ResultsError> {
    // SAFETY: memmap2 cannot stop another process from changing the file while it is mapped.
    // FormSim's writer only appends: it creates a new file (never one that exists), writes
    // each record once at the end, and never writes a byte again, so the bytes of the records
    // that this map covers do not change while a run goes on writing. A record that the writer
    // is still writing when the file is mapped fails its length or checksum check, and the
    // reader stops before it. Another program that rewrites or truncates a results file while
    // FormSim reads it is outside what FormSim can guard against.
    unsafe { Mmap::map(file) }.map_err(|source| ResultsError::Map {
        path: path.map(Path::to_path_buf),
        source: Arc::new(source),
    })
}

fn le_u32(bytes: &[u8], at: usize) -> Option<u32> {
    let field = bytes.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes(field.try_into().ok()?))
}

fn le_u64(bytes: &[u8], at: usize) -> Option<u64> {
    let field = bytes.get(at..at.checked_add(8)?)?;
    Some(u64::from_le_bytes(field.try_into().ok()?))
}

/// Reads the header and the records of `bytes`, up to the END record, the end of the bytes, or
/// the first record that is incomplete or fails its checks.
fn scan(bytes: &[u8]) -> Result<Scan, ResultsError> {
    let kind = read_header(bytes)?;
    let mut records = Vec::new();
    // The end of the last complete, valid record: it moves only past a record that passes
    // every check, so where the loop stops, it is the length of the part that was read.
    let mut offset = HEADER_LEN;
    let damaged = |offset: usize, cause: String| FileEnd::Damaged {
        offset: offset as u64,
        cause,
    };
    let end = loop {
        let Some(rest) = bytes.get(offset..) else {
            break FileEnd::Cut;
        };
        // Fewer than 16 bytes left: the end of the file, or a record header cut short.
        let (Some(crc), Some(tag), Some(len)) = (le_u32(rest, 0), le_u32(rest, 4), le_u64(rest, 8))
        else {
            break FileEnd::Cut;
        };
        if !len.is_multiple_of(ALIGN as u64) {
            break damaged(
                offset,
                format!("its payload length {len} is not a multiple of {ALIGN}"),
            );
        }
        // A length beyond the end of the file: the record is cut short.
        let Some(record) = usize::try_from(len)
            .ok()
            .and_then(|len| len.checked_add(RECORD_HEADER_LEN))
            .and_then(|total| rest.get(..total))
        else {
            break FileEnd::Cut;
        };
        if crc32(&record[4..]) != crc {
            break damaged(offset, "its checksum does not match its bytes".into());
        }
        let arrays = match parse_arrays(&record[RECORD_HEADER_LEN..], offset + RECORD_HEADER_LEN) {
            Ok(arrays) => arrays,
            Err(cause) => break damaged(offset, cause),
        };
        let start = offset;
        offset += record.len();
        if tag == tag::END {
            break FileEnd::Closed;
        }
        records.push(RecordEntry {
            offset: start,
            tag,
            arrays,
        });
    };
    Ok(Scan {
        kind,
        records,
        end,
        read_len: offset,
    })
}

/// Checks the magic string and the version, and returns the content kind.
fn read_header(bytes: &[u8]) -> Result<ContentKind, ResultsError> {
    // A file shorter than the magic string is incomplete only if what it has agrees with it.
    let prefix = &bytes[..bytes.len().min(MAGIC.len())];
    if !MAGIC.starts_with(prefix) {
        return Err(ResultsError::NotFormSim {
            found: prefix.to_vec(),
        });
    }
    let incomplete = || ResultsError::Incomplete {
        len: bytes.len() as u64,
    };
    if bytes.len() < HEADER_LEN {
        return Err(incomplete());
    }
    let (Some(version), Some(kind)) = (le_u32(bytes, 12), le_u32(bytes, 16)) else {
        return Err(incomplete());
    };
    if version != FORMAT_VERSION {
        return Err(ResultsError::UnsupportedVersion {
            found: version,
            supported: FORMAT_VERSION,
        });
    }
    Ok(ContentKind(kind))
}

/// Reads the array directory of a payload that starts at `payload_offset` in the file, and
/// checks that the arrays fill the payload exactly.
fn parse_arrays(payload: &[u8], payload_offset: usize) -> Result<Vec<ArrayEntry>, String> {
    let Some(count) = le_u64(payload, 0) else {
        return Err(format!(
            "its payload of {} bytes has no room for the number of arrays",
            payload.len()
        ));
    };
    let directory_end = usize::try_from(count)
        .ok()
        .and_then(|count| count.checked_mul(16))
        .and_then(|len| len.checked_add(8))
        .filter(|&end| end <= payload.len())
        .ok_or_else(|| {
            format!(
                "a directory of {count} arrays does not fit in its payload of {} bytes",
                payload.len()
            )
        })?;
    let mut arrays = Vec::with_capacity(directory_end / 16);
    let mut position = directory_end;
    for index in 0..directory_end / 16 {
        let at = 8 + 16 * index;
        let (Some(code), Some(columns), Some(rows)) = (
            le_u32(payload, at),
            le_u32(payload, at + 4),
            le_u64(payload, at + 8),
        ) else {
            return Err(format!("the directory entry of array {index} is cut short"));
        };
        let dtype = DType::from_code(code)
            .ok_or_else(|| format!("array {index} has the unknown element type {code}"))?;
        if columns == 0 {
            return Err(format!("array {index} has 0 columns"));
        }
        let start = position.next_multiple_of(ALIGN);
        let len = usize::try_from(rows)
            .ok()
            .and_then(|rows| rows.checked_mul(columns as usize))
            .and_then(|values| values.checked_mul(dtype.size()));
        let Some((len, end)) = len.and_then(|len| Some((len, start.checked_add(len)?))) else {
            return Err(format!(
                "array {index} of {rows} rows and {columns} columns is too large"
            ));
        };
        if end > payload.len() {
            return Err(format!(
                "array {index} ends at byte {end} of a payload of {} bytes",
                payload.len()
            ));
        }
        arrays.push(ArrayEntry {
            info: ArrayInfo {
                dtype,
                columns,
                rows,
                offset: (payload_offset + start) as u64,
            },
            start: payload_offset + start,
            len,
        });
        position = end;
    }
    if position.next_multiple_of(ALIGN) != payload.len() {
        return Err(format!(
            "its arrays end at byte {position} of a payload of {} bytes",
            payload.len()
        ));
    }
    Ok(arrays)
}
