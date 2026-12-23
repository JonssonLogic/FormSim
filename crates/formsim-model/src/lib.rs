//! Project schema (versioned JSON with migrations), operations and validation.
//!
//! Part of FormSim. This crate reads, writes and validates the project file,
//! `formsim-project.json`, which is a contract (ARCHITECTURE.md, "Contracts"): ADR-0009
//! (`docs/decisions/0009-project-schema-v0.md`) records version 0, and
//! `docs/formats/project.md` documents every field with its unit, default and rule.
//!
//! - [`Project::from_json`] reads a project: the format and the version first, then the rest,
//!   rejecting unknown fields, and filling in the defaults of omitted optional fields.
//! - [`Project::to_json`] writes every field, defaults included, in a fixed order.
//! - [`Project::validate`] reports every broken rule as a [`Problem`], in document order.
//!
//! Version 0 holds what the M1 dome-stretch test needs; FS-501 extends it to version 1 with a
//! migration.

mod json;
mod project;
mod read;
mod validate;
mod write;

pub use project::{
    Blank, BlankShape, Boundary, Clamp, EndTime, Forming, Hardening, Hourglass, LengthUnit,
    Material, Motion, PrescribedMotion, Project, Role, Tool, ToolGeometry, YieldFunction,
};
pub use read::{Choice, Expected, ReadError};
pub use validate::{Problem, ProblemKind};
