//! The errors of `formsim-element`.

use formsim_core::id::ElemId;
use formsim_material::MaterialError;

/// An error of the element: invalid shell parameters, or a failure in the mesh pass
/// ([`step`](crate::step)). Each message names the cause and the fix.
///
/// The mesh pass names the element; the time loop adds the step when it reports the error
/// (shell.md, "Element validity").
///
/// Not `#[non_exhaustive]` (the owner's decision of 2026-12-23): the facade's match over the
/// variants stays exhaustive, so a new variant cannot reach a user without a message ID
/// (FS-111).
#[derive(Clone, Debug, PartialEq, thiserror::Error)]
pub enum ElementError {
    /// NIP, the number of integration points through the thickness, lies outside 3 to 9.
    #[error(
        "{nip} integration points through the thickness are not valid: use 3 to 9 (the \
         default is 7)"
    )]
    InvalidNip {
        /// NIP as given.
        nip: usize,
    },

    /// An hourglass coefficient is negative or not finite.
    #[error(
        "the hourglass coefficient {name} = {value} is not valid: it must be finite and not \
         negative (Belytschko, Lin and Tsay use 0.01 to 0.05); correct the shell settings"
    )]
    InvalidHourglassCoefficient {
        /// The coefficient: `"rm"`, `"rb"` or `"rw"`.
        name: &'static str,
        /// The value as given.
        value: f64,
    },

    /// The element's nodes give no frame at x_{n+1/2} or x_{n+1}: its diagonals are parallel,
    /// its side 1–2 has zero length or lies along its normal, or a coordinate is not finite.
    #[error(
        "element {} has collapsed (its diagonals are parallel, its side from node 1 to node 2 \
         has no length in the element's plane, or a coordinate is not finite): the simulation \
         diverged or the mesh folded; reduce the time step or refine the mesh there, and \
         report it as a bug in FormSim if the model is valid",
        .element.0
    )]
    Degenerate {
        /// The element.
        element: ElemId,
    },

    /// A corner Jacobian at x_{n+1} is not positive (or not finite): the element is inverted
    /// or not convex (shell.md, "Element validity").
    #[error(
        "element {} is inverted or not convex: the Jacobian at its corner {corner} (counted \
         from 0) is {jacobian:e}; the mesh is too distorted there: refine it or reduce the \
         tool speed",
        .element.0
    )]
    InvalidCorner {
        /// The element.
        element: ElemId,
        /// The first corner, counted from 0, whose Jacobian is not positive.
        corner: usize,
        /// That corner's Jacobian JI = ((xI+1 − xI) × (xI−1 − xI)) · ê3, in mm².
        jacobian: f64,
    },

    /// The material update failed at an integration point.
    ///
    /// The message includes the material's error, with its cause and fix. The error is a
    /// field, not the error's [`source`](std::error::Error::source), so that a reporter that
    /// walks the chain of causes prints it once.
    #[error(
        "element {}, integration point {point} (counted from 0, from the bottom): {error}",
        .element.0
    )]
    Material {
        /// The element.
        element: ElemId,
        /// The integration point, counted from 0 in ascending order of ζ.
        point: usize,
        /// The material's error, with its input.
        error: MaterialError,
    },
}
