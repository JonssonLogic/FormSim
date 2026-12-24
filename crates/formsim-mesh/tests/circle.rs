//! The circle, an O-grid: divisions, counts, structure, area, quality, boundary and invalid
//! input (FS-103, criteria 3, 4, 5, 6, 9 and 10; mesh.md, "Circle" and "Reference values").

mod common;

use std::f64::consts::PI;

use common::{
    assert_abs, assert_bits, assert_rel, corner_jacobians, edges, min_node_distance, node,
    planar_area, ring_node_id, ring_node_position, square_node,
};
use formsim_core::math::{Vec2, Vec3};
use formsim_mesh::{Circle, MeshError, Size, quality};

/// The centre of the test circles: off the origin, so that a mesh about the origin fails.
const CENTRE: [f64; 2] = [3.25, -1.5];
/// The plane of the test meshes.
const Z0: f64 = 0.5;

fn circle(radius: f64) -> Circle {
    Circle {
        centre: Vec2::new(CENTRE[0], CENTRE[1]),
        radius,
    }
}

/// mesh.md, "Reference values": R, h, N, M, nodes, elements and area/(πR²).
const CASES: [(f64, f64, usize, usize, usize, usize, f64); 3] = [
    (50.0, 2.0, 32, 13, 2753, 2688, 0.9995984531),
    (100.0, 2.0, 64, 25, 10625, 10496, 0.9998996042),
    (25.0, 5.0, 6, 3, 121, 108, 0.9886159295),
];

/// Criterion 3: the counts of mesh.md's table, exactly. R 50, h 2 and R 25, h 5 are ties,
/// (R − s)/h = 12.5 and 2.5, which round half away from zero to 13 and 3; rounding half to
/// even gives 12 and 2. In the table, N's quotient (2s + πR/2)/(2h) has a fraction below one
/// half, so R 10, h 1 is added: 12.854 rounds up to N = 13 (floor gives 12), with M = 5,
/// 14² + 4·13·5 = 456 nodes and 13² + 260 = 429 elements (computed by the orchestrator and
/// the reviewer from mesh.md's formulas).
#[test]
fn counts_match_the_reference_values() {
    let rounding_up = (10.0, 1.0, 13, 5, 456, 429);
    let table =
        CASES.map(|(radius, h, n, m, nodes, elements, _)| (radius, h, n, m, nodes, elements));
    for (radius, h, n, m, nodes, elements) in table.into_iter().chain([rounding_up]) {
        let shape = circle(radius);
        assert_eq!(shape.divisions(h), Ok((n, m)), "R {radius}, h {h}");
        let mesh = shape.mesh(Z0, h).expect("a valid circle");
        assert_eq!(mesh.nodes.len(), nodes, "R {radius}, h {h}: nodes");
        assert_eq!(mesh.elements.len(), elements, "R {radius}, h {h}: elements");
    }
}

/// Criterion 3: the floors of N and M. With R 1 and h 2, (2s + πR/2)/(2h) = 0.64 rounds to
/// 1 and (R − s)/h = 0.25 to 0, so N = max(2, 1) = 2 and M = max(1, 0) = 1: 17 nodes and 12
/// elements.
#[test]
fn n_is_at_least_2_and_m_at_least_1() {
    let shape = circle(1.0);
    assert_eq!(shape.divisions(2.0), Ok((2, 1)));
    let mesh = shape.mesh(Z0, 2.0).expect("a valid circle");
    assert_eq!((mesh.nodes.len(), mesh.elements.len()), (17, 12));
}

