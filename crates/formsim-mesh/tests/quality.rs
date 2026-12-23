//! The quality report on hand-made meshes (FS-103, criteria 8 and 10; mesh.md, "Quality
//! metrics").

mod common;

use common::{assert_rel, separate_elements};
use formsim_core::id::ElemId;
use formsim_core::math::Vec3;
use formsim_mesh::{QuadMesh, quality};

/// The unit square at x = dx, counterclockwise about +Z.
fn square(dx: f64) -> [[f64; 3]; 4] {
    [
        [dx, 0.0, 0.0],
        [dx + 1.0, 0.0, 0.0],
        [dx + 1.0, 1.0, 0.0],
        [dx, 1.0, 0.0],
    ]
}

/// Criterion 8: a clockwise element (every corner Jacobian negative), a non-convex element
/// (one reflex corner, though its area is positive), an element with a corner Jacobian of
/// exactly 0 (three corners on a line) and an element with a NaN coordinate (NaN Jacobians)
/// are invalid; the square is not.
#[test]
#[ignore = "FS-103"]
fn clockwise_non_convex_flat_and_nan_corners_are_invalid() {
    let clockwise = [
        [3.0, 0.0, 0.0],
        [3.0, 1.0, 0.0],
        [4.0, 1.0, 0.0],
        [4.0, 0.0, 0.0],
    ];
    // Corner 3 at (7, 0.5) is reflex: J3 = −1, the others 4, 1 and 2.
    let non_convex = [
        [6.0, 0.0, 0.0],
        [8.0, 0.0, 0.0],
        [7.0, 0.5, 0.0],
        [6.0, 2.0, 0.0],
    ];
    // Corners 1, 2 and 3 on the x axis: J2 = 0 exactly.
    let flat = [
        [10.0, 0.0, 0.0],
        [11.0, 0.0, 0.0],
        [12.0, 0.0, 0.0],
        [10.0, 1.0, 0.0],
    ];
    // Corner 3 is NaN in y, so J2, J3 and J4 are NaN; J1 is 1.
    let nan = [
        [14.0, 0.0, 0.0],
        [15.0, 0.0, 0.0],
        [15.0, f64::NAN, 0.0],
        [14.0, 1.0, 0.0],
    ];
    let mesh = separate_elements(&[square(0.0), clockwise, non_convex, flat, nan]);
    let report = quality(&mesh, Vec3::z(), 1.0).expect("a mesh with elements");
    assert_eq!(report.invalid_elements, 4);
    for (element, corners) in [square(0.0), clockwise, non_convex, flat, nan]
        .into_iter()
        .enumerate()
    {
        let one = separate_elements(&[corners]);
        let report = quality(&one, Vec3::z(), 1.0).expect("a mesh with elements");
        assert_eq!(
            report.invalid_elements,
            usize::from(element != 0),
            "element {element} alone"
        );
    }
}

/// Criterion 8: the Jacobians are taken about the given normal: about −Z the square is
/// clockwise.
#[test]
#[ignore = "FS-103"]
fn the_jacobians_are_taken_about_the_normal() {
    let mesh = separate_elements(&[square(0.0)]);
    let report = quality(&mesh, -Vec3::z(), 1.0).expect("a mesh with elements");
    assert_eq!(report.invalid_elements, 1);
}

/// Criterion 8: the warpage is the larger angle of the two triangle pairs. Lifting corner 3 by
/// 0.1 warps the pair (x1, x2, x3), (x1, x3, x4) by acos(1/1.01) = 8.069301159393782° and the
/// other pair by acos(1/√1.02) = 8.049466975528397°; lifting corner 4 swaps the two. Either
/// element gives 8.069301159393782° (computed by the orchestrator), so one pair alone, or
/// their mean, fails one of them.
#[test]
#[ignore = "FS-103"]
fn the_warpage_is_the_larger_angle_of_the_two_triangle_pairs() {
    let expected = 8.069301159393782;
    let lift_3 = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.1],
        [0.0, 1.0, 0.0],
    ];
    let lift_4 = [
        [3.0, 0.0, 0.0],
        [4.0, 0.0, 0.0],
        [4.0, 1.0, 0.0],
        [3.0, 1.0, 0.1],
    ];
    for (name, corners) in [("corner 3 lifted", lift_3), ("corner 4 lifted", lift_4)] {
        let mesh = separate_elements(&[corners]);
        let report = quality(&mesh, Vec3::z(), 1.0).expect("a mesh with elements");
        assert_rel(report.warpage_deg.min, expected, 1e-12, name);
        assert_rel(report.warpage_deg.max, expected, 1e-12, name);
    }
    // With a planar square after them, the minimum is 0 there and the maximum is element 0's,
    // which ties with element 1.
    let mesh = separate_elements(&[lift_3, lift_4, square(6.0)]);
    let report = quality(&mesh, Vec3::z(), 1.0).expect("a mesh with elements");
    assert_eq!(report.warpage_deg.min, 0.0);
    assert_eq!(report.warpage_deg.min_element, ElemId::new(2));
    assert_rel(
        report.warpage_deg.max,
        expected,
        1e-12,
        "the mesh's maximum",
    );
    assert_eq!(report.warpage_deg.max_element, ElemId::new(0));
}

