//! The rectangle: divisions, numbering, quality, boundary and invalid input (FS-103,
//! criteria 1, 2, 7, 9 and 10; mesh.md, "Rectangle" and "Reference values").

mod common;

use common::{assert_abs, assert_bits, assert_rel, node};
use formsim_core::id::ElemId;
use formsim_core::math::{Vec2, Vec3};
use formsim_mesh::{MeshError, Rectangle, Size, quality};

fn rectangle(x0: f64, y0: f64, width: f64, height: f64) -> Rectangle {
    Rectangle {
        corner: Vec2::new(x0, y0),
        width,
        height,
    }
}

/// Criterion 1: nx = max(1, round(W/h)), rounding half away from zero.
#[test]
fn divisions_round_half_away_from_zero() {
    assert_eq!(rectangle(0.0, 0.0, 10.0, 4.0).divisions(3.0), Ok((3, 1)));
    // W/h = H/h = 2.5, a tie: half away from zero gives 3; half to even would give 2.
    assert_eq!(rectangle(0.0, 0.0, 5.0, 5.0).divisions(2.0), Ok((3, 3)));
    // 1/3 rounds to 0, and the max with 1 keeps one element.
    assert_eq!(rectangle(0.0, 0.0, 1.0, 1.0).divisions(3.0), Ok((1, 1)));
    // 3.5 and 0.5 round up, 3.49 and 0.49 down.
    assert_eq!(rectangle(0.0, 0.0, 7.0, 1.0).divisions(2.0), Ok((4, 1)));
    assert_eq!(rectangle(0.0, 0.0, 6.98, 0.98).divisions(2.0), Ok((3, 1)));
}

/// Criterion 1: node (i, j) has the ID j(nx + 1) + i and the position
/// (x0 + W·(i/nx), y0 + H·(j/ny), z0) bit for bit; element (i, j) has the ID j·nx + i and the
/// nodes (i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1). With x0 = −7.25, W = 10 and nx = 3,
/// computing x0 + (W·i)/nx, x0 + i·(W/nx), the sum of W/nx, or the blend
/// (x0(nx − i) + (x0 + W) i)/nx instead gives other bits at i = 1 or 2.
#[test]
fn nodes_and_elements_follow_the_numbering_bit_for_bit() {
    let z0 = 1.75;
    for (shape, h, nx, ny) in [
        (rectangle(-7.25, 3.5, 10.0, 4.0), 3.0, 3, 1),
        (rectangle(1.5, -2.0, 5.0, 5.0), 2.0, 3, 3),
    ] {
        let mesh = shape.mesh(z0, h).expect("a valid rectangle");
        assert_eq!(mesh.nodes.len(), (nx + 1) * (ny + 1), "{shape:?}: nodes");
        assert_eq!(mesh.elements.len(), nx * ny, "{shape:?}: elements");
        let (x0, y0) = (shape.corner.x, shape.corner.y);
        for j in 0..=ny {
            for i in 0..=nx {
                let id = j * (nx + 1) + i;
                let x = mesh.nodes[id];
                let what = format!("{shape:?}: node ({i}, {j}), ID {id}");
                assert_bits(x.x, x0 + shape.width * (i as f64 / nx as f64), &what);
                assert_bits(x.y, y0 + shape.height * (j as f64 / ny as f64), &what);
                assert_bits(x.z, z0, &what);
            }
        }
        let n = |i: usize, j: usize| node(j * (nx + 1) + i);
        for j in 0..ny {
            for i in 0..nx {
                assert_eq!(
                    mesh.elements[j * nx + i],
                    [n(i, j), n(i + 1, j), n(i + 1, j + 1), n(i, j + 1)],
                    "{shape:?}: element ({i}, {j})"
                );
            }
        }
    }
}

/// Criterion 2: the last node lies exactly at x0 + W (mesh.md, "Conventions").
///
/// - W 0.3 with h 0.1 gives nx = 3, the criterion's case: there adding h three times gives
///   0.30000000000000004.
/// - W 0.9 with h 0.3 gives nx = 3: there adding W/nx three times, or 3·(W/nx), gives
///   0.8999999999999999.
#[test]
fn the_last_node_lies_exactly_at_x0_plus_w() {
    let tenth = 0.1_f64;
    assert_ne!(
        (tenth + tenth + tenth).to_bits(),
        0.3_f64.to_bits(),
        "the premise: adding h misses 0.3"
    );
    let step = 0.9_f64 / 3.0;
    assert_ne!(
        (step + step + step).to_bits(),
        0.9_f64.to_bits(),
        "the premise: adding W/nx misses 0.9"
    );
    for (width, h) in [(0.3, 0.1), (0.9, 0.3)] {
        let shape = rectangle(0.0, 0.0, width, h);
        assert_eq!(shape.divisions(h), Ok((3, 1)), "W {width}, h {h}");
        let mesh = shape.mesh(0.0, h).expect("a valid rectangle");
        for id in [3, 7] {
            assert_bits(
                mesh.nodes[id].x,
                width,
                &format!("W {width}, h {h}: node {id}"),
            );
        }
    }
}

