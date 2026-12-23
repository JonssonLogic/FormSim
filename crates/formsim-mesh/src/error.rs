//! The errors of `formsim-mesh`.

use std::fmt;

/// Why a blank cannot be meshed. Each message names the cause and the fix.
///
/// Not `#[non_exhaustive]` (the owner's decision of 2026-12-23): the facade's match over the
/// variants stays exhaustive, so a new variant cannot reach a user without a message ID
/// (FS-111).
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum MeshError {
    /// A size that is zero, negative or not finite.
    #[error(
        "the {size} is {value} mm, but it must be a finite number greater than 0; correct the \
         {size}"
    )]
    InvalidSize {
        /// Which size.
        size: Size,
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

/// The size that [`MeshError::InvalidSize`] names. An enum, not a string, so that the
/// facade's mapping to message IDs does not depend on spelling (FS-111).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    /// The rectangle's width W.
    Width,
    /// The rectangle's height H.
    Height,
    /// The circle's radius R.
    Radius,
    /// The target element size h.
    ElementSize,
}

impl fmt::Display for Size {
    /// The size's name in a message: "width", "height", "radius" or "element size".
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Size::Width => "width",
            Size::Height => "height",
            Size::Radius => "radius",
            Size::ElementSize => "element size",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_size_names_the_size_its_value_and_the_fix() {
        let error = MeshError::InvalidSize {
            size: Size::ElementSize,
            value: -2.5,
        };
        assert_eq!(
            error.to_string(),
            "the element size is -2.5 mm, but it must be a finite number greater than 0; \
             correct the element size"
        );
        let nan = MeshError::InvalidSize {
            size: Size::Radius,
            value: f64::NAN,
        };
        assert_eq!(
            nan.to_string(),
            "the radius is NaN mm, but it must be a finite number greater than 0; correct the \
             radius"
        );
    }

    #[test]
    fn sizes_have_their_names() {
        let names = [Size::Width, Size::Height, Size::Radius, Size::ElementSize]
            .map(|size| size.to_string());
        assert_eq!(names, ["width", "height", "radius", "element size"]);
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