/// Criterion 4: the structure of the three meshes: distinct nodes, Euler's formula for a
/// disc, positive corner Jacobians about +Z, the rim on the circle, and the IDs and
/// positions of mesh.md's ring nodes and outer elements.
#[test]
fn structure_of_the_o_grid() {
    let centre = Vec2::new(CENTRE[0], CENTRE[1]);
    for (radius, h, n, m_max, ..) in CASES {
        let mesh = circle(radius).mesh(Z0, h).expect("a valid circle");
        let what = |check: &str| format!("R {radius}, h {h}: {check}");

        // Distinct nodes: duplicated block-boundary nodes would sit within round-off of each
        // other, while the closest distinct nodes of these meshes are about h/2 apart.
        let spacing = min_node_distance(&mesh.nodes);
        assert!(spacing > 0.1 * h, "{}: {spacing}", what("closest nodes"));

        // V − E + F = 1 for a disc.
        assert_eq!(
            edges(&mesh).len(),
            mesh.nodes.len() + mesh.elements.len() - 1,
            "{}",
            what("Euler's formula")
        );

        for element in 0..mesh.elements.len() {
            let jacobians = corner_jacobians(&mesh, element, Vec3::z());
            assert!(
                jacobians.iter().all(|&j| j > 0.0),
                "{}: {jacobians:?}",
                what(&format!("element {element}"))
            );
        }

        for (id, x) in mesh.nodes.iter().enumerate() {
            assert!(
                x.z.to_bits() == Z0.to_bits(),
                "{}",
                what(&format!("node {id}: z"))
            );
        }

        // The outer ring, m = M, lies on the circle.
        for p in 0..4 * n {
            let x = mesh.nodes[ring_node_id(n, m_max, p)];
            let distance = (Vec2::new(x.x, x.y) - centre).norm();
            assert_rel(distance, radius, 1e-12, &what(&format!("rim node {p}")));
        }

        // Ring nodes at the corner rays and the last position, on the first and the last ring.
        for m in [1, m_max] {
            for p in [0, n, 2 * n, 3 * n, 4 * n - 1] {
                let id = (n + 1) * (n + 1) + (m - 1) * 4 * n + p;
                assert_eq!(ring_node_id(n, m, p), id, "the premise");
                let expected = ring_node_position(centre, radius, n, m_max, m, p);
                let x = mesh.nodes[id];
                let where_ = what(&format!("ring node ({m}, {p}), ID {id}"));
                assert_abs(x.x, expected.x, 1e-12 * radius, &where_);
                assert_abs(x.y, expected.y, 1e-12 * radius, &where_);
            }
        }

        // The corners of the inner square.
        let s = radius / 2.0;
        for (i, j) in [(0, 0), (n, 0), (n, n), (0, n), (1, 2)] {
            let id = j * (n + 1) + i;
            let expected = square_node(centre, s, n, i, j);
            let where_ = what(&format!("square node ({i}, {j}), ID {id}"));
            assert_abs(mesh.nodes[id].x, expected.x, 1e-12 * radius, &where_);
            assert_abs(mesh.nodes[id].y, expected.y, 1e-12 * radius, &where_);
        }

        // Elements: the inner square's as the rectangle's, then the rings outward, with p + 1
        // taken modulo 4N.
        let square = |i: usize, j: usize| node(j * (n + 1) + i);
        for (i, j) in [(0, 0), (n - 1, 0), (n - 1, n - 1), (1, 1)] {
            assert_eq!(
                mesh.elements[j * n + i],
                [
                    square(i, j),
                    square(i + 1, j),
                    square(i + 1, j + 1),
                    square(i, j + 1)
                ],
                "{}",
                what(&format!("square element ({i}, {j})"))
            );
        }
        let ring = |m: usize, p: usize| node(ring_node_id(n, m, p));
        for m in [0, 1, m_max - 1] {
            for p in [0, n - 1, n, 2 * n + 1, 4 * n - 1] {
                let id = n * n + m * 4 * n + p;
                assert_eq!(
                    mesh.elements[id],
                    [
                        ring(m, p),
                        ring(m + 1, p),
                        ring(m + 1, p + 1),
                        ring(m, p + 1)
                    ],
                    "{}",
                    what(&format!("outer element ({m}, {p}), ID {id}"))
                );
            }
        }
    }
}

/// Criterion 5: the mesh is a polygon inscribed in the circle, so its area is
/// 2N R² sin(π/(2N)); area/(πR²) matches mesh.md's table.
#[test]
fn area_is_the_inscribed_polygon() {
    for (radius, h, n, _, _, _, ratio) in CASES {
        let mesh = circle(radius).mesh(Z0, h).expect("a valid circle");
        let area = planar_area(&mesh);
        let exact = 2.0 * n as f64 * radius * radius * (PI / (2.0 * n as f64)).sin();
        assert_rel(area, exact, 1e-12, &format!("R {radius}, h {h}: area"));
        assert_rel(
            area / (PI * radius * radius),
            ratio,
            1e-9,
            &format!("R {radius}, h {h}: area/(πR²)"),
        );
    }
}

