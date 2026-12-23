//! Shell elements, the C0 triangle, mass, critical time step and tangents.
//!
//! Part of FormSim. M1 (FS-105) holds the one-point quadrilateral shell of Belytschko, Lin
//! and Tsay (1984), the BT element of `docs/theory/shell.md`: corotational, Reissner–Mindlin,
//! four nodes with six degrees of freedom each, one integration point in the plane and NIP
//! Gauss points through the thickness, with their hourglass control (ADR-0006's fast mode,
//! without the Belytschko–Wong–Chiang correction, which FS-211 adds).
//!
//! - **The mesh pass** [`step`]: one step of every element, in parallel, for the explicit time
//!   loop. It reads the [`Kinematics`] of the step and the [`ElementStates`], and writes the
//!   states, each element's internal nodal forces into its own four slots for
//!   `formsim_core::par::gather`, its time step and its hourglass energy into the
//!   [`StepOutputs`]. Its results are bit-identical for any number of threads.
//! - **Mass and time step:** [`lumped_mass`] and [`element_mass`] from the initial geometry,
//!   [`time_steps`] (Δte = Ls/c) at any configuration, with [`wave_speed`] and
//!   [`characteristic_length`].
//! - **One element's pieces**, which the pass is built from: the [`Geometry`] at one
//!   configuration (frame, local coordinates, A, B, τ, corner Jacobians), the [`StrainRates`],
//!   the [`Resultants`] through the thickness, the [`internal_forces`], and the hourglass
//!   [`hourglass_rates`], [`HourglassConstants`] and [`hourglass_forces`].
//! - **Parameters:** [`ShellParams`] with its [`GaussRule`], and the [`ElementError`]s.
//!
//! **Conventions** (ADR-0005): mm, t, s, N and MPa. Nodal positions, velocities and the
//! output forces are global; everything else is in the element frame and carries a hat in
//! the theory chapter. Strain rates carry the engineering shear (the g12 of
//! [`Strain2`](formsim_core::math::Strain2)); stresses and resultants the tensor shear. In M1
//! the element frame is the material frame (FS-207 brings ADR-0005's material frame). Node
//! I of shell.md is index I − 1 here.

mod error;
mod forces;
mod gauss;
mod geometry;
mod hourglass;
mod mass;
mod params;
mod pass;
mod rates;
mod state;

pub use error::ElementError;
pub use forces::{NodalForces, Resultants, internal_forces, resultants};
pub use gauss::{GaussRule, MAX_NIP};
pub use geometry::{Geometry, characteristic_length};
pub use hourglass::{HourglassConstants, hourglass_forces, hourglass_rates};
pub use mass::{ElementMass, element_mass, lumped_mass, time_steps, wave_speed};
pub use params::{SHEAR_CORRECTION, ShellParams};
pub use pass::{Kinematics, StepOutputs, step};
pub use rates::{StrainRates, strain_rates};
pub use state::ElementStates;
