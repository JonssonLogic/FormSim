//! The derived variables (AC #9, R-RES-03): thinning, thickness strain, element areas and
//! area-weighted nodal means. The reference values are those of the task and closed forms.

mod common;

use common::{SharedBuffer, file_with};
use formsim_results::{
    Header, MeshRecord, OperationKind, OperationRecord, Results, ResultsWriter, StateRecord,
    element_areas, nodal_mean, thickness_strain, thinning,
};

/// Two f32 ulps at 0.2 and at ln 0.8 (AC #9).
const TOLERANCE: f64 = 3e-8;

#[test]
fn thinning_and_thickness_strain_of_2_5_mm_thinned_to_2_mm() {
    let (t0, t) = ([2.5_f32], [2.0_f32]);
    let mut out = [f32::NAN];
    thinning(&t0, &t, &mut out);
    assert!(
        (f64::from(out[0]) - 0.2).abs() <= TOLERANCE,
        "thinning {}",
        out[0]
    );
    thickness_strain(&t0, &t, &mut out);
    assert!(
        (f64::from(out[0]) - -0.2231435513).abs() <= TOLERANCE,
        "thickness strain {}",
        out[0]
    );
}

#[test]
fn thickening_gives_negative_thinning_and_positive_thickness_strain() {
    // t0 = 2 mm thickened to 2.5 mm: (2 − 2.5)/2 = −0.25 exactly, ln 1.25 = −ln 0.8.
    let (t0, t) = ([2.0_f32, 1.5, 0.75], [2.5_f32, 1.5, 0.75]);
    let mut out = [f32::NAN; 3];
    thinning(&t0, &t, &mut out);
    assert_eq!(out, [-0.25, 0.0, 0.0]);
    thickness_strain(&t0, &t, &mut out);
    assert!(
        (f64::from(out[0]) - 0.2231435513).abs() <= TOLERANCE,
        "{}",
        out[0]
    );
    assert_eq!(out[1..], [0.0, 0.0], "no change in thickness, no strain");
}

#[test]
fn empty_inputs_give_empty_outputs() {
    let mut out: [f32; 0] = [];
    thinning(&[], &[], &mut out);
    thickness_strain(&[], &[], &mut out);
    element_areas(&[], &[], &mut out);
    nodal_mean(&[], &[], &[], &mut out);
}

#[test]
#[should_panic(expected = "thicknesses")]
fn thinning_of_slices_of_different_lengths_panics() {
    thinning(&[1.0, 2.0], &[1.0], &mut [0.0; 2]);
}

#[test]
fn the_area_of_a_3_by_2_rectangle_is_6_exactly() {
    let nodes = [
        [0.0, 0.0, 0.0],
        [3.0, 0.0, 0.0],
        [3.0, 2.0, 0.0],
        [0.0, 2.0, 0.0],
    ];
    let mut out = [f32::NAN; 2];
    // Counterclockwise and clockwise: the area has no sign.
    element_areas(&nodes, &[[0, 1, 2, 3], [0, 3, 2, 1]], &mut out);
    assert_eq!(out, [6.0, 6.0]);
}

#[test]
fn the_area_of_a_tilted_rectangle_comes_from_its_diagonals() {
    // Sides 5 (from (0,0,0) to (3,0,4)) and 2: the diagonals' cross product is (−16, 0, 12),
    // of length 20.
    let nodes = [
        [0.0, 0.0, 0.0],
        [3.0, 0.0, 4.0],
        [3.0, 2.0, 4.0],
        [0.0, 2.0, 0.0],
    ];
    let mut out = [f32::NAN];
    element_areas(&nodes, &[[0, 1, 2, 3]], &mut out);
    assert_eq!(out, [10.0]);
}

#[test]
fn the_area_of_a_trapezoid_is_7_exactly() {
    // Parallel sides 4 and 3, 2 apart: (4 + 3)/2 · 2 = 7. A trapezoid is no parallelogram, so
    // the area of two adjacent edges, |(x2 − x1) × (x4 − x1)| = 8, does not pass for it.
    let nodes = [
        [0.0, 0.0, 0.0],
        [4.0, 0.0, 0.0],
        [3.0, 2.0, 0.0],
        [0.0, 2.0, 0.0],
    ];
    let mut out = [f32::NAN];
    element_areas(&nodes, &[[0, 1, 2, 3]], &mut out);
    assert_eq!(out, [7.0]);
}

