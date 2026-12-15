//! The closest point on a triangle (FS-107, criterion 8; geometry.md, "Closest point on a
//! triangle" and "Reference values").

mod common;

use common::assert_close;
use formsim_core::math::Vec3;
use formsim_core::testing::SplitMix64;
use formsim_geom::{Feature, closest_on_triangle};

fn v(x: f64, y: f64, z: f64) -> Vec3 {
    Vec3::new(x, y, z)
}

/// A case of geometry.md's table: the query point, the feature, the point and the squared
/// distance.
struct Case {
    x: Vec3,
    feature: Feature,
    p: Vec3,
    distance_squared: f64,
}

fn case(x: Vec3, feature: Feature, p: Vec3, distance_squared: f64) -> Case {
    Case {
        x,
        feature,
        p,
        distance_squared,
    }
}

/// The symmetric triangle a = (0, 0, 0), b = (1, 0, 0), c = (0, 1, 0) and its 7 cases.
fn symmetric() -> ([Vec3; 3], Vec<Case>) {
    let triangle = [v(0.0, 0.0, 0.0), v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0)];
    let cases = vec![
        case(v(0.25, 0.25, 1.0), Feature::Face, v(0.25, 0.25, 0.0), 1.0),
        case(
            v(-1.0, -1.0, 0.0),
            Feature::Vertex(0),
            v(0.0, 0.0, 0.0),
            2.0,
        ),
        case(
            v(2.0, -0.5, 0.0),
            Feature::Vertex(1),
            v(1.0, 0.0, 0.0),
            1.25,
        ),
        case(
            v(-0.5, 2.0, 0.0),
            Feature::Vertex(2),
            v(0.0, 1.0, 0.0),
            1.25,
        ),
        case(v(0.5, -1.0, 0.5), Feature::Edge(0), v(0.5, 0.0, 0.0), 1.25),
        case(v(1.0, 1.0, 0.0), Feature::Edge(1), v(0.5, 0.5, 0.0), 0.5),
        case(v(-0.5, 0.5, 0.0), Feature::Edge(2), v(0.0, 0.5, 0.0), 0.25),
    ];
    (triangle, cases)
}

/// The scalene triangle a = (0, 0, 1), b = (4, 0, 0), c = (1, 3, 2) and its 7 cases, whose
/// edge points are not midpoints, with the exact values of geometry.md.
fn scalene() -> ([Vec3; 3], Vec<Case>) {
    let triangle = [v(0.0, 0.0, 1.0), v(4.0, 0.0, 0.0), v(1.0, 3.0, 2.0)];
    let cases = vec![
        case(
            v(2.0, 1.0, 1.0),
            Feature::Face,
            v(353.0 / 178.0, 183.0 / 178.0, 166.0 / 178.0),
            1.0 / 178.0,
        ),
        case(v(-1.0, 0.0, 1.0), Feature::Vertex(0), v(0.0, 0.0, 1.0), 1.0),
        case(v(5.0, -1.0, 0.0), Feature::Vertex(1), v(4.0, 0.0, 0.0), 2.0),
        case(v(1.0, 3.0, 3.0), Feature::Vertex(2), v(1.0, 3.0, 2.0), 1.0),
        case(
            v(3.0, 0.0, 0.0),
            Feature::Edge(0),
            v(52.0 / 17.0, 0.0, 4.0 / 17.0),
            1.0 / 17.0,
        ),
        case(
            v(3.0, 1.0, 1.0),
            Feature::Edge(1),
            v(32.0 / 11.0, 12.0 / 11.0, 8.0 / 11.0),
            1.0 / 11.0,
        ),
        case(
            v(0.0, 1.0, 1.0),
            Feature::Edge(2),
            v(3.0 / 11.0, 9.0 / 11.0, 14.0 / 11.0),
            2.0 / 11.0,
        ),
    ];
    (triangle, cases)
}