/// Criterion 2 at nx = 49, where 1/49 is inexact and 49·(1/49) = 0.9999999999999999. A
/// hoisted reciprocal, x0 + W·(i·(1/nx)), puts the last node 1 ulp short of x0 + W. W 4.9 with
/// h 0.1 gives nx = 49 and ny = 1; nodes 49 and 99 are the right-hand corners.
#[test]
fn the_last_node_is_exact_at_49_divisions() {
    let premise = 49.0_f64 * (1.0 / 49.0);
    assert_ne!(premise.to_bits(), 1.0_f64.to_bits(), "the premise");
    let shape = rectangle(0.0, 0.0, 4.9, 0.1);
    assert_eq!(shape.divisions(0.1), Ok((49, 1)));
    let mesh = shape.mesh(0.0, 0.1).expect("a valid rectangle");
    for id in [49, 99] {
        assert_bits(mesh.nodes[id].x, 4.9, &format!("node {id}"));
    }
}

/// Criterion 7: every element of a rectangle has angles of 90° and Jacobian ratio 1 within
/// 1e-12, and the aspect ratio max(W/nx, H/ny)/min(W/nx, H/ny) within 1e-12 relative
/// (mesh.md, "Reference values"); its size ratio is the mean of the two sides over h, its
/// warpage 0, and no element is invalid.
#[test]
fn quality_of_a_rectangle() {
    for (shape, h, nx, ny) in [
        (rectangle(-7.25, 3.5, 10.0, 4.0), 3.0, 3, 1),
        (rectangle(1.5, -2.0, 5.0, 5.0), 2.0, 3, 3),
        (rectangle(0.25, 0.5, 9.0, 2.0), 1.5, 6, 1),
    ] {
        let mesh = shape.mesh(0.0, h).expect("a valid rectangle");
        let report = quality(&mesh, Vec3::z(), h).expect("a mesh with elements");
        let what = |metric: &str| format!("{shape:?}: {metric}");
        let (a, b) = (shape.width / nx as f64, shape.height / ny as f64);
        for (metric, extremes, expected) in [
            ("corner angle", report.corner_angle_deg, 90.0),
            ("Jacobian ratio", report.jacobian_ratio, 1.0),
        ] {
            assert_abs(extremes.min, expected, 1e-12, &what(metric));
            assert_abs(extremes.max, expected, 1e-12, &what(metric));
        }
        for (metric, extremes, expected) in [
            ("aspect ratio", report.aspect_ratio, a.max(b) / a.min(b)),
            ("size ratio", report.size_ratio, (a + b) / 2.0 / h),
        ] {
            assert_rel(extremes.min, expected, 1e-12, &what(metric));
            assert_rel(extremes.max, expected, 1e-12, &what(metric));
        }
        assert!(report.warpage_deg.max.abs() <= 1e-12, "{}", what("warpage"));
        assert_eq!(report.invalid_elements, 0, "{}", what("invalid elements"));
    }
}

/// Criterion 7: in a 2 × 1 rectangle of unit squares the two elements tie in every metric,
/// so every minimum and maximum names element 0, the lowest ID.
#[test]
fn ties_go_to_the_lowest_element() {
    let mesh = rectangle(0.0, 0.0, 2.0, 1.0)
        .mesh(0.0, 1.0)
        .expect("a valid rectangle");
    assert_eq!(mesh.elements.len(), 2);
    let report = quality(&mesh, Vec3::z(), 1.0).expect("a mesh with elements");
    for (metric, extremes) in [
        ("corner angle", report.corner_angle_deg),
        ("Jacobian ratio", report.jacobian_ratio),
        ("aspect ratio", report.aspect_ratio),
        ("size ratio", report.size_ratio),
        ("warpage", report.warpage_deg),
    ] {
        assert_eq!(extremes.min_element, ElemId::new(0), "{metric}: minimum");
        assert_eq!(extremes.max_element, ElemId::new(0), "{metric}: maximum");
    }
}

