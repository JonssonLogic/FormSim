//! Result and state files (.fsres, .fsstate), derived variables and exporters.
//!
//! Part of FormSim. Results and blank states share one binary container, version 0, which
//! ADR-0010 (`docs/decisions/0010-results-container-v0.md`) decides and
//! `docs/formats/results.md` specifies byte by byte:
//!
//! - [`ResultsWriter`] appends records on a background thread with a bounded queue, so that a
//!   run that stops early keeps every record it handed over (R-EXP-03), and the same records
//!   always give the same bytes (R-EXP-02).
//! - [`Results`] reads a results file through a memory map: every array it returns is a slice
//!   of the map, not a copy. A file that a crash cut short reads up to its last complete
//!   record.
//! - The records of M1's forming results: [`OperationRecord`] (with the tools' meshes),
//!   [`MeshRecord`], [`StateRecord`] and [`HistoryRecord`]. Results are stored as f32 after
//!   the solver's f64 work; only times are f64 (ADR-0005, ADR-0010).
//! - [`container`]: the layer below, the file header and checksummed records of aligned
//!   arrays, for content that this crate does not define, such as the blank state of
//!   `.fsstate` files (FS-244).
//! - [`derived`]: thinning, thickness strain, element areas and area-weighted nodal means
//!   (ADR-0005, R-RES-03).

// The reader views the file's little-endian bytes in place, as f32, f64 and u32 arrays.
#[cfg(target_endian = "big")]
compile_error!("formsim-results needs a little-endian target: it views file bytes in place");

pub mod container;
mod content;
mod crc;
pub mod derived;
mod error;
mod reader;
mod writer;

pub use container::{ContentKind, FileEnd, Header};
pub use content::{
    HistoryRecord, MeshRecord, OperationKind, OperationRecord, StateRecord, ToolMesh,
};
pub use derived::{element_areas, nodal_mean, thickness_strain, thinning};
pub use error::ResultsError;
pub use reader::{
    HistoryChunk, HistoryView, MeshView, OperationView, Results, StateView, ToolView,
};
pub use writer::{DEFAULT_QUEUE_CAPACITY, ResultsWriter, WriteSummary};
