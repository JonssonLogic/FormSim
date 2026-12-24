//! The errors of `formsim-geom`.

use std::fmt;

use crate::VertexId;

/// An error of a tool's geometry: a file that cannot be read, or a mesh that contact cannot
/// use. Each message names the cause and the fix.
///
/// Not `#[non_exhaustive]` (the owner's decision of 2026-12-23): the facade's match over the
/// variants stays exhaustive, so a new variant cannot reach a user without a message ID
/// (FS-111).
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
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
        "the contact normal is not defined at {} shared by three or more triangles (between \
         the vertices {}); repair the tool's surface so that every edge belongs to one or two \
         triangles",
        Count(.edges.len(), "edge", "edges"),
        EdgeList(.edges)
    )]
    NonManifoldEdges {
        /// Every such edge, as (lower vertex, higher vertex), in ascending order.
        edges: Vec<(VertexId, VertexId)>,
    },

    /// Edges along which two triangles run in the same direction, so that the surface's
    /// orientation flips there (geometry.md, "Welding").
    #[error(
        "the surface's orientation flips at {} (between the vertices {}), where two triangles \
         run along an edge in the same direction; orient the tool's faces consistently in the \
         CAD program and export it again",
        Count(.edges.len(), "edge", "edges"),
        EdgeList(.edges)
    )]
    InconsistentEdges {
        /// Every such edge, as (lower vertex, higher vertex), in ascending order.
        edges: Vec<(VertexId, VertexId)>,
    },

    /// Edges and vertices where the surface folds back on itself, so that the face normals
    /// around them cancel and contact has no normal there: a double-sided sheet, or a fold of
    /// 180° (geometry.md, "Normals"). [`TriMesh::new`](crate::TriMesh::new) gives the rule.
    #[error(
        "the tool's surface folds back on itself at {}: the faces around them point in \
         opposite directions (a double-sided sheet or a fold of 180°), so contact has no \
         normal there; remove the doubled or folded faces from the tool's surface",
        Folds(.edges, .vertices)
    )]
    FoldedSurface {
        /// Every such interior edge, as (lower vertex, higher vertex), in ascending order.
        edges: Vec<(VertexId, VertexId)>,
        /// Every such vertex, in ascending order.
        vertices: Vec<VertexId>,
    },
}

/// A count and its noun, as "1 edge" or "3 edges".
struct Count(usize, &'static str, &'static str);

impl fmt::Display for Count {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let noun = if self.0 == 1 { self.1 } else { self.2 };
        write!(f, "{} {noun}", self.0)
    }
}

/// Where a surface folds: "2 edges (between the vertices 0–1, 1–2) and 1 vertex (1)", either
/// part left out when it is empty.
struct Folds<'a>(&'a [(VertexId, VertexId)], &'a [VertexId]);

impl fmt::Display for Folds<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (edges, vertices) = (self.0, self.1);
        if !edges.is_empty() {
            write!(
                f,
                "{} (between the vertices {})",
                Count(edges.len(), "edge", "edges"),
                EdgeList(edges)
            )?;
        }
        if !edges.is_empty() && !vertices.is_empty() {
            f.write_str(" and ")?;
        }
        if !vertices.is_empty() {
            write!(f, "{} (", Count(vertices.len(), "vertex", "vertices"))?;
            for (i, v) in vertices.iter().take(SHOWN).enumerate() {
                if i > 0 {
                    f.write_str(", ")?;
                }
                write!(f, "{}", v.0)?;
            }
            if vertices.len() > SHOWN {
                write!(f, " and {} more", vertices.len() - SHOWN)?;
            }
            f.write_str(")")?;
        }
        Ok(())
    }
}

/// How many edges or vertices a message shows before it counts the rest.
const SHOWN: usize = 5;

/// The first few edges of a list, as "3–7, 4–9", and how many more there are.
struct EdgeList<'a>(&'a [(VertexId, VertexId)]);

impl fmt::Display for EdgeList<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The edges (0, 1), (1, 2), … , (n − 1, n).
    fn edges(n: u32) -> Vec<(VertexId, VertexId)> {
        (0..n)
            .map(|i| (VertexId::new(i), VertexId::new(i + 1)))
            .collect()
    }

    #[test]
    fn an_edge_list_shows_five_edges_and_counts_the_rest() {
        assert_eq!(EdgeList(&edges(1)).to_string(), "0–1");
        assert_eq!(
            EdgeList(&edges(7)).to_string(),
            "0–1, 1–2, 2–3, 3–4, 4–5 and 2 more"
        );
    }

    #[test]
    fn one_edge_is_counted_in_the_singular() {
        let one = GeomError::NonManifoldEdges { edges: edges(1) }.to_string();
        assert!(
            one.contains(" at 1 edge shared by three or more triangles (between the vertices 0–1)"),
            "{one}"
        );
        let seven = GeomError::InconsistentEdges { edges: edges(7) }.to_string();
        assert!(
            seven.contains(" at 7 edges (between the vertices 0–1, 1–2, 2–3, 3–4, 4–5 and 2 more)"),
            "{seven}"
        );
    }

    #[test]
    fn a_fold_names_its_edges_and_vertices() {
        let vertices = |n: u32| (0..n).map(VertexId::new).collect::<Vec<_>>();
        let both = GeomError::FoldedSurface {
            edges: edges(2),
            vertices: vertices(1),
        }
        .to_string();
        assert!(
            both.contains(" at 2 edges (between the vertices 0–1, 1–2) and 1 vertex (0):"),
            "{both}"
        );
        let only_vertices = GeomError::FoldedSurface {
            edges: Vec::new(),
            vertices: vertices(7),
        }
        .to_string();
        assert!(
            only_vertices.contains(" at 7 vertices (0, 1, 2, 3, 4 and 2 more):"),
            "{only_vertices}"
        );
    }
}