#[test]
fn the_area_of_a_triangle_stored_with_its_last_node_repeated_is_3_exactly() {
    // Legs 3 and 2: 3 · 2/2 = 3, half the area of two adjacent edges.
    let nodes = [[0.0, 0.0, 0.0], [3.0, 0.0, 0.0], [0.0, 2.0, 0.0]];
    let mut out = [f32::NAN];
    element_areas(&nodes, &[[0, 1, 2, 2]], &mut out);
    assert_eq!(out, [3.0]);
}

#[test]
#[should_panic(expected = "node 4")]
fn an_element_that_names_a_missing_node_panics() {
    let nodes = [
        [0.0, 0.0, 0.0],
        [3.0, 0.0, 0.0],
        [3.0, 2.0, 0.0],
        [0.0, 2.0, 0.0],
    ];
    element_areas(&nodes, &[[0, 1, 2, 4]], &mut [0.0]);
}

/// Two elements side by side, sharing nodes 1 and 4:
///
/// ```text
/// 3 --- 4 --- 5
/// |  0  |  1  |
/// 0 --- 1 --- 2
/// ```
const TWO_ELEMENTS: [[u32; 4]; 2] = [[0, 1, 4, 3], [1, 2, 5, 4]];

#[test]
fn the_nodal_mean_weights_each_element_by_its_area() {
    let mut out = [f32::NAN; 6];
    nodal_mean(&TWO_ELEMENTS, &[1.0, 3.0], &[0.125, 0.375], &mut out);
    // The shared nodes: (1 · 0.125 + 3 · 0.375)/(1 + 3) = 0.3125.
    assert_eq!(out, [0.125, 0.3125, 0.375, 0.125, 0.3125, 0.375]);
}

#[test]
fn a_node_of_no_element_has_no_mean() {
    let mut out = [f32::NAN; 7];
    nodal_mean(&TWO_ELEMENTS, &[1.0, 3.0], &[0.125, 0.375], &mut out);
    assert_eq!(out[..6], [0.125, 0.3125, 0.375, 0.125, 0.3125, 0.375]);
    assert!(out[6].is_nan(), "node 6 belongs to no element: {}", out[6]);
}

#[test]
fn a_node_that_an_element_names_twice_counts_once() {
    // Element 1 is a triangle, written as a quad whose last two nodes are the same (node 4).
    let elements = [[0, 1, 4, 3], [1, 2, 4, 4]];
    let mut out = [f32::NAN; 5];
    nodal_mean(&elements, &[1.0, 3.0], &[0.125, 0.375], &mut out);
    assert_eq!(out, [0.125, 0.3125, 0.375, 0.125, 0.3125]);
}

#[test]
#[should_panic(expected = "values")]
fn a_nodal_mean_with_too_few_values_panics() {
    nodal_mean(&TWO_ELEMENTS, &[1.0, 3.0], &[0.125], &mut [0.0; 6]);
}

#[test]
fn the_derived_variables_take_the_readers_views_as_they_are() {
    // A 3 × 2 mm element, 2.5 mm thick, thinned to 2 mm: the functions take the slices of the
    // memory map, with no copy in between.
    let nodes = vec![
        [0.0, 0.0, 0.0],
        [3.0, 0.0, 0.0],
        [3.0, 2.0, 0.0],
        [0.0, 2.0, 0.0],
    ];
    let buffer = SharedBuffer::default();
    let mut writer =
        ResultsWriter::from_writer(buffer.clone(), Header::RESULTS, 4).expect("it starts");
    writer
        .write_operation(OperationRecord {
            kind: OperationKind::FORMING,
            tools: Vec::new(),
        })
        .expect("operation");
    writer
        .write_mesh(MeshRecord {
            integration_points: 1,
            nodes: nodes.clone(),
            elements: vec![[0, 1, 2, 3]],
            initial_thickness: vec![2.5],
        })
        .expect("mesh");
    writer
        .write_state(StateRecord {
            time: 0.0,
            nodes,
            thickness: vec![2.0],
            stress: vec![[0.0; 3]],
            plastic_strain: vec![0.0],
            transverse_shear: vec![[0.0; 2]],
            tool_positions: Vec::new(),
        })
        .expect("state");
    writer.finish().expect("the writer finishes");
    let results = Results::open(&file_with("derived.fsres", &buffer.bytes())).expect("it opens");

    let mesh = results.mesh().expect("the mesh");
    let state = results.state(0).expect("the state");
    let mut thinned = [f32::NAN];
    thinning(mesh.initial_thickness, state.thickness, &mut thinned);
    assert!((f64::from(thinned[0]) - 0.2).abs() <= TOLERANCE);
    let mut areas = [f32::NAN];
    element_areas(state.nodes, mesh.elements, &mut areas);
    assert_eq!(areas, [6.0]);
    let mut at_nodes = [f32::NAN; 4];
    nodal_mean(mesh.elements, &areas, &thinned, &mut at_nodes);
    assert_eq!(at_nodes, [thinned[0]; 4]);
}

