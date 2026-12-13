//! Yield functions, hardening, return mapping, material axes, material library and curve fitting.
//!
//! Part of FormSim. M1 (FS-104) holds plane-stress elastoplasticity at one integration point,
//! as `docs/theory/material.md` specifies it:
//!
//! - [`Elastic`]: isotropic plane-stress elasticity;
//! - [`Hardening`]: isotropic hardening from a [`HardeningTable`] or [`Swift`]'s law;
//! - [`VonMises`]: the von Mises yield function with the plane-stress return mapping of Simo
//!   and Taylor (1986), which updates a [`PointState`] by one strain increment.
//!
//! Stresses are in MPa with tensor shear; strain increments carry the engineering shear
//! γ12 = 2ε12 (ADR-0005). The components are in the material frame, which in M1 is the
//! element frame (material.md, "Conventions").

mod elastic;
mod error;
mod hardening;
mod von_mises;

pub use elastic::Elastic;
pub use error::{MaterialError, TableRule};
pub use hardening::{Hardening, HardeningTable, Swift, YieldPoint};
pub use von_mises::{PointState, Update, VonMises};