/// Criterion 6: quality() of the three circles matches mesh.md's table (minimum angle,
/// maximum angle 135°, maximum aspect ratio, minimum Jacobian ratio and the size/h range)
/// within 1e-9 relative, the table's ten digits; the warpage is 0 and no element is invalid.
#[test]
fn quality_matches_the_reference_values() {
    // R, h, min angle, max aspect ratio, min Jacobian ratio, min size/h, max size/h.
    let table = [
        (
            50.0,
            2.0,
            49.71263779,
            2.178513877,
            0.7953529948,
            0.6855896235,
            1.085296192,
        ),
        (
            100.0,
            2.0,
            47.50007134,
            2.094882622,
            0.8836971205,
            0.6901993424,
            1.109006483,
        ),
        (
            25.0,
            5.0,
            61.38618832,
            2.673865774,
            0.4616710402,
            0.7326661697,
            1.019082674,
        ),
    ];
    for (radius, h, min_angle, max_aspect, min_jacobian, min_size, max_size) in table {
        let mesh = circle(radius).mesh(Z0, h).expect("a valid circle");
        let report = quality(&mesh, Vec3::z(), h).expect("a mesh with elements");
        let what = |metric: &str| format!("R {radius}, h {h}: {metric}");
        assert_rel(
            report.corner_angle_deg.min,
            min_angle,
            1e-9,
            &what("min angle"),
        );
        assert_rel(report.corner_angle_deg.max, 135.0, 1e-9, &what("max angle"));
        assert_rel(
            report.aspect_ratio.max,
            max_aspect,
            1e-9,
            &what("max aspect ratio"),
        );
        assert_rel(
            report.jacobian_ratio.min,
            min_jacobian,
            1e-9,
            &what("min Jacobian ratio"),
        );
        assert_rel(report.size_ratio.min, min_size, 1e-9, &what("min size/h"));
        assert_rel(report.size_ratio.max, max_size, 1e-9, &what("max size/h"));
        assert!(
            report.warpage_deg.max.abs() <= 1e-12,
            "{}: {}",
            what("warpage"),
            report.warpage_deg.max
        );
        assert_eq!(report.invalid_elements, 0, "{}", what("invalid elements"));
    }
}

/// Criterion 9: the boundary is the outer ring's 4N nodes, ascending.
#[test]
fn boundary_nodes_are_the_outer_ring() {
    for (radius, h, n, m_max, ..) in CASES {
        let mesh = circle(radius).mesh(Z0, h).expect("a valid circle");
        let expected: Vec<_> = (0..4 * n)
            .map(|p| node(ring_node_id(n, m_max, p)))
            .collect();
        assert_eq!(mesh.boundary_nodes(), expected, "R {radius}, h {h}");
    }
}

/// Criterion 10: a radius or h that is zero, negative, NaN or infinite gives InvalidSize
/// naming it, from `divisions` and from `mesh`, the radius checked first.
#[test]
fn invalid_sizes_are_named() {
    let check = |result: Result<(usize, usize), MeshError>, size: Size, value: f64| match result {
        Err(MeshError::InvalidSize {
            size: found,
            value: found_value,
        }) => {
            assert_eq!(found, size, "the size named");
            assert_eq!(
                found_value.to_bits(),
                value.to_bits(),
                "{size}: the value given"
            );
        }
        other => panic!("{size} = {value}: expected InvalidSize, got {other:?}"),
    };
    for bad in [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        check(circle(bad).divisions(1.0), Size::Radius, bad);
        check(circle(1.0).divisions(bad), Size::ElementSize, bad);
        check(circle(bad).mesh(Z0, 1.0).map(|_| (0, 0)), Size::Radius, bad);
        check(
            circle(1.0).mesh(Z0, bad).map(|_| (0, 0)),
            Size::ElementSize,
            bad,
        );
    }
    check(circle(-1.0).divisions(0.0), Size::Radius, -1.0);
}

