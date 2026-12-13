//! Math types, IDs, units, errors, deterministic parallel helpers and test utilities.
//!
//! Part of FormSim. Every numerical crate builds on this one, and it fixes the conventions of
//! ADR-0005 (`docs/decisions/0005-units-frames-precision-and-determinism.md`) in types:
//!
//! - [`math`]: in-plane stress and strain in Voigt order (11, 22, 12), where a strain carries
//!   the engineering shear γ12 = 2·ε12 and a stress the tensor component σ12.
//! - [`id`]: typed `u32` indices for nodes, elements and tools, and [`define_id!`] for more.
//! - [`units`]: FormSim's unit system, mm, tonne, s, N and MPa, and conversions into and out
//!   of it.
//! - [`error`]: the errors of this crate.
//! - [`par`]: parallel helpers whose results do not depend on the number of threads: the
//!   two-pass gather of per-slot contributions to nodes, and ordered reductions.
//! - [`testing`]: a seeded random generator and finite-difference checks of gradients and
//!   Jacobians.

pub mod error;
pub mod id;
pub mod math;
pub mod par;
pub mod testing;
pub mod units;

/// What [`define_id!`] needs in the crates where it expands, reached through `$crate`, so that
/// those crates need no dependency on serde themselves. Not part of the API.
#[doc(hidden)]
pub mod __private {
    // This crate takes serde under another name, so that `::serde` resolves nowhere in it: a
    // `define_id!` that reached serde through `::serde` would fail on NodeId, ElemId and
    // ToolId below, which this crate defines with the macro itself.
    pub use serde_renamed as serde;
}
