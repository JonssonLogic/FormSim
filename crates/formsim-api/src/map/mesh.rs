//! formsim-mesh's MeshError: a blank that could not be meshed.

use formsim_mesh::{MeshError, Size};

use crate::diagnostic::Diagnostic;
use crate::strings::{Num, api};

/// A blank that could not be meshed, at the project field of the size involved.
pub(crate) fn mesh_error(error: &MeshError) -> Diagnostic {
    match error {
        MeshError::InvalidSize { size, value } => {
            let (name, field) = match size {
                Size::Width => (api::SIZE_WIDTH, "/blank/shape/width"),
                Size::Height => (api::SIZE_HEIGHT, "/blank/shape/height"),
                Size::Radius => (api::SIZE_RADIUS, "/blank/shape/radius"),
                Size::ElementSize => (api::SIZE_ELEMENT_SIZE, "/blank/element_size"),
            };
            Diagnostic::error(
                api::MESH_INVALID_SIZE,
                &[("name", &name.render(&[])), ("value", &Num(*value))],
            )
            .at_field(field)
        }
        MeshError::TooManyNodes { nodes } => {
            Diagnostic::error(api::MESH_TOO_MANY_NODES, &[("nodes", nodes)])
                .at_field("/blank/element_size")
        }
        MeshError::OutOfMemory { nodes, bytes } => Diagnostic::error(
            api::MESH_OUT_OF_MEMORY,
            &[
                ("nodes", nodes),
                ("memory", &formsim_mesh::gigabytes(*bytes)),
            ],
        )
        .at_field("/blank/element_size"),
    }
}
