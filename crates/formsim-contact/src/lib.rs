//! Penalty contact, friction and contact search.
//!
//! Part of FormSim. M1 (FS-112) has the contact pass of `docs/theory/explicit.md`, "Contact
//! in M1": one-way penalty contact of the blank's nodes against the tools' triangle meshes.
//! The closest point comes from formsim-geom's bounding-volume hierarchy, in each tool's own
//! frame. Then come the open-boundary and crossing rules, the gap with half the initial
//! thickness, and the stiffness 0.1 m/Δt²; there is no damping and no friction. The pass's
//! parts:
//!
//! - [`ToolSurface`] keeps a tool's mesh and its hierarchy together, and [`ContactTool`]
//!   places the surface at one time;
//! - [`contact_pass`] computes the contact forces into [`ContactForces`], once per time step
//!   of the explicit loop (FS-106);
//! - [`initial_penetrations`] lists the nodes that start inside a tool, for the check at
//!   t = 0.
//!
//! Lengths are in mm, masses in t, times in s and forces in N (ADR-0005). M2 adds the current
//! thickness, tool offsets, damping and friction (FS-224).

mod error;
mod penalty;
mod tool;

pub use error::ContactError;
pub use penalty::{ContactForces, Penetration, contact_pass, initial_penetrations};
pub use tool::{ContactTool, ToolSurface};