#[test]
fn each_state_brings_the_mesh_of_its_epoch() {
    // Epoch 0: one 3 × 2 mm element, 2.5 mm thick. Epoch 1, after a refinement: two elements
    // of 1.5 × 2 mm, 2 mm thick, thinned to 1.5 and 1.75 mm.
    //
    //   3 --- 4 --- 5
    //   |  0  |  1  |
    //   0 --- 1 --- 2
    let coarse = vec![
        [0.0, 0.0, 0.0],
        [3.0, 0.0, 0.0],
        [3.0, 2.0, 0.0],
        [0.0, 2.0, 0.0],
    ];
    let fine = vec![
        [0.0, 0.0, 0.0],
        [1.5, 0.0, 0.0],
        [3.0, 0.0, 0.0],
        [0.0, 2.0, 0.0],
        [1.5, 2.0, 0.0],
        [3.0, 2.0, 0.0],
    ];
    let state = |nodes: &Vec<[f32; 3]>, thickness: Vec<f32>| StateRecord {
        time: 0.0,
        nodes: nodes.clone(),
        stress: vec![[0.0; 3]; thickness.len()],
        plastic_strain: vec![0.0; thickness.len()],
        transverse_shear: vec![[0.0; 2]; thickness.len()],
        thickness,
        tool_positions: Vec::new(),
    };
    let buffer = SharedBuffer::default();
    let mut writer =
        ResultsWriter::from_writer(buffer.clone(), Header::RESULTS, 4).expect("it starts");
    writer
        .write_operation(OperationRecord {
            kind: OperationKind::FORMING,
            tools: Vec::new(),
        })
        .expect("operation");
    writer
        .write_mesh(MeshRecord {
            integration_points: 1,
            nodes: coarse.clone(),
            elements: vec![[0, 1, 2, 3]],
            initial_thickness: vec![2.5],
        })
        .expect("epoch 0");
    writer
        .write_state(state(&coarse, vec![2.25]))
        .expect("state 0");
    writer
        .write_mesh(MeshRecord {
            integration_points: 1,
            nodes: fine.clone(),
            elements: vec![[0, 1, 4, 3], [1, 2, 5, 4]],
            initial_thickness: vec![2.0, 2.0],
        })
        .expect("epoch 1");
    writer
        .write_state(state(&fine, vec![1.5, 1.75]))
        .expect("state 1");
    writer.finish().expect("the writer finishes");
    let results = Results::open(&file_with("two-epochs.fsres", &buffer.bytes())).expect("it opens");

    let first = results.state(0).expect("state 0");
    let second = results.state(1).expect("state 1");
    assert_eq!((first.mesh.index, second.mesh.index), (0, 1));
    assert_eq!(
        results.mesh().expect("the first mesh").initial_thickness,
        [2.5],
        "Results::mesh() is epoch 0's, which does not fit state 1"
    );
    // State 1's own mesh fits it: (2 − 1.5)/2 and (2 − 1.75)/2; areas 3; the shared nodes 1
    // and 4 get (3 · 0.25 + 3 · 0.125)/6 = 0.1875.
    let mesh = second.mesh;
    let mut thinned = [f32::NAN; 2];
    thinning(mesh.initial_thickness, second.thickness, &mut thinned);
    assert_eq!(thinned, [0.25, 0.125]);
    let mut areas = [f32::NAN; 2];
    element_areas(second.nodes, mesh.elements, &mut areas);
    assert_eq!(areas, [3.0, 3.0]);
    let mut at_nodes = [f32::NAN; 6];
    nodal_mean(mesh.elements, &areas, &thinned, &mut at_nodes);
    assert_eq!(at_nodes, [0.25, 0.1875, 0.125, 0.25, 0.1875, 0.125]);
}
