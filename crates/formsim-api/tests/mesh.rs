//! FS-111, criterion 3: the mesh preview gives what FS-103's and FS-105's functions give.

mod common;

use formsim_api::Project;
use formsim_core::math::{Vec2, Vec3};
use formsim_element::time_steps;
use formsim_material::Elastic;
use formsim_mesh::{Rectangle, quality};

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
