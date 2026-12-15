//! The bounding-volume hierarchy: its query against brute force, and its build (FS-107,
//! criteria 9 and 10; geometry.md, "Bounding-volume hierarchy").

mod common;

use common::{bits, height_field, mesh, sphere, tri};
use formsim_core::math::Vec3;
use formsim_core::testing::SplitMix64;
use formsim_geom::{
    Bvh, BvhNodeKind, ClosestPoint, Feature, TriId, TriMesh, VertexId, closest_brute_force,
    closest_on_triangle,
};

/// A result as bits, so that comparisons are bit for bit.
fn result_bits(result: Option<ClosestPoint>) -> Option<(TriId, [u64; 3], u64, Feature)> {
    result.map(|c| {
        (
            c.triangle,
            bits(c.point),
            c.distance_squared.to_bits(),
            c.feature,
        )
    })
}

fn small(n: usize) -> u32 {
    u32::try_from(n).expect("a small mesh")
}

/// A strip of 10 unit squares along x in the plane z = 0, each split along its diagonal from
/// (k, 0) to (k + 1, 1) into a lower and an upper triangle. Square k's triangles are numbered
/// 2k and 2k + 1, or 2(9 − k) and 2(9 − k) + 1 when `reversed`. Returns the mesh and the two
/// triangles that share the edge at x = 5: square 4's lower one and square 5's upper one.
fn strip(reversed: bool) -> (TriMesh, TriId, TriId) {
    let vertex = |i: u32, j: u32| j * 11 + i;
    let vertices: Vec<Vec3> = (0..2)
        .flat_map(|j| (0..=10).map(move |i| Vec3::new(f64::from(i), f64::from(j), 0.0)))
        .collect();
    let number = |k: u32| if reversed { 2 * (9 - k) } else { 2 * k };
    let mut triangles = vec![[VertexId::new(0); 3]; 20];
    for k in 0..10 {
        let (p00, p10, p11, p01) = (
            vertex(k, 0),
            vertex(k + 1, 0),
            vertex(k + 1, 1),
            vertex(k, 1),
        );
        triangles[number(k) as usize] = tri(p00, p10, p11);
        triangles[number(k) as usize + 1] = tri(p00, p11, p01);
    }
    let mesh = mesh((vertices, triangles));
    (mesh, TriId::new(number(4)), TriId::new(number(5) + 1))
}

/// Six triangles (x, 0, 0), (x, 1, 0), (x, 0, 1), in the planes x = −2, −1, +0.0, −0.0, 1
/// and 2, in that order. Their centroids differ only in x, and `f64::total_cmp` puts −0.0
/// (triangle 3) before +0.0 (triangle 2): the left half is {0, 1, 3}, where a comparison
/// that takes the two zeros as equal would give {0, 1, 2}.
fn planes_across_x() -> TriMesh {
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();
    for x in [-2.0, -1.0, 0.0, -0.0, 1.0, 2.0] {
        let n = small(vertices.len());
        vertices.extend([
            Vec3::new(x, 0.0, 0.0),
            Vec3::new(x, 1.0, 0.0),
            Vec3::new(x, 0.0, 1.0),
        ]);
        triangles.push(tri(n, n + 1, n + 2));
    }
    mesh((vertices, triangles))
}

/// Separate small triangles, one at each corner (x0, y0) given, in that order:
/// (x0, y0, 0), (x0 + 0.5, y0, 0), (x0, y0 + 0.5, 0).
fn separate(corners: &[(f64, f64)]) -> TriMesh {
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();
    for &(x0, y0) in corners {
        let n = small(vertices.len());
        vertices.extend([
            Vec3::new(x0, y0, 0.0),
            Vec3::new(x0 + 0.5, y0, 0.0),
            Vec3::new(x0, y0 + 0.5, 0.0),
        ]);
        triangles.push(tri(n, n + 1, n + 2));
    }
    mesh((vertices, triangles))
}

// Criterion 9: the query.

