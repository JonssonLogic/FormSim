//! The quality report on hand-made meshes (FS-103, criteria 8 and 10; mesh.md, "Quality
//! metrics").

mod common;

use common::{assert_abs, assert_rel, separate_elements};
use formsim_core::id::ElemId;
use formsim_core::math::Vec3;
use formsim_mesh::{Extremes, QuadMesh, QualityReport, quality};

/// The unit square at x = dx, counterclockwise about +Z.
fn square(dx: f64) -> [[f64; 3]; 4] {
    [
        [dx, 0.0, 0.0],
        [dx + 1.0, 0.0, 0.0],
        [dx + 1.0, 1.0, 0.0],
        [dx, 1.0, 0.0],
    ]
}

/// Corner 3 at (7, 0.5) is reflex: J3 = −1, the others 4, 1 and 2.
const NON_CONVEX: [[f64; 3]; 4] = [
    [6.0, 0.0, 0.0],
    [8.0, 0.0, 0.0],
    [7.0, 0.5, 0.0],
    [6.0, 2.0, 0.0],
];

/// Angles 90°, 107.1°, 60.8° and 102.1°; Jacobians 1, 1.3, 1.7 and 1.4; edges 1, √1.85,
/// √2.05 and 1.
const DISTORTED: [[f64; 3]; 4] = [
    [2.0, 0.0, 0.0],
    [3.0, 0.0, 0.0],
    [3.4, 1.3, 0.0],
    [2.0, 1.0, 0.0],
];

/// The element `corners` renumbered to start at its corner k + 1.
fn renumbered(corners: [[f64; 3]; 4], k: usize) -> [[f64; 3]; 4] {
    std::array::from_fn(|i| corners[(i + k) % 4])
}

/// The report of one element alone, with h = 0.8.
fn report_of(corners: [[f64; 3]; 4]) -> QualityReport {
    quality(&separate_elements(&[corners]), Vec3::z(), 0.8).expect("a mesh with elements")
}

/// Criterion 8: a clockwise element (every corner Jacobian negative), a non-convex element
/// (one reflex corner, though its area is positive), an element with a corner Jacobian of
/// exactly 0 (three corners on a line), an element with a NaN coordinate (NaN Jacobians) and
/// the distorted element numbered clockwise are invalid; the square is not. Alone, they have
/// the Jacobian ratios min JI / max |JI| of 1, −1, −1/4, 0, NaN and −1: for every clockwise
/// convex element, min JI = −max |JI|. min JI / |max JI| would give the last one −1.7. The
/// clockwise element's corner angles are 90°: the angles are unsigned.
#[test]
#[ignore = "FS-103"]
fn clockwise_non_convex_flat_and_nan_corners_are_invalid() {
    let clockwise = [
        [3.0, 0.0, 0.0],
        [3.0, 1.0, 0.0],
        [4.0, 1.0, 0.0],
        [4.0, 0.0, 0.0],
    ];
    // Corners 1, 2 and 3 on the x axis: J2 = 0 exactly; J1, J3 and J4 are 1, 1 and 2.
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
    // Jacobians −1, −1.4, −1.7 and −1.3.
    let reversed = [DISTORTED[0], DISTORTED[3], DISTORTED[2], DISTORTED[1]];
    let elements = [square(0.0), clockwise, NON_CONVEX, flat, nan, reversed];
    let mesh = separate_elements(&elements);
    let report = quality(&mesh, Vec3::z(), 1.0).expect("a mesh with elements");
    assert_eq!(report.invalid_elements, 5);
    let ratios = [1.0, -1.0, -0.25, 0.0, f64::NAN, -1.0];
    for (element, (corners, ratio)) in elements.into_iter().zip(ratios).enumerate() {
        let report = report_of(corners);
        assert_eq!(
            report.invalid_elements,
            usize::from(element != 0),
            "element {element} alone"
        );
        let what = format!("the Jacobian ratio of element {element} alone");
        if ratio.is_nan() {
            assert!(report.jacobian_ratio.min.is_nan(), "{what}: {report:?}");
        } else {
            assert_abs(report.jacobian_ratio.min, ratio, 1e-12, &what);
        }
    }
    let angles = report_of(clockwise).corner_angle_deg;
    assert_abs(
        angles.min,
        90.0,
        1e-12,
        "the clockwise element's smallest angle",
    );
    assert_abs(
        angles.max,
        90.0,
        1e-12,
        "the clockwise element's largest angle",
    );
}

