//! The mesh preview: the blank's mesh, its quality report and the time-step estimate, before
//! a run.

use formsim_core::id::ElemId;
use formsim_core::math::Vec3;
use formsim_element::time_steps;
use formsim_explicit::SetupError;
use formsim_mesh::{QuadMesh, QualityReport, quality};

use crate::diagnostic::Diagnostic;
use crate::map;
use crate::project::Project;

/// The project fields that the preview uses: a problem at one of them, or in it, stops it.
const PREVIEW_FIELDS: &[&str] = &[
    "/blank",
    "/material/density",
    "/material/youngs_modulus",
    "/material/poissons_ratio",
    "/forming/time_step_factor",
];

/// The blank's mesh before a run, with its quality report and the time-step estimate.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MeshPreview {
    /// The nodes' positions, in mm: one per node, so their number is the node count.
    pub nodes: Vec<[f64; 3]>,
    /// The elements, four node indices each, counted from 0 and counterclockwise about +Z:
    /// one per element, so their number is the element count.
    pub elements: Vec<[u32; 4]>,
    /// FS-103's quality report, for the blank's normal +Z and the project's element size.
    pub quality: QualityReport,
    /// The time-step estimate, in s: the project's time-step factor times the smallest
    /// element time step Δte at the initial geometry (FS-105's `time_steps`), the first time
    /// step of a run.
    pub time_step: f64,
}

impl Project {
    /// The blank's mesh (FS-103), its quality report and the time-step estimate.
    ///
    /// Runs FS-105's `time_steps` on the current rayon pool: the global pool, unless the
    /// caller runs it inside one of its own. The estimate does not depend on the number of
    /// threads.
    ///
    /// # Errors
    ///
    /// The project's errors at the fields that the preview uses (the blank, the density, the
    /// elastic constants and the time-step factor), or the blank's mesh error, such as a mesh
    /// with more nodes than FormSim can number, or an element whose Δte is not a finite
    /// number above 0.
    pub fn mesh(&self) -> Result<MeshPreview, Vec<Diagnostic>> {
        let errors = self.errors_at(PREVIEW_FIELDS);
        if !errors.is_empty() {
            return Err(errors);
        }
        let mesh = self.blank_mesh().map_err(|error| vec![error])?;
        let report = self.quality(&mesh).map_err(|error| vec![error])?;
        let time_step = self.time_step(&mesh).map_err(|error| vec![error])?;
        Ok(MeshPreview {
            nodes: mesh.nodes.iter().map(|x| [x.x, x.y, x.z]).collect(),
            elements: mesh.elements.iter().map(|e| e.map(|node| node.0)).collect(),
            quality: report,
            time_step,
        })
    }

    /// The quality report of the blank's mesh, which lies in a plane z = z0.
    pub(crate) fn quality(&self, mesh: &QuadMesh) -> Result<QualityReport, Diagnostic> {
        quality(mesh, Vec3::z(), self.model.blank.element_size)
            .ok_or_else(|| map::setup_error(&SetupError::NoElements, &[]))
    }

    /// The first time step: the time-step factor times the smallest Δte of the mesh.
    fn time_step(&self, mesh: &QuadMesh) -> Result<f64, Diagnostic> {
        let elastic = self.elastic()?;
        let mut steps = vec![0.0; mesh.elements.len()];
        time_steps(
            &mesh.nodes,
            &mesh.elements,
            &elastic,
            self.model.material.density,
            &mut steps,
        );
        // time_steps leaves the check to its caller: NaN and 0 mark degenerate elements, and
        // an infinite or zero wave speed gives 0 or infinity everywhere.
        let invalid = steps.iter().position(|dt| !(dt.is_finite() && *dt > 0.0));
        if let Some(element) = invalid {
            let error = SetupError::ElementTimeStep {
                element: ElemId::new(u32::try_from(element).unwrap_or(u32::MAX)),
                time_step: steps[element],
            };
            return Err(map::setup_error(&error, &[]));
        }
        let smallest = steps.iter().copied().fold(f64::INFINITY, f64::min);
        Ok(self.model.forming.time_step_factor * smallest)
    }
}
