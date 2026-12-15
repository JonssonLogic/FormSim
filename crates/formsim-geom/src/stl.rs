//! STL import: binary and ASCII files in the unit the caller states (geometry.md, "STL
//! import" and "Welding").

use formsim_core::math::Vec3;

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
        match self {
            LengthUnit::Millimetre => 1.0,
            LengthUnit::Metre => 1000.0,
            LengthUnit::Inch => 25.4,
        }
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
    let (facets, binary) = match binary_triangle_count(bytes) {
        Some(n) => (read_binary(bytes, n), true),
        None => (read_ascii(bytes)?, false),
    };
    let corners: Vec<[[f32; 3]; 3]> = facets.iter().map(|f| f.corners).collect();
    let (mesh, weld) = TriMesh::from_f32_corners(&corners, unit.to_mm())?;
    let report = ImportReport {
        binary,
        triangles_read: weld.triangles_read,
        degenerate_removed: weld.degenerate_removed,
        triangles: mesh.triangles().len(),
        vertices: mesh.vertices().len(),
        boundary_edges: mesh.boundary_edges(),
        flipped_facet_normals: facets.iter().filter(|f| f.is_flipped()).count(),
        sharp_edges: mesh.sharp_edges(),
    };
    Ok(StlImport { mesh, report })
}

/// A facet as the file stores it.
struct Facet {
    normal: [f32; 3],
    corners: [[f32; 3]; 3],
}

impl Facet {
    /// Whether the stored normal is finite and points against the right-hand-rule normal of
    /// the corners. A degenerate facet has no such normal, and a stored zero has no direction.
    fn is_flipped(&self) -> bool {
        if !self.normal.iter().all(|x| x.is_finite()) {
            return false;
        }
        let [p, q, r] = self
            .corners
            .map(|[x, y, z]| Vec3::new(x.into(), y.into(), z.into()));
        let [nx, ny, nz] = self.normal.map(f64::from);
        (q - p).cross(&(r - p)).dot(&Vec3::new(nx, ny, nz)) < 0.0
    }
}

/// The triangle count n of a binary file: the file has at least 84 bytes and exactly
/// 84 + 50n of them, for the count n stored in bytes 80 to 83.
fn binary_triangle_count(bytes: &[u8]) -> Option<usize> {
    let count = u32::from_le_bytes(bytes.get(80..84)?.try_into().ok()?);
    (84 + 50 * u64::from(count) == bytes.len() as u64).then_some(count as usize)
}

/// The `n` facets of a binary file whose size has been checked.
fn read_binary(bytes: &[u8], n: usize) -> Vec<Facet> {
    let (records, _) = bytes[84..].as_chunks::<50>();
    records
        .iter()
        .take(n)
        .map(|record| {
            let (words, _) = record.as_chunks::<4>();
            let values: [f32; 12] = std::array::from_fn(|i| f32::from_le_bytes(words[i]));
            Facet {
                normal: [values[0], values[1], values[2]],
                corners: [
                    [values[3], values[4], values[5]],
                    [values[6], values[7], values[8]],
                    [values[9], values[10], values[11]],
                ],
            }
        })
        .collect()
}

/// The longest part of a token that a message shows.
const SHOWN_BYTES: usize = 40;