/// Criterion 9: the 2(nx + ny) perimeter nodes, ascending; interior nodes are not on the
/// boundary.
#[test]
fn boundary_nodes_are_the_perimeter_ascending() {
    for (shape, h, nx, ny) in [
        (rectangle(0.0, 0.0, 4.0, 3.0), 1.0, 4, 3),
        (rectangle(-1.0, -1.0, 1.0, 1.0), 1.0, 1, 1),
        (rectangle(0.0, 0.0, 5.0, 1.0), 1.0, 5, 1),
    ] {
        let mesh = shape.mesh(0.0, h).expect("a valid rectangle");
        let mut expected = Vec::new();
        for j in 0..=ny {
            for i in 0..=nx {
                if i == 0 || i == nx || j == 0 || j == ny {
                    expected.push(node(j * (nx + 1) + i));
                }
            }
        }
        assert_eq!(expected.len(), 2 * (nx + ny), "the premise");
        assert_eq!(mesh.boundary_nodes(), expected, "{shape:?}");
    }
}

/// Criterion 10: a width, height or h that is zero, negative, NaN or infinite gives
/// InvalidSize naming it, from `divisions` and from `mesh`, checked in the order width,
/// height, h.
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
        check(
            rectangle(0.0, 0.0, bad, 1.0).divisions(1.0),
            Size::Width,
            bad,
        );
        check(
            rectangle(0.0, 0.0, 1.0, bad).divisions(1.0),
            Size::Height,
            bad,
        );
        check(
            rectangle(0.0, 0.0, 1.0, 1.0).divisions(bad),
            Size::ElementSize,
            bad,
        );
        check(
            rectangle(0.0, 0.0, bad, 1.0).mesh(0.0, 1.0).map(|_| (0, 0)),
            Size::Width,
            bad,
        );
        check(
            rectangle(0.0, 0.0, 1.0, bad).mesh(0.0, 1.0).map(|_| (0, 0)),
            Size::Height,
            bad,
        );
        check(
            rectangle(0.0, 0.0, 1.0, 1.0).mesh(0.0, bad).map(|_| (0, 0)),
            Size::ElementSize,
            bad,
        );
    }
    // The order: the width before the height before h.
    check(
        rectangle(0.0, 0.0, -1.0, 0.0).divisions(f64::NAN),
        Size::Width,
        -1.0,
    );
    check(
        rectangle(0.0, 0.0, 1.0, 0.0).divisions(f64::NAN),
        Size::Height,
        0.0,
    );
}

/// Criterion 10: more than 2³² nodes give TooManyNodes with the count, computed before any
/// allocation; exactly 2³² nodes, the number of u32 IDs, are allowed.
#[test]
fn too_many_nodes_are_refused_before_allocating() {
    // (65535 + 1)² = 2³² nodes: the most that u32 IDs can number.
    assert_eq!(
        rectangle(0.0, 0.0, 65535.0, 65535.0).divisions(1.0),
        Ok((65535, 65535))
    );
    // 65537 · 65536 = 2³² + 65536 nodes.
    assert_eq!(
        rectangle(0.0, 0.0, 65536.0, 65535.0).divisions(1.0),
        Err(MeshError::TooManyNodes {
            nodes: 4_295_032_832
        })
    );
    // (10⁵ + 1)² nodes, about 240 GB of positions: mesh() must refuse before allocating.
    let big = rectangle(0.0, 0.0, 1e5, 1e5);
    let expected = MeshError::TooManyNodes {
        nodes: 10_000_200_001,
    };
    assert_eq!(big.divisions(1.0), Err(expected.clone()));
    assert_eq!(
        big.mesh(0.0, 1.0).map(|mesh| mesh.nodes.len()),
        Err(expected)
    );
    // W/h overflows to infinity: the count saturates at u64::MAX.
    assert_eq!(
        rectangle(0.0, 0.0, 1e300, 1.0).divisions(1e-300),
        Err(MeshError::TooManyNodes { nodes: u64::MAX })
    );
}

/// The boundary is the nodes of the edges that one element owns (docs in `boundary_nodes`): a
/// node that no element names is not on it, and the owned edges of a single element give its
/// own four nodes.
#[test]
fn boundary_ignores_unnamed_nodes() {
    let mut mesh = rectangle(0.0, 0.0, 2.0, 1.0)
        .mesh(0.0, 1.0)
        .expect("a valid rectangle");
    let all: Vec<_> = (0..6).map(node).collect();
    assert_eq!(mesh.boundary_nodes(), all, "the 2 × 1 grid");
    mesh.nodes.push(Vec3::new(9.0, 9.0, 0.0));
    assert_eq!(mesh.boundary_nodes(), all, "a node no element names");
    // Only element 0 is left: its edges are all owned by it, and nodes 2, 5 and 6 are unnamed.
    mesh.elements.truncate(1);
    assert_eq!(
        mesh.boundary_nodes(),
        vec![node(0), node(1), node(3), node(4)],
        "one element"
    );
}
