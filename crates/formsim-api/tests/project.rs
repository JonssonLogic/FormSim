//! FS-111, criterion 1: opening and validating projects, with their STL files.

mod common;

use std::fs;

use formsim_api::{Diagnostic, EndTime, Project, Severity};

use common::{FIXTURE, FIXTURE_END_TIME, fixture, fixture_with, project_folder, write_project};

/// The field and the message ID of each diagnostic, in order.
fn fields_and_ids(diagnostics: &[Diagnostic]) -> Vec<(&str, &str)> {
    diagnostics
        .iter()
        .map(|d| (d.location.field.as_deref().unwrap_or_default(), d.id))
        .collect()
}

/// Every diagnostic has a message ID of the API section, a cause and a fix.
fn assert_complete(diagnostics: &[Diagnostic]) {
    for diagnostic in diagnostics {
        assert!(diagnostic.id.starts_with("api."), "{diagnostic:?}");
        assert!(
            formsim_api::strings::api::ENTRIES
                .iter()
                .any(|entry| entry.id == diagnostic.id),
            "{} is not in the string table",
            diagnostic.id
        );
        assert!(!diagnostic.cause.is_empty(), "{diagnostic:?}");
        assert!(!diagnostic.fix.is_empty(), "{diagnostic:?}");
    }
}

#[test]
fn the_fixture_opens_without_diagnostics() {
    let file = fixture("fixture-opens");
    let project = Project::open(&file).expect("the fixture opens");
    assert_eq!(project.validate(), Vec::<Diagnostic>::new());
    assert_eq!(project.file(), file);
    assert_eq!(project.folder(), file.parent().expect("the project folder"));
    assert_eq!(
        project.end_time(),
        EndTime::EndOfLastMotion(Some(FIXTURE_END_TIME))
    );
    // A project folder opens its formsim-project.json.
    let by_folder = Project::open(project.folder()).expect("the folder opens");
    assert_eq!(by_folder.file(), file);
    assert_eq!(by_folder.validate(), Vec::<Diagnostic>::new());
}

#[test]
fn a_missing_and_an_unparsable_stl_file_give_one_diagnostic_each() {
    let file = fixture("fixture-bad-stl");
    let folder = file.parent().expect("the project folder");
    fs::remove_file(folder.join("tools/punch.stl")).expect("the punch is removed");
    fs::write(
        folder.join("tools/die.stl"),
        "solid die\n  facet normal 0 0 1\n",
    )
    .expect("written");
    let project = Project::open(&file).expect("the project opens without its tools");
    let diagnostics = project.validate();
    assert_eq!(
        fields_and_ids(&diagnostics),
        [
            ("/tools/0/geometry/file", "api.stl.not_found"),
            ("/tools/1/geometry/file", "api.stl.parse"),
        ]
    );
    assert_complete(&diagnostics);
    assert_eq!(diagnostics[0].location.tool, Some(0));
    assert_eq!(diagnostics[1].location.tool, Some(1));
    assert_eq!(
        diagnostics[0].location.file.as_deref(),
        Some(folder.join("tools/punch.stl").as_path())
    );
    assert!(
        diagnostics[0].cause.contains("tools/punch.stl"),
        "{}",
        diagnostics[0]
    );
    // The parse error's line is in its location too.
    let line = diagnostics[1]
        .location
        .line
        .expect("the parse error's line");
    assert!(
        diagnostics[1].cause.contains(&format!("line {line} ")),
        "{}",
        diagnostics[1]
    );
    // The project cannot run, but its mesh does not need the tools.
    assert!(project.mesh().is_ok());
}

#[test]
fn absolute_paths_and_backslashes_are_refused() {
    let file = fixture_with("fixture-paths", |json| {
        json.replace("tools/punch.stl", "/tools/punch.stl")
            .replace("tools/die.stl", "tools\\\\die.stl")
    });
    let project = Project::open(&file).expect("the project opens");
    let diagnostics = project.validate();
    assert_eq!(
        fields_and_ids(&diagnostics),
        [
            ("/tools/0/geometry/file", "api.project.stl_path_absolute"),
            ("/tools/1/geometry/file", "api.project.stl_path_backslash"),
        ]
    );
    assert_complete(&diagnostics);
}

