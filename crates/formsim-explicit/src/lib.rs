//! Explicit time loop, tool kinematics, blankholder force control, mass scaling, adaptivity driver and energies.
//!
//! Part of FormSim. M1 (FS-106) holds the forming solver's time loop of
//! `docs/theory/explicit.md`.

mod error;
mod motion;

pub use error::{ExplicitError, SetupError, StrokeRule};
pub use motion::{Motion, Stroke};