/// Criterion 10: R 1 with h 1e-6 gives N = 1285398 and M = 500000, so
/// (N + 1)² + 4NM = 4223046589201 nodes, more than u32 IDs can number (computed by the
/// orchestrator from mesh.md's formulas); mesh() refuses them before allocating about 100 TB.
/// With h 1e-10, N = 12853981634 and M = 5·10⁹ give about 4.2·10²⁰ nodes, more than u64
/// holds: counted in f64, the count saturates at u64::MAX instead of overflowing.
#[test]
fn too_many_nodes_are_refused_before_allocating() {
    let shape = circle(1.0);
    for (h, nodes) in [(1e-6, 4_223_046_589_201), (1e-10, u64::MAX)] {
        let expected = MeshError::TooManyNodes { nodes };
        assert_eq!(shape.divisions(h), Err(expected.clone()), "h {h}");
        assert_eq!(
            shape.mesh(Z0, h).map(|mesh| mesh.nodes.len()),
            Err(expected),
            "h {h}"
        );
    }
}

/// mesh.md, "Circle": for m = M the blend (1 − t)·Sp + t·Cp has t = 1, so the outer ring lies
/// exactly on the circle points Cp, bit for bit, and not only within round-off.
///
/// The expected points write φ = −π/4 + (p·π)/(2N) with the operations in that order, as
/// mesh.md writes it. That fixes the bits of φ for this test. Another order of the same
/// operations, such as hoisting π/(2N), can change the last bit and still be correct; this
/// comparison would then fail an implementation that is right to round-off. So it pins
/// mesh.md's formula, not a constraint of the specification. What it does catch: a blend t
/// computed as m·(1/M), checked by `outer_ring_is_exact_at_49_radial_divisions`.
fn check_outer_ring_on_circle_points(radius: f64, h: f64, n: usize, m_max: usize) {
    let mesh = circle(radius).mesh(Z0, h).expect("a valid circle");
    assert_eq!(
        circle(radius).divisions(h),
        Ok((n, m_max)),
        "R {radius}, h {h}"
    );
    for p in 0..4 * n {
        let phi = -PI / 4.0 + p as f64 * PI / (2.0 * n as f64);
        let x = mesh.nodes[ring_node_id(n, m_max, p)];
        let what = format!("R {radius}, h {h}: outer ring node {p}");
        assert_bits(x.x, CENTRE[0] + radius * phi.cos(), &format!("{what}: x"));
        assert_bits(x.y, CENTRE[1] + radius * phi.sin(), &format!("{what}: y"));
    }
}

#[test]
fn outer_ring_is_exactly_on_the_circle_points() {
    for (radius, h, n, m_max, ..) in CASES {
        check_outer_ring_on_circle_points(radius, h, n, m_max);
    }
}

/// Criterion 4 at M = 49, where 1/49 is inexact and 49·(1/49) = 0.9999999999999999. A
/// hoisted reciprocal, t = m·(1/M), would put every outer-ring node 1 ulp off Cp. R 98, h 1
/// gives N = 126 (125.97 rounds to 126) and M = 49 (the quotient is 49 exactly), so 127² +
/// 4·126·49 = 40825 nodes.
#[test]
fn outer_ring_is_exact_at_49_radial_divisions() {
    let premise = 49.0_f64 * (1.0 / 49.0);
    assert_ne!(premise.to_bits(), 1.0_f64.to_bits(), "the premise");
    check_outer_ring_on_circle_points(98.0, 1.0, 126, 49);
    let mesh = circle(98.0).mesh(Z0, 1.0).expect("a valid circle");
    assert_eq!(mesh.nodes.len(), 40825);
}

/// Criterion 3, the rounding of M (mesh.md, "Pitfalls": "not `ceil`"). (R − s)/h = 6/2.5 = 2.4
/// rounds to 2, where ceil gives 3. N is 6 too: (2s + πR/2)/(2h) = 6.17 rounds to 6. The
/// counts are 7² + 4·6·2 = 97 nodes and 6² + 4·6·2 = 84 elements.
#[test]
fn m_rounds_rather_than_takes_the_ceiling() {
    let shape = circle(12.0);
    assert_eq!(shape.divisions(2.5), Ok((6, 2)));
    let mesh = shape.mesh(Z0, 2.5).expect("a valid circle");
    assert_eq!(mesh.nodes.len(), 97);
    assert_eq!(mesh.elements.len(), 84);
}