/// For 10 000 random points (SplitMix64 seed 1), 5 000 around a tessellated sphere and 5 000
/// around a random open surface, each with the radii 0.05 L, 0.5 L and infinite, the hierarchy
/// gives brute force's answer bit for bit.
///
/// Brute force within a radius r gives its answer at the infinite radius when that answer's
/// squared distance is at most r², and None otherwise: every triangle that ties at the
/// smallest squared distance is then within r. So brute force runs once per point, at the
/// infinite radius, and at the finite radii for every tenth point, which keeps the test fast
/// in a debug build.
#[test]
#[ignore = "FS-107"]
fn the_query_equals_brute_force_bit_for_bit() {
    let mut rng = SplitMix64::new(1);
    let surfaces = [
        ("sphere", sphere(8, 8)),
        ("height field", height_field(8, 7, 3.0, &mut rng)),
    ];
    for (name, parts) in surfaces {
        let mesh = mesh(parts);
        let bvh = Bvh::build(&mesh);
        let l = mesh.bbox_diagonal();
        let (mut lo, mut hi) = (Vec3::repeat(f64::INFINITY), Vec3::repeat(f64::NEG_INFINITY));
        for v in mesh.vertices() {
            lo = lo.inf(v);
            hi = hi.sup(v);
        }
        let mut found = [0_usize; 3];
        for point in 0..5_000 {
            let x = Vec3::new(
                rng.uniform(lo.x - 0.25 * l, hi.x + 0.25 * l),
                rng.uniform(lo.y - 0.25 * l, hi.y + 0.25 * l),
                rng.uniform(lo.z - 0.25 * l, hi.z + 0.25 * l),
            );
            let nearest = closest_brute_force(&mesh, x, f64::INFINITY);
            for (i, radius) in [0.05 * l, 0.5 * l, f64::INFINITY].into_iter().enumerate() {
                let expected = nearest.filter(|c| c.distance_squared <= radius * radius);
                if point % 10 == 0 {
                    assert_eq!(
                        result_bits(closest_brute_force(&mesh, x, radius)),
                        result_bits(expected),
                        "{name}, brute force, x = {x:?}, radius {radius}"
                    );
                }
                assert_eq!(
                    result_bits(bvh.closest(&mesh, x, radius)),
                    result_bits(expected),
                    "{name}, x = {x:?}, radius {radius}"
                );
                found[i] += usize::from(expected.is_some());
            }
        }
        // The smallest radius gives both answers; the infinite one always finds a triangle.
        assert!(found[0] > 50 && found[0] < 4_950, "{name}: {found:?}");
        assert_eq!(found[2], 5_000, "{name}");
    }
}

/// A triangle at squared distance exactly 1 is a candidate with radius 1, and not with
/// radius 1 − 1e-12.
#[test]
#[ignore = "FS-107"]
fn a_triangle_at_exactly_the_radius_is_a_candidate() {
    // A half-size copy of geometry.md's symmetric triangle first, then four far ones, so that
    // the root is split.
    let mesh = separate(&[
        (0.0, 0.0),
        (10.0, 0.0),
        (20.0, 0.0),
        (30.0, 0.0),
        (40.0, 0.0),
    ]);
    let symmetric = TriMesh::new(
        vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ],
        vec![tri(0, 1, 2)],
    )
    .expect("a valid triangle");
    let bvh = Bvh::build(&mesh);
    assert!(
        matches!(bvh.nodes()[0].kind, BvhNodeKind::Inner { .. }),
        "the root is split"
    );
    // The point above the half-size triangle at (0, 0) is at squared distance 1 exactly; so
    // is the point above geometry.md's triangle, on its own.
    let x = Vec3::new(0.125, 0.125, 1.0);
    let on_triangle = Vec3::new(0.125, 0.125, 0.0);
    for radius in [1.0, 1.0 - 1e-12] {
        let expected = (radius == 1.0).then_some(ClosestPoint {
            triangle: TriId::new(0),
            point: on_triangle,
            distance_squared: 1.0,
            feature: Feature::Face,
        });
        assert_eq!(
            result_bits(closest_brute_force(&mesh, x, radius)),
            result_bits(expected),
            "brute force, radius {radius}"
        );
        assert_eq!(
            result_bits(bvh.closest(&mesh, x, radius)),
            result_bits(expected),
            "hierarchy, radius {radius}"
        );
        let alone = Bvh::build(&symmetric);
        let above_symmetric = Vec3::new(0.25, 0.25, 1.0);
        assert_eq!(
            alone.closest(&symmetric, above_symmetric, radius).is_some(),
            radius == 1.0,
            "geometry.md's triangle, radius {radius}"
        );
    }
}