/// A reader of an ASCII file's tokens: runs of bytes between ASCII whitespace.
struct Lexer<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl<'a> Lexer<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        // A UTF-8 byte-order mark is skipped.
        let position = if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
            3
        } else {
            0
        };
        Lexer { bytes, position }
    }

    /// The next token and where it starts, or None at the end of the file.
    fn token(&mut self) -> Option<(usize, &'a [u8])> {
        let rest = &self.bytes[self.position..];
        let skipped = rest.iter().take_while(|b| b.is_ascii_whitespace()).count();
        let start = self.position + skipped;
        let length = self.bytes[start..]
            .iter()
            .take_while(|b| !b.is_ascii_whitespace())
            .count();
        self.position = start + length;
        (length > 0).then(|| (start, &self.bytes[start..start + length]))
    }

    /// Skips the rest of the line, its line feed included.
    fn skip_line(&mut self) {
        let rest = &self.bytes[self.position..];
        self.position += rest
            .iter()
            .position(|&b| b == b'\n')
            .map_or(rest.len(), |i| i + 1);
    }

    /// A parse error at byte `at`: the line, counted from 1 by the line feeds before it, and
    /// the message, with the hint about a binary file where it applies.
    fn error(&self, at: usize, expected: &str, found: Option<&[u8]>) -> GeomError {
        let line = self.bytes[..at].iter().filter(|&&b| b == b'\n').count() + 1;
        let found = match found {
            Some(token) => format!("`{}`", token[..token.len().min(SHOWN_BYTES)].escape_ascii()),
            None => "the end of the file".to_owned(),
        };
        let mut message = format!("expected {expected}, found {found}");
        if self.bytes.len() >= 84 && self.bytes.contains(&0) {
            let count = u32::from_le_bytes(self.bytes[80..84].try_into().expect("four bytes"));
            message.push_str(&format!(
                "; the file is {} bytes, but a binary STL file with the {count} triangles \
                 that bytes 80 to 83 give would be {} bytes, so it may be a binary file that \
                 is cut short or padded",
                self.bytes.len(),
                84 + 50 * u64::from(count)
            ));
        }
        GeomError::Parse { line, message }
    }

    /// Reads a token that must be the keyword `keyword`, in any ASCII case.
    fn keyword(&mut self, keyword: &str) -> Result<(), GeomError> {
        match self.token() {
            Some((_, token)) if token.eq_ignore_ascii_case(keyword.as_bytes()) => Ok(()),
            Some((at, token)) => Err(self.error(at, &format!("`{keyword}`"), Some(token))),
            None => Err(self.error(self.bytes.len(), &format!("`{keyword}`"), None)),
        }
    }

    /// Reads a number, parsed as f32.
    fn number(&mut self) -> Result<f32, GeomError> {
        match self.token() {
            Some((at, token)) => token
                .is_ascii()
                .then(|| std::str::from_utf8(token).ok()?.parse::<f32>().ok())
                .flatten()
                .ok_or_else(|| self.error(at, "a number", Some(token))),
            None => Err(self.error(self.bytes.len(), "a number", None)),
        }
    }

    /// Reads three numbers.
    fn point(&mut self) -> Result<[f32; 3], GeomError> {
        Ok([self.number()?, self.number()?, self.number()?])
    }

    /// Reads a facet, after its `facet` keyword.
    fn facet(&mut self) -> Result<Facet, GeomError> {
        self.keyword("normal")?;
        let normal = self.point()?;
        self.keyword("outer")?;
        self.keyword("loop")?;
        let mut corners = [[0.0; 3]; 3];
        for corner in &mut corners {
            self.keyword("vertex")?;
            *corner = self.point()?;
        }
        self.keyword("endloop")?;
        self.keyword("endfacet")?;
        Ok(Facet { normal, corners })
    }
}

/// The facets of an ASCII file: one or more solids in sequence.
fn read_ascii(bytes: &[u8]) -> Result<Vec<Facet>, GeomError> {
    let mut lexer = Lexer::new(bytes);
    let mut facets = Vec::new();
    lexer.keyword("solid")?;
    loop {
        lexer.skip_line();
        // The facets of a solid, and its `endsolid`.
        loop {
            match lexer.token() {
                Some((_, token)) if token.eq_ignore_ascii_case(b"facet") => {
                    facets.push(lexer.facet()?);
                }
                Some((_, token)) if token.eq_ignore_ascii_case(b"endsolid") => break,
                Some((at, token)) => {
                    return Err(lexer.error(at, "`facet` or `endsolid`", Some(token)));
                }
                None => return Err(lexer.error(bytes.len(), "`facet` or `endsolid`", None)),
            }
        }
        lexer.skip_line();
        match lexer.token() {
            None => return Ok(facets),
            Some((_, token)) if token.eq_ignore_ascii_case(b"solid") => {}
            Some((at, token)) => {
                return Err(lexer.error(at, "`solid` or the end of the file", Some(token)));
            }
        }
    }
}
