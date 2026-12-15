//! STL import: binary and ASCII files in the unit the caller states (geometry.md, "STL
//! import" and "Welding").

use crate::{GeomError, TriMesh};

/// The length unit of an STL file. STL stores none, so the caller always states it
/// (R-GEO-03); there is no default:
///
/// ```compile_fail
/// let unit = formsim_geom::LengthUnit::default();
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LengthUnit {
    /// Millimetre, FormSim's length unit (ADR-0005).
    Millimetre,
    /// Metre.
    Metre,
    /// Inch.
    Inch,
}

impl LengthUnit {
    /// The factor that converts a length in this unit to mm: 1, 1000 or 25.4.
    pub fn to_mm(self) -> f64 {
        todo!("FS-107: the factor of {self:?}")
    }
}

/// What reading an STL file found (geometry.md, "Welding").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImportReport {
    /// The file was read as binary; otherwise as ASCII.
    pub binary: bool,
    /// The triangles in the file.
    pub triangles_read: usize,
    /// The degenerate triangles removed: two corners welded into one vertex, or zero area in
    /// f64, before or after the unit is applied ([`TriMesh::from_f32_corners`]).
    pub degenerate_removed: usize,
    /// The triangles of the mesh: `triangles_read - degenerate_removed`.
    pub triangles: usize,
    /// The vertices of the mesh after welding.
    pub vertices: usize,
    /// The edges used by one triangle only. A file that needed welding within a tolerance shows
    /// up as many boundary edges.
    pub boundary_edges: usize,
    /// Facets whose stored normal points against the right-hand-rule normal: the dot product of
    /// the two is negative. A stored normal of zero, or one that is not finite, is not counted.
    /// A hint that the file may be inconsistent; the stored normals are not used otherwise.
    pub flipped_facet_normals: usize,
    /// Edges whose two face normals are more than 120° apart, where contact can miss a node
    /// ([`TriMesh::sharp_edges`]).
    pub sharp_edges: usize,
}

/// A tool read from an STL file.
#[derive(Clone, Debug, PartialEq)]
pub struct StlImport {
    /// The welded mesh, in mm.
    pub mesh: TriMesh,
    /// What the import found.
    pub report: ImportReport,
}

/// Reads a binary or ASCII STL file whose lengths are in `unit` (geometry.md, "STL import").
///
/// - **Binary or ASCII, by the size alone.** The file is binary exactly when it has at least
///   84 bytes and its size is 84 + 50n, where n is the little-endian u32 stored in bytes 80
///   to 83 (compute the size in u64, so that it cannot overflow). A binary triangle is twelve
///   little-endian f32, the facet normal and the three corners, and a u16 attribute that is
///   ignored. Every other file is parsed as ASCII. Never decide by the word `solid`: many
///   binary files start with it too.
/// - **ASCII grammar.** The file is read as bytes and never decoded as text. Tokens are runs
///   of bytes separated by ASCII whitespace (`u8::is_ascii_whitespace`: space, tab, line
///   feed, form feed and carriage return), so CRLF line ends and tabs are fine. A UTF-8
///   byte-order mark (EF BB BF) at the start of the file is skipped. The text holds one or
///   more solids, read in sequence:
///   `solid` and the rest of its line (the name, ignored); then any number of facets
///   `facet normal ni nj nk  outer loop  vertex x y z` (three times) `endloop  endfacet`;
///   then `endsolid` and the rest of its line. A name may hold any bytes except a line feed,
///   so a name in Windows-1252 or UTF-8 is fine. Keywords and numbers are ASCII tokens.
///   Keywords are matched without regard to ASCII case (`solid`, `SOLID` and `Solid` are
///   the same). Numbers are parsed as f32 with `str::parse::<f32>`, which rounds correctly,
///   so an ASCII and a binary file of the same values weld the same way; a token that is
///   not ASCII is not a number. Only whitespace may follow the last `endsolid`.
/// - **Parse errors** give [`GeomError::Parse`] with the line where reading failed, counted
///   from 1: the number of line feeds before the offending token, plus 1; for a file that
///   ends too early, the line feeds before its end, plus 1, so an empty file fails on line 1.
///   The message says what was expected and what was found. A token in the message is cut
///   to its first 40 bytes and escaped with `<[u8]>::escape_ascii`, so the message stays
///   short and printable. When a file of at least 84 bytes that holds a zero byte fails to
///   parse as ASCII, the message also gives its size S and the size E = 84 + 50n of a binary
///   file with the triangle count n in bytes 80 to 83, both in bytes as decimal numbers:
///   text holds no zero byte, so such a file is likely a binary file cut short or padded. A
///   text file gets no such hint, since its bytes 80 to 83 give a meaningless n.
/// - **Facet normals** in the file are not used, except to count
///   [`ImportReport::flipped_facet_normals`].
/// - **Welding and units:** [`TriMesh::from_f32_corners`] with the factor `unit.to_mm()`.
///
/// # Errors
///
/// - [`GeomError::Parse`]: an ASCII file that breaks the grammar above, including a binary
///   file whose size does not match its triangle count.
/// - [`GeomError::NotFinite`], [`GeomError::Empty`], [`GeomError::NonManifoldEdges`],
///   [`GeomError::InconsistentEdges`] and [`GeomError::FoldedSurface`] from
///   [`TriMesh::from_f32_corners`]. The NaN or infinite coordinate of an ASCII file is one
///   that `str::parse::<f32>` accepts, such as `nan` or `inf`.
///
/// Never panics, whatever the bytes.
pub fn read_stl(bytes: &[u8], unit: LengthUnit) -> Result<StlImport, GeomError> {
    todo!("FS-107: read {} bytes of STL in {unit:?}", bytes.len())
}
