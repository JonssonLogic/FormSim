//! FS-111, criterion 6: a solver failure comes back as a diagnostic that names the element and
//! the step, and the states written before it stay readable.

mod common;

use std::f64::consts::FRAC_1_SQRT_2;
use std::fs;

use formsim_api::{Control, FileEnd, Outcome, Project, Results, RunOptions};

use common::{ascii_stl, box_triangles, project_folder, write_project};

/// A 10 × 10 mm blank meshed at h = 5 mm: 2 × 2 elements, of which element 0 has the nodes
/// (0, 0), (5, 0), (5, 5) and (0, 5). Every node but the centre (5, 5) is clamped. A box
/// pushes the centre along (−1, −1, 0) towards (0, 0); once the centre crosses the diagonal
/// x + y = 5 of element 0, after 5/√2 ≈ 3.54 mm, element 0 is no longer convex at its corner
/// 2, the centre. The stroke goes on to 5 mm, so the run cannot end before that.
const INVERTING: &str = r#"{
  "format": "formsim-project",
  "version": 0,
  "blank": {
    "shape": { "type": "rectangle", "corner": [0.0, 0.0], "width": 10.0, "height": 10.0 },
    "z": 0.0,
    "thickness": 1.0,
    "element_size": 5.0
  },
  "material": {
    "density": 7.85e-9,
    "youngs_modulus": 207000.0,
    "poissons_ratio": 0.3,
    "yield_function": { "type": "von_mises" },
    "hardening": { "type": "table", "points": [[0.0, 1.0], [1.0, 1.0]] }
  },
  "tools": [
    {
      "name": "Pusher",
      "role": "punch",
      "geometry": { "type": "stl", "file": "tools/pusher.stl", "unit": "mm" },
      "flip_normals": false,
      "motion": {
        "type": "prescribed",
        "axis": [-1.0, -1.0, 0.0],
        "stroke": 5.0,
        "speed": 2000.0,
        "ramp_time": 0.0005
      }
    }
  ],
  "boundary": { "clamp": "all" },
  "forming": {
    "hourglass": { "membrane": 0.01, "bending": 0.05, "transverse": 0.05 },
    "output_states": 20
  }
}"#;

#[test]
fn an_element_that_inverts_is_named_with_its_step_and_the_states_before_stay_readable() {
    let folder = project_folder("failure-inverted-element");
    // A 2 mm cube turned 45° about z, whose face towards the centre node (5, 5, 0) lies
    // 0.6 mm from it, 0.1 mm beyond half the blank's thickness.
    let u = [FRAC_1_SQRT_2, FRAC_1_SQRT_2, 0.0];
    let w = [-FRAC_1_SQRT_2, FRAC_1_SQRT_2, 0.0];
    let offset = 1.0 + 0.6;
    let centre = [5.0 + offset * u[0], 5.0 + offset * u[1], 0.0];
    fs::write(
        folder.join("tools/pusher.stl"),
        ascii_stl(&box_triangles(centre, u, w, [0.0, 0.0, 1.0])),
    )
    .expect("the pusher is written");
    let project = Project::open(write_project(&folder, INVERTING)).expect("the project opens");
    assert_eq!(project.validate(), Vec::new());

    let run = project
        .run(&RunOptions::with_threads(2), |_| Control::Continue)
        .expect("the run starts");
    assert_eq!(run.outcome(), Outcome::Failed);
    assert_eq!(run.summary(), None);
    // One error: the solver's, not repeated by the results file's finish.
    let errors: Vec<_> = run.diagnostics().iter().filter(|d| d.is_error()).collect();
    assert_eq!(errors.len(), 1, "{errors:?}");
    let failure = errors[0];
    assert_eq!(failure.id, "api.element.invalid_corner", "{failure}");
    // In the results file, whose states end before the failure.
    assert_eq!(
        failure.location.file.as_deref(),
        Some(run.forming_results()),
        "{failure:?}"
    );
    assert_eq!(failure.location.element, Some(0), "{failure}");
    let step = failure.location.step.expect("the failure's step");
    assert!(step > 0);
    assert!(failure.location.time.is_some());
    assert!(
        failure.cause.contains(&format!("in step {step} ")),
        "{failure}"
    );
    assert!(failure.cause.contains("element 0 "), "{failure}");
    assert!(failure.cause.contains("corner 2 "), "{failure}");

    let results = Results::open(run.forming_results()).expect("the results open");
    assert_eq!(results.end(), &FileEnd::Closed);
    assert!(results.n_states() >= 2, "{} states", results.n_states());
    let last = results
        .state(results.n_states() - 1)
        .expect("the last state");
    assert!(last.time < failure.location.time.unwrap_or_default());
}