/// A point above the edge that two triangles share, or on it, is equally near both: the lower
/// triangle index wins, whichever subtree holds it. On the edge both are at squared distance
/// 0, so the query must still visit a box at exactly the best squared distance so far.
#[test]
#[ignore = "FS-107"]
fn on_a_tie_the_lower_triangle_index_wins() {
    for reversed in [false, true] {
        let (mesh, square_4, square_5) = strip(reversed);
        let bvh = Bvh::build(&mesh);
        let corners = |t: TriId| mesh.triangles()[t.index()].map(|v| mesh.vertices()[v.index()]);
        let ([a, b, c], [d, e, f]) = (corners(square_4), corners(square_5));
        for x in [Vec3::new(5.0, 0.5, 1.0), Vec3::new(5.0, 0.5, 0.0)] {
            let (p1, d1, _) = closest_on_triangle(x, a, b, c);
            let (p2, d2, _) = closest_on_triangle(x, d, e, f);
            assert_eq!(
                (bits(p1), d1.to_bits()),
                (bits(p2), d2.to_bits()),
                "the test needs an exact tie"
            );
            let lower = square_4.min(square_5);
            for (what, result) in [
                ("brute force", closest_brute_force(&mesh, x, 2.0)),
                ("hierarchy", bvh.closest(&mesh, x, 2.0)),
            ] {
                assert_eq!(
                    result.map(|c| c.triangle),
                    Some(lower),
                    "{what}, x = {x:?}, reversed numbering: {reversed}"
                );
            }
        }
    }
}

// Criterion 10: the build.

/// What a node of the reference hierarchy holds: its children, or its triangles in
/// ascending order.
#[derive(Debug, PartialEq)]
enum RefKind {
    Inner(usize, usize),
    Leaf(Vec<u32>),
}

/// A node of the reference hierarchy.
struct RefNode {
    lo: Vec3,
    hi: Vec3,
    kind: RefKind,
}

/// The hierarchy that geometry.md's rules give, built here apart from `Bvh`, with L computed
/// here too, from the vertices that the triangles use; asserts that `bbox_diagonal` is that L.
fn reference_build(mesh: &TriMesh) -> Vec<RefNode> {
    let (mut lo, mut hi) = (Vec3::repeat(f64::INFINITY), Vec3::repeat(f64::NEG_INFINITY));
    for triangle in mesh.triangles() {
        for v in triangle {
            lo = lo.inf(&mesh.vertices()[v.index()]);
            hi = hi.sup(&mesh.vertices()[v.index()]);
        }
    }
    let l = (hi - lo).norm();
    common::assert_close(mesh.bbox_diagonal(), l, 1e-15, 0.0, "L");
    let eta = 1e-9 * l;
    let mut nodes = Vec::new();
    reference_node(
        mesh,
        eta,
        (0..small(mesh.triangles().len())).collect(),
        &mut nodes,
    );
    nodes
}

/// Adds the node over `triangles` and its subtree in pre-order; returns its index.
fn reference_node(
    mesh: &TriMesh,
    eta: f64,
    mut triangles: Vec<u32>,
    nodes: &mut Vec<RefNode>,
) -> usize {
    let corners = |t: u32| mesh.triangles()[t as usize].map(|v| mesh.vertices()[v.index()]);
    let (mut lo, mut hi) = (Vec3::repeat(f64::INFINITY), Vec3::repeat(f64::NEG_INFINITY));
    for &t in &triangles {
        for p in corners(t) {
            lo = lo.inf(&p);
            hi = hi.sup(&p);
        }
    }
    let index = nodes.len();
    nodes.push(RefNode {
        lo: lo.add_scalar(-eta),
        hi: hi.add_scalar(eta),
        kind: RefKind::Leaf(Vec::new()),
    });
    if triangles.len() <= 4 {
        triangles.sort_unstable();
        nodes[index].kind = RefKind::Leaf(triangles);
        return index;
    }
    let centroid = |t: u32| {
        let [v0, v1, v2] = corners(t);
        ((v0 + v1) + v2) / 3.0
    };
    let (mut clo, mut chi) = (Vec3::repeat(f64::INFINITY), Vec3::repeat(f64::NEG_INFINITY));
    for &t in &triangles {
        clo = clo.inf(&centroid(t));
        chi = chi.sup(&centroid(t));
    }
    let extent = chi - clo;
    let mut axis = 0;
    for i in 1..3 {
        if extent[i] > extent[axis] {
            axis = i;
        }
    }
    triangles.sort_by(|&s, &t| {
        centroid(s)[axis]
            .total_cmp(&centroid(t)[axis])
            .then(s.cmp(&t))
    });
    let right_half = triangles.split_off(triangles.len() / 2);
    let left = reference_node(mesh, eta, triangles, nodes);
    let right = reference_node(mesh, eta, right_half, nodes);
    nodes[index].kind = RefKind::Inner(left, right);
    index
}

