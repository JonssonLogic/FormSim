//! Engine facade: projects, meshing, runs with progress callbacks, and results. Part of
//! FormSim.
//!
//! The command line, the app and later the Python package call this crate and nothing else
//! (R-API-01, ADR-0002). Its public API, version 0, is a contract (ADR-0011):
//!
//! ```no_run
//! use formsim_api::{Control, Project, Results, RunOptions};
//!
//! let project = Project::open("my-project")?; // formsim-project.json and its STL files
//! for diagnostic in project.validate() {
//!     // `{field}: {cause}. Fix: {fix}`; the message ID and the rest of the location are
//!     // the diagnostic's fields.
//!     println!("{diagnostic}");
//! }
//! let preview = project.mesh().map_err(|errors| errors[0].clone())?;
//! println!("{} elements, Δt = {} s", preview.elements.len(), preview.time_step);
//! let run = project
//!     .run(&RunOptions::default(), |_progress| Control::Continue)
//!     .map_err(|errors| errors[0].clone())?;
//! let results = Results::open(run.forming_results())?; // memory-mapped
//! println!("{} states", results.n_states());
//! # Ok::<(), formsim_api::Diagnostic>(())
//! ```
//!
//! - [`Project`]: [`open`](Project::open) reads the project file and the STL files it names;
//!   [`validate`](Project::validate) gives every [`Diagnostic`] in document order;
//!   [`mesh`](Project::mesh) gives the [`MeshPreview`]; [`prepare_run`](Project::prepare_run)
//!   and [`PreparedRun::run`], or [`run`](Project::run), run the forming operation into
//!   `runs/<timestamp>/forming.fsres`.
//! - [`Results`]: a results file, memory-mapped, with the views of formsim-results and
//!   [`nodal_thinning_percent`]; [`derived`] has formsim-results' derived variables.
//! - [`strings`]: the string table, the one place of every user-facing string (R-UX-04).
//!   Every diagnostic's cause and fix come from it, by message ID.

// A new variant of a lower crate's error must not reach a user without a message ID: every
// match over one names each variant (ADR-0011).
#![warn(
    clippy::wildcard_enum_match_arm,
    clippy::match_wildcard_for_single_variants
)]

mod diagnostic;
mod map;
mod preview;
mod project;
mod results;
mod run;
#[cfg(test)]
mod samples;
pub mod strings;

pub use diagnostic::{Diagnostic, Location, Severity};
pub use preview::MeshPreview;
pub use project::{EndTime, Project};
pub use results::{Results, nodal_thinning_percent};
pub use run::{Control, Outcome, PreparedRun, Progress, Run, RunOptions, Summary};

pub use formsim_core::id::ElemId;
/// The energies of a run, in N·mm (formsim-explicit).
pub use formsim_explicit::Energies;
/// The mesh quality report and its extremes (formsim-mesh), with the element IDs they name.
pub use formsim_mesh::{Extremes, QualityReport};
/// Derived variables that need only the results: thinning, thickness strain, element areas
/// and area-weighted nodal means (formsim-results, R-RES-03).
pub use formsim_results::derived;
/// The views of a results file and how it ends (formsim-results).
pub use formsim_results::{
    FileEnd, HistoryChunk, HistoryView, MeshView, OperationKind, OperationView, StateView, ToolView,
};
