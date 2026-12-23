//! The errors of `formsim-mesh`.

/// Why a blank cannot be meshed. Each message names the cause and the fix.
///
/// Not `#[non_exhaustive]` (the owner's decision of 2026-12-23): the facade's match over the
/// variants stays exhaustive, so a new variant cannot reach a user without a message ID
/// (FS-111).
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum MeshError {
    /// A size that is zero, negative or not finite.
    #[error(
        "the {name} is {value} mm, but it must be a finite number greater than 0; correct the \
         {name}"
    )]
    InvalidSize {
        /// Which size: `"width"`, `"height"`, `"radius"` or `"element size"` (the target
        /// size h).
        name: &'static str,
        /// The size as given, in mm.
        value: f64,
    },

    /// The mesh would have more nodes than u32 IDs can number: more than 2³².
    #[error(
        "the mesh would have {nodes} nodes, more than the 4294967296 that FormSim can number; \
         use a larger element size"
    )]
    TooManyNodes {
        /// The node count, computed in f64 and converted with `as u64`, which saturates: exact
        /// below 2⁵³, and u64::MAX for a count that is infinite or larger.
        nodes: u64,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_size_names_the_size_its_value_and_the_fix() {
        let error = MeshError::InvalidSize {
            name: "element size",
            value: -2.5,
        };
        assert_eq!(
            error.to_string(),
            "the element size is -2.5 mm, but it must be a finite number greater than 0; \
             correct the element size"
        );
        let nan = MeshError::InvalidSize {
            name: "radius",
            value: f64::NAN,
        };
        assert_eq!(
            nan.to_string(),
            "the radius is NaN mm, but it must be a finite number greater than 0; correct the \
             radius"
        );
    }

    #[test]
    fn too_many_nodes_gives_the_count_and_the_fix() {
        let error = MeshError::TooManyNodes {
            nodes: 4_223_046_589_201,
        };
        assert_eq!(
            error.to_string(),
            "the mesh would have 4223046589201 nodes, more than the 4294967296 that FormSim can \
             number; use a larger element size"
        );
    }
}