#[test]
fn parent_folders_and_empty_paths_are_refused() {
    let file = fixture_with("fixture-parent-paths", |json| {
        json.replace("tools/punch.stl", "tools/../../punch.stl")
            .replace("tools/die.stl", "")
    });
    // The punch's path names a file that exists, one folder up from the project folder.
    let folder = file.parent().expect("the project folder");
    let outside = folder.parent().expect("the folder above").join("punch.stl");
    fs::write(&outside, common::punch_stl()).expect("the punch is written outside");
    let project = Project::open(&file).expect("the project opens");
    let diagnostics = project.validate();
    assert_eq!(
        fields_and_ids(&diagnostics),
        [
            ("/tools/0/geometry/file", "api.project.stl_path_parent"),
            ("/tools/1/geometry/file", "api.project.stl_path_empty"),
        ]
    );
    assert_complete(&diagnostics);
    assert!(diagnostics.iter().all(Diagnostic::is_error));
    assert_eq!(diagnostics[0].location.tool, Some(0));
    assert!(
        diagnostics[0].cause.contains("tools/../../punch.stl"),
        "{}",
        diagnostics[0]
    );
}

#[test]
fn a_density_in_kg_per_m3_is_an_error_that_stops_the_preview_and_the_run() {
    // The owner's decision on ADR-0011: refused, not a warning.
    let file = fixture_with("fixture-density", |json| json.replace("7.85e-9", "7850.0"));
    let project = Project::open(&file).expect("the project opens");
    let diagnostics = project.validate();
    assert_eq!(
        fields_and_ids(&diagnostics),
        [("/material/density", "api.project.density_units")]
    );
    assert_eq!(diagnostics[0].severity, Severity::Error);
    assert_eq!(
        diagnostics[0].location.file.as_deref(),
        Some(file.as_path())
    );
    assert!(
        diagnostics[0].cause.contains("7850.0"),
        "{}",
        diagnostics[0]
    );
    assert!(diagnostics[0].fix.contains("7.85e-9"), "{}", diagnostics[0]);
    assert_complete(&diagnostics);
    assert_eq!(project.mesh().expect_err("no preview"), diagnostics);
    let refused = project
        .prepare_run(&formsim_api::RunOptions::with_threads(1))
        .expect_err("no run");
    assert_eq!(refused, diagnostics);
    assert!(!project.folder().join("runs").exists());
}

/// Project A: a rectangle, a table, three tools and the forming settings, with a problem in
/// as many fields as can have one at once.
const PROJECT_A: &str = r#"{
  "format": "formsim-project",
  "version": 0,
  "blank": {
    "shape": { "type": "rectangle", "corner": [0.0, 0.0], "width": 0.0, "height": -1.0 },
    "z": 0.0,
    "thickness": 0.0,
    "element_size": 0.0
  },
  "material": {
    "density": 0.0,
    "youngs_modulus": -1.0,
    "poissons_ratio": 0.5,
    "yield_function": { "type": "von_mises" },
    "hardening": {
      "type": "table",
      "points": [[0.0, 300.0], [0.0, 200.0], [0.1, -1.0], [0.2, 100.0]]
    }
  },
  "tools": [
    {
      "name": "Punch",
      "role": "punch",
      "geometry": { "type": "stl", "file": "tools/box.stl", "unit": "mm" },
      "flip_normals": false,
      "motion": {
        "type": "prescribed",
        "axis": [0.0, 0.0, 0.0],
        "stroke": 0.0,
        "speed": 0.0,
        "ramp_time": -1.0
      }
    },
    {
      "name": "Punch",
      "role": "die",
      "geometry": { "type": "stl", "file": "tools/box.stl", "unit": "mm" },
      "flip_normals": true,
      "motion": {
        "type": "prescribed",
        "axis": [0.0, 0.0, 1.0],
        "stroke": 1.0,
        "speed": 2000.0,
        "ramp_time": 0.001
      }
    },
    {
      "name": "Holder",
      "role": "blankholder",
      "geometry": { "type": "stl", "file": "tools/box.stl", "unit": "inch" },
      "flip_normals": false,
      "motion": {
        "type": "prescribed",
        "axis": [0.0, 0.0, -1.0],
        "stroke": 1e300,
        "speed": 1e-300,
        "ramp_time": 0.0
      }
    }
  ],
  "boundary": { "clamp": "none" },
  "forming": {
    "end_time": 0.0,
    "time_step_factor": 1.5,
    "thickness_integration_points": 2,
    "hourglass": { "membrane": 0.0, "bending": 0.2, "transverse": -1.0 },
    "output_states": 0
  }
}"#;