/// Criterion 8: every corner counts. Renumbered to start at each of its four corners, the
/// non-convex element has its reflex corner at corners 3, 2, 1 and 4 in turn, and each time
/// it is invalid, with the Jacobian ratio −1/4 and the warpage 180°: the triangle pair split
/// along the diagonal outside the element folds over. The distorted element's metrics do not
/// depend on the corner it starts at; at k = 3 its smallest angle is at corner 4.
#[test]
#[ignore = "FS-103"]
fn every_corner_counts() {
    for k in 0..4 {
        let report = report_of(renumbered(NON_CONVEX, k));
        assert_eq!(report.invalid_elements, 1, "starting at corner {}", k + 1);
        assert_abs(
            report.jacobian_ratio.min,
            -0.25,
            1e-12,
            &format!("the Jacobian ratio starting at corner {}", k + 1),
        );
        assert_abs(
            report.warpage_deg.max,
            180.0,
            1e-12,
            &format!("the warpage starting at corner {}", k + 1),
        );
    }
    let first = report_of(DISTORTED);
    let metrics = |report: &QualityReport| -> [Extremes; 5] {
        [
            report.corner_angle_deg,
            report.jacobian_ratio,
            report.aspect_ratio,
            report.size_ratio,
            report.warpage_deg,
        ]
    };
    for k in 1..4 {
        let report = report_of(renumbered(DISTORTED, k));
        for (metric, (got, want)) in metrics(&report)
            .into_iter()
            .zip(metrics(&first))
            .enumerate()
        {
            let what = format!("metric {metric} starting at corner {}", k + 1);
            assert_abs(got.min, want.min, 1e-12 * want.min.abs().max(1.0), &what);
            assert_abs(got.max, want.max, 1e-12 * want.max.abs().max(1.0), &what);
        }
        assert_eq!(report.invalid_elements, 0);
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
    assert_abs(report.jacobian_ratio.min, -1.0, 1e-12, "about −Z");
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

/// The warpage keeps its digits when it is small: the unit square with corner 3 lifted by
/// δ = 1e-9 has the warpage atan(δ√(2 + δ²)) = 8.102846845413957e-8°. There the cosine of the
/// angle between the normals rounds to 1, so `acos` gives 0.
#[test]
#[ignore = "FS-103"]
fn a_small_warpage_keeps_its_digits() {
    let delta = 1e-9;
    let lifted = [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 1.0, delta],
        [0.0, 1.0, 0.0],
    ];
    let report = quality(&separate_elements(&[lifted]), Vec3::z(), 1.0).expect("an element");
    let expected = (delta * (2.0 + delta * delta).sqrt()).atan().to_degrees();
    assert_rel(report.warpage_deg.max, expected, 1e-9, "the small warpage");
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
    let magnitudes: Vec<f64> = jacobians.iter().map(|j| j.abs()).collect();
    let max = |v: &[f64]| v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let min = |v: &[f64]| v.iter().copied().fold(f64::INFINITY, f64::min);
    (
        min(&angles),
        max(&angles),
        min(&jacobians) / max(&magnitudes),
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
    let h = 0.8;
    let mesh = separate_elements(&[square(0.0), DISTORTED, square(4.0)]);
    let report = quality(&mesh, Vec3::z(), h).expect("a mesh with elements");
    let (min_angle, max_angle, jacobian_ratio, aspect_ratio, mean_edge) =
        reference_metrics(DISTORTED);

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

/// A NaN is the worst value of a metric: it replaces a minimum or a maximum that is not NaN
/// and is never replaced, so both extremes name the lowest element with a NaN.
///
/// - An element collapsed onto a line, (2, 0) to (5, 0), has no NaN coordinate, but its
///   Jacobian ratio is 0/0. Its angles are 0° and 180°.
/// - An element with a NaN coordinate has NaN in every metric, and a second such element
///   after it does not take its place.
#[test]
#[ignore = "FS-103"]
fn a_nan_metric_is_the_worst_value() {
    let collapsed = [
        [2.0, 0.0, 0.0],
        [3.0, 0.0, 0.0],
        [4.0, 0.0, 0.0],
        [5.0, 0.0, 0.0],
    ];
    let mesh = separate_elements(&[square(0.0), collapsed, square(6.0)]);
    let report = quality(&mesh, Vec3::z(), 1.0).expect("a mesh with elements");
    let ratio = report.jacobian_ratio;
    assert!(
        ratio.min.is_nan() && ratio.max.is_nan(),
        "the collapsed element's 0/0: {ratio:?}"
    );
    assert_eq!(ratio.min_element, ElemId::new(1));
    assert_eq!(ratio.max_element, ElemId::new(1));
    let angle = report.corner_angle_deg;
    assert_abs(
        angle.min,
        0.0,
        1e-12,
        "the collapsed element's smallest angle",
    );
    assert_abs(
        angle.max,
        180.0,
        1e-12,
        "the collapsed element's largest angle",
    );
    assert_eq!(angle.min_element, ElemId::new(1));
    assert_eq!(angle.max_element, ElemId::new(1));
    assert_eq!(report.invalid_elements, 1);

    let nan_at = |dx: f64| {
        [
            [dx, 0.0, 0.0],
            [dx + 1.0, 0.0, 0.0],
            [dx + 1.0, f64::NAN, 0.0],
            [dx, 1.0, 0.0],
        ]
    };
    let mesh = separate_elements(&[square(0.0), nan_at(2.0), square(4.0), nan_at(6.0)]);
    let report = quality(&mesh, Vec3::z(), 1.0).expect("a mesh with elements");
    let metrics = [
        ("corner angle", report.corner_angle_deg),
        ("Jacobian ratio", report.jacobian_ratio),
        ("aspect ratio", report.aspect_ratio),
        ("size ratio", report.size_ratio),
        ("warpage", report.warpage_deg),
    ];
    for (name, extremes) in metrics {
        assert!(
            extremes.min.is_nan() && extremes.max.is_nan(),
            "{name}: {extremes:?}"
        );
        assert_eq!(extremes.min_element, ElemId::new(1), "{name}");
        assert_eq!(extremes.max_element, ElemId::new(1), "{name}");
    }
    assert_eq!(report.invalid_elements, 2);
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
