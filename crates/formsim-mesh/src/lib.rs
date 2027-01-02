//! Blank mesher, mesh quality metrics and the adaptive quadtree mesh.
//!
//! Part of FormSim. M1 (FS-103) meshes the simple blanks of `docs/theory/mesh.md`:
//!
//! - [`Rectangle`] and [`Circle`] (an O-grid): all-quad meshes at a target element size, in
//!   the plane z = z0 with the normal +Z, with the exact node and element numbering of
//!   mesh.md, which the tests and determinism rely on;
//! - [`quality`]: the quality report of a quad mesh (R-MESH-01): the corner angles, the
//!   Jacobian ratio, the aspect ratio, the size against the target and the warpage, each with
//!   its extremes and the element where they occur, and the number of invalid elements.
//!
//! Coordinates are in mm (ADR-0005). The explicit solver meshes the M1 dome's circular blank
//! with [`Circle`] (FS-106, FS-110), and the facade shows the quality report before a run
//! (FS-111).

mod error;
mod quality;
mod structured;

pub use error::{MeshError, Size, gigabytes};
pub use quality::{Extremes, QualityReport, quality};
pub use structured::{Circle, QuadMesh, Rectangle};