/// Project B: a circle and Swift's law, with one fixed tool, so that the end of the last
/// motion is no end.
const PROJECT_B: &str = r#"{
  "format": "formsim-project",
  "version": 0,
  "blank": {
    "shape": { "type": "circle", "centre": [0.0, 0.0], "radius": 0.0 },
    "z": 0.0,
    "thickness": 1.0,
    "element_size": 1.0
  },
  "material": {
    "density": 7.85e-9,
    "youngs_modulus": 207000.0,
    "poissons_ratio": 0.3,
    "yield_function": { "type": "von_mises" },
    "hardening": { "type": "swift", "k": 0.0, "eps0": 0.0, "n": 1.0 }
  },
  "tools": [
    {
      "name": "Die",
      "role": "die",
      "geometry": { "type": "stl", "file": "tools/box.stl", "unit": "mm" },
      "flip_normals": false,
      "motion": { "type": "fixed" }
    }
  ],
  "boundary": { "clamp": "translations" }
}"#;

/// Project C: no tools, and a table of one point.
const PROJECT_C: &str = r#"{
  "format": "formsim-project",
  "version": 0,
  "blank": {
    "shape": { "type": "circle", "centre": [0.0, 0.0], "radius": 10.0 },
    "z": 0.0,
    "thickness": 1.0,
    "element_size": 1.0
  },
  "material": {
    "density": 7.85e-9,
    "youngs_modulus": 207000.0,
    "poissons_ratio": 0.3,
    "yield_function": { "type": "von_mises" },
    "hardening": { "type": "table", "points": [[0.1, 300.0]] }
  },
  "tools": [],
  "boundary": { "clamp": "all" }
}"#;

/// Opens `json` in the project folder `name`, with a box for its tools.
fn open(name: &str, json: &str) -> Project {
    let folder = project_folder(name);
    fs::write(
        folder.join("tools/box.stl"),
        common::ascii_stl(&common::aligned_box([0.0, 0.0, 1.0], [1.0, 1.0, 2.0])),
    )
    .expect("the box is written");
    Project::open(write_project(&folder, json)).expect("the project opens")
}

