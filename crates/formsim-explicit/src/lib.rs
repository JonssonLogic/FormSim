//! Explicit time loop, tool kinematics, blankholder force control, mass scaling, adaptivity driver and energies.
//!
//! Part of FormSim. M1 (FS-106) holds the forming solver's time loop of
//! `docs/theory/explicit.md`: central differences with the lumped mass and a variable time
//! step, rigid tools that are fixed or follow a stroke with half-cosine ramps, FS-112's
//! penalty contact, clamped degrees of freedom, the energies and their balance, the failure
//! checks, and output through FS-102's results writer.
//!
//! - [`run`] runs a [`FormingSetup`] to its end time and writes the results; its progress
//!   callback can cancel it.
//! - [`Solver`] is the time loop one step at a time, for tests and benchmarks.
//! - [`Stroke`] and [`Motion`] are the tools' motions (ADR-0004).
//! - The pieces of the loop, [`half_step`], [`advance`], [`accelerations`] and the energy
//!   increments, are functions over flat arrays, so that a test can drive them with one
//!   degree of freedom or one node.

mod energy;
mod error;
mod motion;
mod output;
mod pieces;
mod run;
mod setup;
mod solver;

pub use energy::Energies;
pub use error::{ExplicitError, SetupError, StrokeRule};
pub use motion::{Motion, Stroke};
pub use pieces::{
    Dof, accelerations, advance, first_non_finite, half_step, kinetic_energy, tool_work_increment,
    work_increment,
};
pub use run::{Control, Outcome, Progress, RunSummary, Warning, run};
pub use setup::{Clamp, Fixed, FormingSetup, NodeVelocity, Tool};
pub use solver::Solver;
