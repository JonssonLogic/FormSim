//! Explicit time loop, tool kinematics, blankholder force control, mass scaling, adaptivity driver and energies.
//!
//! Part of FormSim. M1 (FS-106) holds the forming solver's time loop of
//! `docs/theory/explicit.md`.

mod error;
mod motion;
mod pieces;

pub use error::{ExplicitError, SetupError, StrokeRule};
pub use motion::{Motion, Stroke};
pub use pieces::{
    Dof, accelerations, advance, first_non_finite, half_step, kinetic_energy, tool_work_increment,
    work_increment,
};
