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
    /// with more nodes than FormSim can number; and a time-step estimate that a run refuses:
    /// an element whose Δte is not a finite number above 0, or a first time step that is not
    /// a normal number above 0.
    pub fn mesh(&self) -> Result<MeshPreview, Vec<Diagnostic>> {
        let errors = self.errors_at(PREVIEW_FIELDS);
        if !errors.is_empty() {
            return Err(errors);
        }
        let mesh = self.blank_mesh().map_err(|error| vec![error])?;
        let report = self.quality(&mesh).map_err(|error| vec![error])?;
        let time_step = self
            .time_step(&mesh, &report)
            .map_err(|error| vec![error.in_file(&self.file)])?;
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
            .ok_or_else(|| map::setup_error(&SetupError::NoElements, &[]).in_file(&self.file))
    }

    /// The first time step: the time-step factor times the smallest Δte of the mesh, which
    /// has the quality report `report`; refused as a run refuses it (formsim-explicit's
    /// setup checks).
    fn time_step(&self, mesh: &QuadMesh, report: &QualityReport) -> Result<f64, Diagnostic> {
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
            // An inverted or degenerate element explains it, as a run would say.
            if report.invalid_elements > 0 {
                return Err(crate::run::invalid_elements(report));
            }
            let error = SetupError::ElementTimeStep {
                element: ElemId::new(u32::try_from(element).unwrap_or(u32::MAX)),
                time_step: steps[element],
            };
            return Err(map::setup_error(&error, &[]));
        }
        let smallest = steps.iter().copied().fold(f64::INFINITY, f64::min);
        let factor = self.model.forming.time_step_factor;
        let time_step = factor * smallest;
        // A first step that is 0 or subnormal does not advance the time (formsim-explicit's
        // rule for the first time step).
        if !(time_step.is_normal() && time_step > 0.0) {
            let error = SetupError::FirstTimeStep {
                factor,
                smallest,
                time_step,
            };
            return Err(map::setup_error(&error, &[]));
        }
        Ok(time_step)
    }
}

#[cfg(test)]
mod tests {
    use formsim_core::id::NodeId;
    use formsim_model as model;

    use super::*;

    /// A project that passes every rule, its tools not read.
    fn project() -> Project {
        let json = r#"{
          "format": "formsim-project",
          "version": 0,
          "blank": {
            "shape": { "type": "rectangle", "corner": [0.0, 0.0], "width": 2.0, "height": 1.0 },
            "z": 0.0,
            "thickness": 1.0,
            "element_size": 1.0
          },
          "material": {
            "density": 7.85e-9,
            "youngs_modulus": 207000.0,
            "poissons_ratio": 0.3,
            "yield_function": { "type": "von_mises" },
            "hardening": { "type": "table", "points": [[0.0, 300.0], [0.2, 480.0]] }
          },
          "tools": [
            {
              "name": "Die",
              "role": "die",
              "geometry": { "type": "stl", "file": "die.stl", "unit": "mm" },
              "flip_normals": false,
              "motion": { "type": "fixed" }
            }
          ],
          "boundary": { "clamp": "all" },
          "forming": { "end_time": 0.001 }
        }"#;
        Project {
            file: "formsim-project.json".into(),
            folder: std::path::PathBuf::new(),
            model: model::Project::from_json(json).expect("the project reads"),
            tools: Vec::new(),
        }
    }

    #[test]
    fn a_degenerate_element_is_named_as_an_invalid_element() {
        let project = project();
        // Two elements, the second with its four nodes on one line: no area, so its Δte is
        // not a number above 0.
        let v = |x: f64, y: f64| Vec3::new(x, y, 0.0);
        let mesh = QuadMesh {
            nodes: vec![
                v(0.0, 0.0),
                v(1.0, 0.0),
                v(1.0, 1.0),
                v(0.0, 1.0),
                v(2.0, 0.0),
                v(3.0, 0.0),
                v(4.0, 0.0),
                v(5.0, 0.0),
            ],
            elements: vec![[0, 1, 2, 3].map(NodeId::new), [4, 5, 6, 7].map(NodeId::new)],
        };
        let report = project.quality(&mesh).expect("the mesh has elements");
        assert_eq!(report.invalid_elements, 1);
        let error = project
            .time_step(&mesh, &report)
            .expect_err("no time step from a degenerate element");
        assert_eq!(error.id, "api.mesh.invalid_elements", "{error}");
        assert_eq!(error.location.element, Some(1));
    }
}
