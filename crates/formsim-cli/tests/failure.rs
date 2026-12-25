//! FS-108, criterion 3: a run that fails in the solver exits with status 1, prints the
//! diagnostic on stderr, and leaves the results readable up to the failure.

mod common;

use std::f64::consts::FRAC_1_SQRT_2;
use std::ffi::OsStr;
use std::fs;
use std::path::Path;

use formsim_api::strings::cli;
use formsim_api::{FileEnd, Results};

use common::{
    ascii_stl, box_triangles, formsim, formsim_interleaved, log_messages, names, printed_folder,
    project_folder, template_values, text, write_project,
};

/// formsim-api's project of a failing run (FS-111's `tests/failure.rs`): a 10 × 10 mm blank
/// meshed at h = 5 mm, 2 × 2 elements, every node but the centre (5, 5) clamped. A box pushes
/// the centre along (−1, −1, 0) towards (0, 0); once the centre crosses the diagonal x + y = 5
/// of element 0, after 5/√2 ≈ 3.54 mm, element 0 is no longer convex at its corner 2. The
/// stroke goes on to 5 mm, so the run cannot end before that.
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
#[ignore = "FS-108"]
fn a_solver_failure_exits_with_status_1_and_leaves_the_results_readable() {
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
    let file = write_project(&folder, INVERTING);

    let output = formsim(&[OsStr::new("run"), file.as_os_str(), OsStr::new("--quiet")]);
    let stderr = text(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    // stdout names the run folder of a run that started, also when it fails.
    let run = printed_folder(&output);
    assert_eq!(run.parent(), Some(folder.join("runs").as_path()));
    assert_eq!(names(&run), ["forming.fsres", "log.txt"]);

    // The failure, with --quiet too: its ID, cause and fix, and the results file it is in.
    let results = run.join("forming.fsres");
    let lines: Vec<&str> = stderr.lines().collect();
    assert_eq!(lines.len(), 2, "{stderr}");
    assert!(
        lines[0].starts_with("error [api.element.invalid_corner]: "),
        "{stderr}"
    );
    assert!(
        lines[0].contains("element 0 ") && lines[0].contains(". Fix: "),
        "{stderr}"
    );
    assert_eq!(lines[1], format!("  in {}", results.display()));

    // The states before the failure stay readable.
    let read = Results::open(&results).expect("the results open");
    assert_eq!(read.end(), &FileEnd::Closed);
    assert!(read.n_states() >= 2, "{} states", read.n_states());

    // The log ends with the failure.
    let log = fs::read_to_string(run.join("log.txt")).expect("the log reads");
    let messages = log_messages(&log);
    let (level, message) = messages.last().expect("the log has lines");
    assert_eq!(level, "ERROR", "{log}");
    assert!(message.contains("element 0 "), "{log}");

    // Without --quiet, stdout and stderr in one file: first the run folder, which is named
    // before the run starts, then the progress from t = 0, then the same error, and no
    // summary line.
    let (code, output) = formsim_interleaved(
        "failure-inverted-element",
        &[OsStr::new("run"), file.as_os_str()],
    );
    assert_eq!(code, Some(1), "{output}");
    let lines: Vec<&str> = output.lines().collect();
    assert!(
        lines.len() >= 4,
        "the folder, the progress, then the error: {output}"
    );
    let run = Path::new(lines[0]);
    assert_eq!(
        run.parent(),
        Some(folder.join("runs").as_path()),
        "{output}"
    );
    let (progress, error) = lines[1..].split_at(lines.len() - 3);
    assert!(
        error[0].starts_with("error [api.element.invalid_corner]: "),
        "{output}"
    );
    assert_eq!(
        error[1],
        format!("  in {}", run.join("forming.fsres").display())
    );
    let first = template_values(cli::PROGRESS.text, progress[0])
        .unwrap_or_else(|| panic!("the progress line at t = 0: {output}"));
    assert_eq!(
        (first[0].as_str(), first[2].as_str()),
        ("0.0", "0"),
        "{output}"
    );
    for line in progress {
        assert!(
            template_values(cli::PROGRESS.text, line).is_some(),
            "{line:?} in {output}"
        );
    }
}