/// The metrics of one planar element, computed here with mesh.md's definitions and `acos`:
/// (min angle, max angle, Jacobian ratio, aspect ratio, mean edge length).
fn reference_metrics(corners: [[f64; 3]; 4]) -> (f64, f64, f64, f64, f64) {
    let x: Vec<Vec3> = corners
        .iter()
        .map(|&[x, y, z]| Vec3::new(x, y, z))
        .collect();
    let e: Vec<Vec3> = (0..4).map(|i| x[(i + 1) % 4] - x[i]).collect();
    let mut angles = Vec::new();
    let mut jacobians = Vec::new();
    for i in 0..4 {
        let (a, b) = (e[i], -e[(i + 3) % 4]);
        angles.push((a.dot(&b) / (a.norm() * b.norm())).acos().to_degrees());
        jacobians.push(a.cross(&b).z);
    }
    let lengths: Vec<f64> = e.iter().map(|v| v.norm()).collect();
    let max = |v: &[f64]| v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let min = |v: &[f64]| v.iter().copied().fold(f64::INFINITY, f64::min);
    (
        min(&angles),
        max(&angles),
        min(&jacobians) / max(&jacobians),
        max(&lengths) / min(&lengths),
        lengths.iter().sum::<f64>() / 4.0,
    )
}

/// Criterion 8: a distorted element 1 between two unit squares holds the smallest and the
/// largest corner angle, the smallest Jacobian ratio and the largest aspect and size ratios,
/// with the values of mesh.md's definitions; the squares tie at 90°, 1 and 1, so the other
/// extremes name element 0.
#[test]
#[ignore = "FS-103"]
fn a_distorted_element_is_reported_where_it_is() {
    // Angles 90°, 107.1°, 60.8° and 102.1°; Jacobians 1, 1.3, 1.7 and 1.4; edges 1, √1.85,
    // √2.05 and 1.
    let distorted = [
        [2.0, 0.0, 0.0],
        [3.0, 0.0, 0.0],
        [3.4, 1.3, 0.0],
        [2.0, 1.0, 0.0],
    ];
    let h = 0.8;
    let mesh = separate_elements(&[square(0.0), distorted, square(4.0)]);
    let report = quality(&mesh, Vec3::z(), h).expect("a mesh with elements");
    let (min_angle, max_angle, jacobian_ratio, aspect_ratio, mean_edge) =
        reference_metrics(distorted);

    let angle = report.corner_angle_deg;
    assert_rel(angle.min, min_angle, 1e-12, "min angle");
    assert_eq!(angle.min_element, ElemId::new(1), "min angle");
    assert_rel(angle.max, max_angle, 1e-12, "max angle");
    assert_eq!(angle.max_element, ElemId::new(1), "max angle");

    let jacobian = report.jacobian_ratio;
    assert_rel(jacobian.min, jacobian_ratio, 1e-12, "min Jacobian ratio");
    assert_eq!(jacobian.min_element, ElemId::new(1), "min Jacobian ratio");
    assert_rel(jacobian.max, 1.0, 1e-12, "max Jacobian ratio");
    assert_eq!(jacobian.max_element, ElemId::new(0), "max Jacobian ratio");

    let aspect = report.aspect_ratio;
    assert_rel(aspect.min, 1.0, 1e-12, "min aspect ratio");
    assert_eq!(aspect.min_element, ElemId::new(0), "min aspect ratio");
    assert_rel(aspect.max, aspect_ratio, 1e-12, "max aspect ratio");
    assert_eq!(aspect.max_element, ElemId::new(1), "max aspect ratio");

    let size = report.size_ratio;
    assert_rel(size.min, 1.0 / h, 1e-12, "min size ratio");
    assert_eq!(size.min_element, ElemId::new(0), "min size ratio");
    assert_rel(size.max, mean_edge / h, 1e-12, "max size ratio");
    assert_eq!(size.max_element, ElemId::new(1), "max size ratio");

    assert_eq!(report.warpage_deg.max, 0.0, "planar elements");
    assert_eq!(report.invalid_elements, 0);
}

/// The corner angle keeps its digits when it is small: a parallelogram with the corners
/// (0, 0), (1, 0), (2, δ), (1, δ), δ = 1e-9, has the angle atan(δ) at corners 1 and 3. There
/// cos θ rounds to 1, so `acos` of the normalised dot product gives 0 (mesh.md, "Quality
/// metrics"; geometry.md, "Normals").
#[test]
#[ignore = "FS-103"]
fn a_small_corner_angle_keeps_its_digits() {
    let delta = 1e-9;
    let sliver = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [2.0, delta, 0.0],
        [1.0, delta, 0.0],
    ];
    let mesh = separate_elements(&[sliver]);
    let report = quality(&mesh, Vec3::z(), 1.0).expect("a mesh with elements");
    let small = delta.atan().to_degrees();
    assert_rel(report.corner_angle_deg.min, small, 1e-9, "the small angle");
    assert_rel(
        report.corner_angle_deg.max,
        180.0 - small,
        1e-12,
        "the large angle",
    );
    assert_eq!(report.invalid_elements, 0, "the parallelogram is valid");
}

/// Criterion 10: a mesh without elements has no quality report.
#[test]
#[ignore = "FS-103"]
fn a_mesh_without_elements_has_no_report() {
    let empty = QuadMesh {
        nodes: Vec::new(),
        elements: Vec::new(),
    };
    assert_eq!(quality(&empty, Vec3::z(), 1.0), None);
    let nodes_only = QuadMesh {
        nodes: vec![Vec3::zeros(), Vec3::x()],
        elements: Vec::new(),
    };
    assert_eq!(quality(&nodes_only, Vec3::z(), 1.0), None);
    assert!(nodes_only.boundary_nodes().is_empty());
}