/// Asserts that `bvh` is the reference hierarchy of `mesh`: the same nodes in the same
/// order, the same children and leaves, and boxes within 1e-6 η.
fn assert_matches_reference(name: &str, mesh: &TriMesh, bvh: &Bvh) {
    let eta = 1e-9 * mesh.bbox_diagonal();
    let expected = reference_build(mesh);
    let nodes = bvh.nodes();
    assert_eq!(nodes.len(), expected.len(), "{name}: the number of nodes");
    assert_eq!(
        bvh.triangle_order().len(),
        mesh.triangles().len(),
        "{name}: every triangle once"
    );
    let mut seen = vec![false; mesh.triangles().len()];
    for (i, (node, reference)) in nodes.iter().zip(&expected).enumerate() {
        for (corner, actual, wanted) in
            [("lo", node.lo, reference.lo), ("hi", node.hi, reference.hi)]
        {
            assert!(
                (actual - wanted).amax() <= 1e-6 * eta,
                "{name}, node {i}: {corner} = {actual:?}, expected {wanted:?} (η = {eta:e})"
            );
        }
        let actual = match node.kind {
            BvhNodeKind::Inner { left, right } => RefKind::Inner(left as usize, right as usize),
            BvhNodeKind::Leaf { first, count } => {
                let (first, count) = (first as usize, count as usize);
                let mut leaf: Vec<u32> = bvh.triangle_order()[first..first + count]
                    .iter()
                    .map(|t| t.0)
                    .collect();
                leaf.sort_unstable();
                for &t in &leaf {
                    assert!(!seen[t as usize], "{name}: triangle {t} in two leaves");
                    seen[t as usize] = true;
                }
                RefKind::Leaf(leaf)
            }
        };
        assert_eq!(actual, reference.kind, "{name}, node {i}");
    }
    assert!(seen.iter().all(|&s| s), "{name}: every triangle in a leaf");
}

/// The build follows geometry.md: boxes enlarged by η = 1e-9 L, leaves of at most 4
/// triangles, the split along the longest side of the centroid box (the lower axis on a tie),
/// the triangles sorted by centroid with `f64::total_cmp` and then by index, with ⌊n/2⌋ to
/// the left, and the nodes in pre-order. Building twice gives the same hierarchy.
#[test]
#[ignore = "FS-107"]
fn the_build_follows_the_rules_of_geometry_md() {
    let mut rng = SplitMix64::new(1);
    let meshes = [
        ("sphere", mesh(sphere(10, 16))),
        ("height field", mesh(height_field(12, 12, 3.0, &mut rng))),
        ("strip", strip(true).0),
        // Centroids tie on the split axis in groups of three; ⌊9/2⌋ = 4 cuts the middle group,
        // whose lowest index (1) lies at the largest y.
        (
            "tied centroids",
            separate(&[
                (20.0, 0.0),
                (10.0, 2.0),
                (0.0, 0.0),
                (10.0, 0.0),
                (20.0, 1.0),
                (0.0, 1.0),
                (10.0, 1.0),
                (0.0, 2.0),
                (20.0, 2.0),
            ]),
        ),
        // The centroid box is exactly as long in x as in y: the split is along x.
        (
            "equal extents",
            separate(&[
                (0.0, 0.0),
                (10.0, 0.0),
                (0.0, 10.0),
                (10.0, 10.0),
                (5.0, 5.0),
            ]),
        ),
        ("signed zeros", planes_across_x()),
    ];
    for (name, mesh) in meshes {
        let bvh = Bvh::build(&mesh);
        assert_matches_reference(name, &mesh, &bvh);
        assert_eq!(Bvh::build(&mesh), bvh, "{name}: building twice");
    }
}
