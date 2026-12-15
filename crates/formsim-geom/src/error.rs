//! The errors of `formsim-geom`.

use std::fmt;

use crate::VertexId;

/// An error of a tool's geometry: a file that cannot be read, or a mesh that contact cannot
/// use. Each message names the cause and the fix.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum GeomError {
    /// An ASCII STL file breaks the format (geometry.md, "STL import").
    #[error(
        "line {line} of the STL file: {message}; export the tool's surface again as STL, \
         binary or ASCII"
    )]
    Parse {
        /// The line, counted from 1, where reading failed.
        line: usize,
        /// What was expected and what was found.
        message: String,
    },

    /// A triangle has a coordinate that is NaN or infinite.
    #[error(
        "triangle {triangle} (counted from 0) has a coordinate that is not a finite number; \
         repair the tool's surface in the CAD program, or export it again"
    )]
    NotFinite {
        /// The triangle, counted from 0 in file order, or in the list given to
        /// [`TriMesh::new`](crate::TriMesh::new).
        triangle: usize,
    },

    /// A triangle given to [`TriMesh::new`](crate::TriMesh::new) refers to a vertex that does
    /// not exist.
    #[error(
        "triangle {triangle} (counted from 0) refers to a vertex that does not exist; every \
         vertex index must be below the number of vertices"
    )]
    IndexOutOfRange {
        /// The first such triangle, counted from 0 in the list given.
        triangle: usize,
    },

    /// A triangle given to [`TriMesh::new`](crate::TriMesh::new) has zero area in f64, so it
    /// has no normal.
    #[error(
        "triangle {triangle} (counted from 0) has zero area, so it has no normal; remove it, \
         or read the tool with read_stl, which removes such triangles"
    )]
    ZeroArea {
        /// The first such triangle, counted from 0 in the list given.
        triangle: usize,
    },

    /// No triangle is left: there were none, or only degenerate ones.
    #[error(
        "the tool has no triangles (the file holds none, or only degenerate ones); export the \
         tool's surface again"
    )]
    Empty,

    /// Edges used by three or more triangles, where the contact normal is not defined
    /// (geometry.md, "Welding").
    #[error(
        "{} edges are shared by three or more triangles (between the vertices {}): the \
         contact normal is not defined there; repair the tool's surface so that every edge \
         belongs to one or two triangles",
        .edges.len(),
        EdgeList(.edges)
    )]
    NonManifoldEdges {
        /// Every such edge, as (lower vertex, higher vertex), in ascending order.
        edges: Vec<(VertexId, VertexId)>,
    },

    /// Edges along which two triangles run in the same direction, so that the surface's
    /// orientation flips there (geometry.md, "Welding").
    #[error(
        "the surface's orientation flips at {} edges (between the vertices {}), where two \
         triangles run along the edge in the same direction; orient the tool's faces \
         consistently in the CAD program and export it again",
        .edges.len(),
        EdgeList(.edges)
    )]
    InconsistentEdges {
        /// Every such edge, as (lower vertex, higher vertex), in ascending order.
        edges: Vec<(VertexId, VertexId)>,
    },
}

/// The first few edges of a list, as "3–7, 4–9", and how many more there are.
struct EdgeList<'a>(&'a [(VertexId, VertexId)]);

impl fmt::Display for EdgeList<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const SHOWN: usize = 5;
        for (i, (a, b)) in self.0.iter().take(SHOWN).enumerate() {
            if i > 0 {
                f.write_str(", ")?;
            }
            write!(f, "{}–{}", a.0, b.0)?;
        }
        if self.0.len() > SHOWN {
            write!(f, " and {} more", self.0.len() - SHOWN)?;
        }
        Ok(())
    }
}