/// The 14 cases of geometry.md: the feature exactly, the point and the squared distance
/// within 1e-14 relative, or 1e-15 absolute where the value is 0; and the squared distance is
/// computed from the point.
#[test]
#[ignore = "FS-107"]
fn the_region_test_gives_the_reference_values_of_geometry_md() {
    for (name, ([a, b, c], cases)) in [("symmetric", symmetric()), ("scalene", scalene())] {
        for case in cases {
            let what = format!("{name} triangle, x = {:?}", case.x);
            let (p, distance_squared, feature) = closest_on_triangle(case.x, a, b, c);
            assert_eq!(feature, case.feature, "{what}");
            for i in 0..3 {
                assert_close(p[i], case.p[i], 1e-14, 1e-15, &format!("{what}, p[{i}]"));
            }
            assert_close(
                distance_squared,
                case.distance_squared,
                1e-14,
                1e-15,
                &format!("{what}, squared distance"),
            );
            assert_eq!(
                distance_squared.to_bits(),
                (case.x - p).norm_squared().to_bits(),
                "{what}: the squared distance is (x − p).norm_squared()"
            );
        }
    }
}

/// The squared distance to the nearest of the face, the three edges and the three vertices,
/// each computed on its own: the enumeration that geometry.md's reference values were checked
/// against.
fn enumerated_distance_squared(x: Vec3, a: Vec3, b: Vec3, c: Vec3) -> f64 {
    let mut best = [a, b, c]
        .iter()
        .map(|&q| (x - q).norm_squared())
        .fold(f64::INFINITY, f64::min);
    for (p, q) in [(a, b), (b, c), (c, a)] {
        let t = ((x - p).dot(&(q - p)) / (q - p).norm_squared()).clamp(0.0, 1.0);
        best = best.min((x - (p + t * (q - p))).norm_squared());
    }
    // The projection onto the plane, if it lies inside the triangle.
    let n = (b - a).cross(&(c - a));
    let projection = x - (x - a).dot(&n) / n.norm_squared() * n;
    let inside = [(a, b), (b, c), (c, a)]
        .iter()
        .all(|&(p, q)| (q - p).cross(&(projection - p)).dot(&n) >= 0.0);
    if inside {
        best = best.min((x - projection).norm_squared());
    }
    best
}

/// On random triangles and points (SplitMix64 seed 1), the squared distance agrees with the
/// enumeration within 1e-12 relative, and the feature's point lies on that feature.
#[test]
#[ignore = "FS-107"]
fn random_points_agree_with_an_enumeration_of_the_features() {
    let mut rng = SplitMix64::new(1);
    let mut point = || {
        v(
            rng.uniform(-1.0, 1.0),
            rng.uniform(-1.0, 1.0),
            rng.uniform(-1.0, 1.0),
        )
    };
    let mut checked = 0;
    while checked < 10_000 {
        let (a, b, c, x) = (point(), point(), point(), point());
        if (b - a).cross(&(c - a)).norm() < 0.1 {
            continue; // a sliver, where the enumeration's own rounding grows
        }
        checked += 1;
        let (p, distance_squared, feature) = closest_on_triangle(x, a, b, c);
        let expected = enumerated_distance_squared(x, a, b, c);
        assert!(
            (distance_squared - expected).abs() <= 1e-12 * expected.max(1e-12),
            "x = {x:?} on ({a:?}, {b:?}, {c:?}): {distance_squared:e}, expected {expected:e}"
        );
        let corners = [a, b, c];
        match feature {
            Feature::Vertex(k) => assert_eq!(p, corners[usize::from(k)], "{feature:?}"),
            Feature::Edge(k) => {
                let (s, e) = (corners[usize::from(k)], corners[(usize::from(k) + 1) % 3]);
                assert!(
                    (p - s).cross(&(e - s)).norm() <= 1e-12,
                    "{feature:?}: {p:?} is not on the edge from {s:?} to {e:?}"
                );
            }
            Feature::Face => {
                let n = (b - a).cross(&(c - a)).normalize();
                assert!((p - a).dot(&n).abs() <= 1e-12, "{p:?} is not in the plane");
            }
        }
    }
}
