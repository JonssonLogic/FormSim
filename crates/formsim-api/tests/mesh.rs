//! FS-111, criterion 3: the mesh preview gives what FS-103's and FS-105's functions give.

mod common;

use formsim_api::Project;
use formsim_core::math::{Vec2, Vec3};
use formsim_element::time_steps;
use formsim_material::Elastic;
use formsim_mesh::{Circle, Rectangle, quality};
use formsim_model::Forming;

use common::{fixture, fixture_with};

#[test]
fn the_preview_is_what_the_mesher_and_the_element_give() {
    let project = Project::open(fixture("mesh-preview")).expect("the fixture opens");
    let preview = project.mesh().expect("the fixture meshes");

    // The fixture's blank and material, called directly.
    let mesh = Rectangle {
        corner: Vec2::new(-5.0, -5.0),
        width: 10.0,
        height: 10.0,
    }
    .mesh(0.0, 2.5)
    .expect("the blank meshes");
    let report = quality(&mesh, Vec3::z(), 2.5).expect("the mesh has elements");
    let elastic = Elastic::new(207000.0, 0.3).expect("the elastic constants are valid");
    let mut steps = vec![0.0; mesh.elements.len()];
    time_steps(&mesh.nodes, &mesh.elements, &elastic, 7.85e-9, &mut steps);
    let smallest = steps.iter().copied().fold(f64::INFINITY, f64::min);

    // 10 mm / 2.5 mm = 4 elements along each side.
    assert_eq!(preview.elements.len(), 16);
    assert_eq!(preview.nodes.len(), 25);
    assert_eq!(preview.elements.len(), mesh.elements.len());
    assert_eq!(preview.nodes.len(), mesh.nodes.len());
    let nodes: Vec<[f64; 3]> = mesh.nodes.iter().map(|x| [x.x, x.y, x.z]).collect();
    let elements: Vec<[u32; 4]> = mesh.elements.iter().map(|e| e.map(|n| n.0)).collect();
    assert_eq!(preview.nodes, nodes);
    assert_eq!(preview.elements, elements);
    assert_eq!(preview.quality, report);
    assert_eq!(preview.quality.invalid_elements, 0);
    assert_eq!(preview.time_step.to_bits(), (0.9 * smallest).to_bits());
    assert!(preview.time_step > 0.0);
}

#[test]
fn the_preview_takes_the_smallest_element_time_step_and_the_projects_factor() {
    // A circle's elements differ in size, so their time steps differ; and a factor that is
    // not the default.
    let file = fixture_with("mesh-preview-circle", |json| {
        json.replace(
            r#"{ "type": "rectangle", "corner": [-5.0, -5.0], "width": 10.0, "height": 10.0 }"#,
            r#"{ "type": "circle", "centre": [0.0, 0.0], "radius": 5.0 }"#,
        )
        .replace("\"time_step_factor\": 0.9", "\"time_step_factor\": 0.75")
    });
    let project = Project::open(file).expect("the project opens");
    assert_eq!(project.validate(), Vec::new());
    let preview = project.mesh().expect("the circle meshes");

    let mesh = Circle {
        centre: Vec2::new(0.0, 0.0),
        radius: 5.0,
    }
    .mesh(0.0, 2.5)
    .expect("the blank meshes");
    let report = quality(&mesh, Vec3::z(), 2.5).expect("the mesh has elements");
    let elastic = Elastic::new(207000.0, 0.3).expect("the elastic constants are valid");
    let mut steps = vec![0.0; mesh.elements.len()];
    time_steps(&mesh.nodes, &mesh.elements, &elastic, 7.85e-9, &mut steps);
    let smallest = steps.iter().copied().fold(f64::INFINITY, f64::min);
    let largest = steps.iter().copied().fold(0.0, f64::max);
    // The premise of the test: the time steps differ, and 0.75 is not the default factor.
    assert!(smallest < largest, "{smallest} and {largest}");
    assert_ne!(Forming::DEFAULT_TIME_STEP_FACTOR, 0.75);

    let nodes: Vec<[f64; 3]> = mesh.nodes.iter().map(|x| [x.x, x.y, x.z]).collect();
    let elements: Vec<[u32; 4]> = mesh.elements.iter().map(|e| e.map(|n| n.0)).collect();
    assert_eq!(preview.nodes, nodes);
    assert_eq!(preview.elements, elements);
    assert_eq!(preview.quality, report);
    assert_eq!(preview.time_step.to_bits(), (0.75 * smallest).to_bits());
}

#[test]
fn the_preview_refuses_a_first_time_step_that_the_run_refuses() {
    // 1e-320 passes the project's rule (above 0, at most 1), but 1e-320 times Δte is 0 in
    // f64, so the time would not advance.
    let file = fixture_with("mesh-subnormal-step", |json| {
        json.replace("\"time_step_factor\": 0.9", "\"time_step_factor\": 1e-320")
    });
    let project = Project::open(&file).expect("the project opens");
    assert_eq!(project.validate(), Vec::new());
    let errors = project.mesh().expect_err("no time step");
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].id, "api.setup.first_time_step");
    assert_eq!(
        errors[0].location.field.as_deref(),
        Some("/forming/time_step_factor")
    );
    assert_eq!(errors[0].location.file.as_deref(), Some(file.as_path()));
    // The run refuses it with the same diagnostic.
    let refused = project
        .prepare_run(&formsim_api::RunOptions::with_threads(1))
        .expect_err("no run");
    assert_eq!(refused, errors);
}

#[test]
fn the_preview_refuses_a_blank_with_a_problem_and_ignores_the_tools() {
    let broken_blank = fixture_with("mesh-broken-blank", |json| {
        json.replace("\"element_size\": 2.5", "\"element_size\": 0.0")
    });
    let errors = Project::open(broken_blank)
        .expect("the project opens")
        .mesh()
        .expect_err("no mesh without an element size");
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].id, "api.problem.element_size_not_positive");

    // A tool's problem stops a run, not the preview.
    let broken_tool = fixture_with("mesh-broken-tool", |json| {
        json.replace("\"stroke\": 0.5", "\"stroke\": 0.0")
    });
    let project = Project::open(broken_tool).expect("the project opens");
    assert!(!project.validate().is_empty());
    assert!(project.mesh().is_ok());
}

#[test]
fn a_mesh_with_too_many_nodes_is_a_diagnostic() {
    let tiny = fixture_with("mesh-too-many-nodes", |json| {
        json.replace("\"element_size\": 2.5", "\"element_size\": 1e-6")
    });
    let errors = Project::open(tiny)
        .expect("the project opens")
        .mesh()
        .expect_err("10 mm at h = 1e-6 mm has 1e14 nodes");
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].id, "api.mesh.too_many_nodes");
    assert_eq!(
        errors[0].location.field.as_deref(),
        Some("/blank/element_size")
    );
}