#[test]
fn every_rule_of_the_project_gives_one_diagnostic_in_document_order() {
    let a = open("problems-a", PROJECT_A).validate();
    assert_eq!(
        fields_and_ids(&a),
        [
            ("/blank/shape/width", "api.problem.blank_size_not_positive"),
            ("/blank/shape/height", "api.problem.blank_size_not_positive"),
            ("/blank/thickness", "api.problem.thickness_not_positive"),
            (
                "/blank/element_size",
                "api.problem.element_size_not_positive"
            ),
            ("/material/density", "api.problem.density_not_positive"),
            (
                "/material/youngs_modulus",
                "api.problem.youngs_modulus_not_positive"
            ),
            (
                "/material/poissons_ratio",
                "api.problem.poissons_ratio_out_of_range"
            ),
            (
                "/material/hardening/points/1/0",
                "api.problem.plastic_strain_not_increasing"
            ),
            (
                "/material/hardening/points/1/1",
                "api.problem.yield_stress_decreasing"
            ),
            (
                "/material/hardening/points/2/1",
                "api.problem.yield_stress_not_positive"
            ),
            ("/tools/0/motion/axis", "api.problem.zero_axis"),
            ("/tools/0/motion/stroke", "api.problem.stroke_not_positive"),
            ("/tools/0/motion/speed", "api.problem.speed_not_positive"),
            (
                "/tools/0/motion/ramp_time",
                "api.problem.ramp_time_negative"
            ),
            ("/tools/1/name", "api.problem.duplicate_tool_name"),
            (
                "/tools/1/motion/ramp_time",
                "api.problem.stroke_shorter_than_ramps"
            ),
            ("/tools/2/motion", "api.problem.motion_end_out_of_range"),
            ("/forming/end_time", "api.problem.end_time_not_positive"),
            (
                "/forming/time_step_factor",
                "api.problem.time_step_factor_out_of_range"
            ),
            (
                "/forming/thickness_integration_points",
                "api.problem.integration_points_out_of_range"
            ),
            (
                "/forming/hourglass/membrane",
                "api.problem.hourglass_coefficient_out_of_range"
            ),
            (
                "/forming/hourglass/bending",
                "api.problem.hourglass_coefficient_out_of_range"
            ),
            (
                "/forming/hourglass/transverse",
                "api.problem.hourglass_coefficient_out_of_range"
            ),
            ("/forming/output_states", "api.problem.no_output_states"),
        ]
    );
    let b = open("problems-b", PROJECT_B).validate();
    assert_eq!(
        fields_and_ids(&b),
        [
            ("/blank/shape/radius", "api.problem.blank_size_not_positive"),
            ("/material/hardening/k", "api.problem.swift_k_not_positive"),
            (
                "/material/hardening/eps0",
                "api.problem.swift_eps0_not_positive"
            ),
            (
                "/material/hardening/n",
                "api.problem.swift_exponent_out_of_range"
            ),
            ("/forming/end_time", "api.problem.end_time_required"),
        ]
    );
    let c = open("problems-c", PROJECT_C).validate();
    assert_eq!(
        fields_and_ids(&c),
        [
            (
                "/material/hardening/points",
                "api.problem.too_few_table_points"
            ),
            (
                "/material/hardening/points/0/0",
                "api.problem.first_plastic_strain_not_zero"
            ),
            ("/tools", "api.problem.no_tools"),
            ("/forming/end_time", "api.problem.end_time_required"),
        ]
    );
    for diagnostics in [&a, &b, &c] {
        assert_complete(diagnostics);
        assert!(diagnostics.iter().all(Diagnostic::is_error));
    }
    // The causes name the values involved.
    assert!(
        a[0].cause.contains("width W") && a[0].cause.contains("0.0"),
        "{}",
        a[0]
    );
    assert!(
        a[14].cause.contains("\"Punch\"") && a[14].cause.contains("/tools/0"),
        "{}",
        a[14]
    );
    assert_eq!(a[14].location.tool, Some(1));
    assert_eq!(
        a[0].to_string(),
        format!("/blank/shape/width: {}. Fix: {}", a[0].cause, a[0].fix)
    );
}

#[test]
fn a_project_file_that_cannot_be_read_is_a_diagnostic() {
    let folder = project_folder("unreadable");
    let missing = Project::open(folder.join("formsim-project.json")).expect_err("no file");
    assert_eq!(missing.id, "api.project.not_found");
    let in_empty_folder = Project::open(&folder).expect_err("no project file in the folder");
    assert_eq!(in_empty_folder.id, "api.project.not_found");

    let file = write_project(&folder, "");
    fs::write(&file, [0xff_u8, 0xfe, 0x00]).expect("written");
    assert_eq!(
        Project::open(&file).expect_err("not UTF-8").id,
        "api.project.not_utf8"
    );

    fs::write(
        &file,
        "{\n  \"format\": \"formsim-project\",\n  \"version\": 0,\n}",
    )
    .expect("w");
    let syntax = Project::open(&file).expect_err("not JSON");
    assert_eq!(syntax.id, "api.read.syntax");
    assert_eq!(syntax.location.line, Some(4));
    assert_eq!(syntax.location.file.as_deref(), Some(file.as_path()));

    fs::write(&file, FIXTURE.replace("\"thickness\": 1.0,", "")).expect("written");
    let missing_field = Project::open(&file).expect_err("no thickness");
    assert_eq!(missing_field.id, "api.read.missing_field");
    assert_eq!(
        missing_field.location.field.as_deref(),
        Some("/blank/thickness")
    );
}
