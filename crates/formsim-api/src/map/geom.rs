//! formsim-geom's GeomError: an STL file that could not be read into a tool's mesh.

use formsim_geom::{GeomError, VertexId};

use super::shown;
use crate::diagnostic::Diagnostic;
use crate::strings::api;

/// An STL file, named `file` as the project names it, that could not be read.
///
/// Edges and vertices are named by their numbers in the welded mesh, counted from 0, which
/// the diagnostic says; positions in mm wait for GeomError to carry them (ADR-0011).
pub(crate) fn geom_error(error: &GeomError, file: &str) -> Diagnostic {
    let error_at = Diagnostic::error;
    match error {
        GeomError::Parse { line, message } => error_at(
            api::STL_PARSE,
            &[("line", line), ("file", &file), ("message", message)],
        )
        .at_line(*line, None),
        GeomError::NotFinite { triangle } => error_at(
            api::STL_NOT_FINITE,
            &[("triangle", triangle), ("file", &file)],
        ),
        GeomError::IndexOutOfRange { triangle } => error_at(
            api::STL_INDEX_OUT_OF_RANGE,
            &[("triangle", triangle), ("file", &file)],
        ),
        GeomError::ZeroArea { triangle } => error_at(
            api::STL_ZERO_AREA,
            &[("triangle", triangle), ("file", &file)],
        ),
        GeomError::Empty => error_at(api::STL_EMPTY, &[("file", &file)]),
        GeomError::NonManifoldEdges { edges } => error_at(
            api::STL_NON_MANIFOLD,
            &[("file", &file), ("edges", &edge_list(edges))],
        ),
        GeomError::InconsistentEdges { edges } => error_at(
            api::STL_INCONSISTENT,
            &[("file", &file), ("edges", &edge_list(edges))],
        ),
        GeomError::FoldedSurface { edges, vertices } => {
            let edges = (!edges.is_empty())
                .then(|| api::STL_FOLD_EDGES.render(&[("edges", &edge_list(edges))]));
            let vertices = (!vertices.is_empty()).then(|| {
                let numbers: Vec<String> = vertices.iter().map(|v| v.0.to_string()).collect();
                api::STL_FOLD_VERTICES.render(&[("vertices", &shown(&numbers))])
            });
            let places = match (edges, vertices) {
                (Some(edges), Some(vertices)) => {
                    api::LIST_AND.render(&[("first", &edges), ("second", &vertices)])
                }
                (Some(only), None) | (None, Some(only)) => only,
                (None, None) => String::new(),
            };
            error_at(api::STL_FOLDED, &[("file", &file), ("places", &places)])
        }
    }
}

/// The first edges, as "3–7, 4–9", and how many more there are.
fn edge_list(edges: &[(VertexId, VertexId)]) -> String {
    let items: Vec<String> = edges
        .iter()
        .map(|(a, b)| format!("{}–{}", a.0, b.0))
        .collect();
    shown(&items)
}
