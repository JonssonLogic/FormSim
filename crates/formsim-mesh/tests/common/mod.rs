//! What the acceptance tests share: comparisons, and independent computations of the edges,
//! the corner Jacobians, the area, the node spacing and mesh.md's O-grid positions.

#![allow(dead_code, reason = "each test file uses a part of the helpers")]

use std::f64::consts::PI;

use formsim_core::id::NodeId;
use formsim_core::math::{Vec2, Vec3};
use formsim_mesh::QuadMesh;

/// Asserts |actual − expected| <= rtol·|expected|.
pub fn assert_rel(actual: f64, expected: f64, rtol: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= rtol * expected.abs(),
        "{what}: {actual:e}, expected {expected:e} within {rtol:e} relative"
    );
}

/// Asserts |actual − expected| <= atol.
pub fn assert_abs(actual: f64, expected: f64, atol: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= atol,
        "{what}: {actual:e}, expected {expected:e} within {atol:e}"
    );
}

/// Asserts that two numbers have the same bits.
pub fn assert_bits(actual: f64, expected: f64, what: &str) {
    assert!(
        actual.to_bits() == expected.to_bits(),
        "{what}: {actual:?} (bits {:#018x}), expected {expected:?} (bits {:#018x}) bit for bit",
        actual.to_bits(),
        expected.to_bits()
    );
}

/// The node ID `id`.
pub fn node(id: usize) -> NodeId {
    NodeId::new(u32::try_from(id).expect("a test node ID fits in u32"))
}

/// A mesh built by hand: each element's four corners, given as its own four nodes, so that
/// moving one corner changes one element only.
pub fn separate_elements(corners: &[[[f64; 3]; 4]]) -> QuadMesh {
    let mut nodes = Vec::new();
    let mut elements = Vec::new();
    for element in corners {
        let first = nodes.len();
        nodes.extend(element.iter().map(|&[x, y, z]| Vec3::new(x, y, z)));
        elements.push([
            node(first),
            node(first + 1),
            node(first + 2),
            node(first + 3),
        ]);
    }
    QuadMesh { nodes, elements }
}

/// The distinct edges of a mesh, each as (lower ID, higher ID), sorted.
pub fn edges(mesh: &QuadMesh) -> Vec<(u32, u32)> {
    let mut edges: Vec<(u32, u32)> = mesh
        .elements
        .iter()
        .flat_map(|element| {
            (0..4).map(move |k| {
                let (a, b) = (element[k].0, element[(k + 1) % 4].0);
                (a.min(b), a.max(b))
            })
        })
        .collect();
    edges.sort_unstable();
    edges.dedup();
    edges
}

/// The four corner Jacobians of an element about `normal`, computed here from mesh.md's
/// definition: JI = (eI × (−eI−1)) · n.
pub fn corner_jacobians(mesh: &QuadMesh, element: usize, normal: Vec3) -> [f64; 4] {
    let x: Vec<Vec3> = mesh.elements[element]
        .iter()
        .map(|n| mesh.nodes[n.index()])
        .collect();
    std::array::from_fn(|i| {
        let e_i = x[(i + 1) % 4] - x[i];
        let e_before = x[i] - x[(i + 3) % 4];
        e_i.cross(&(-e_before)).dot(&normal)
    })
}

/// The area of a planar mesh in the plane z = const: the sum over the elements, in ID order,
/// of half the z component of the diagonals' cross product, ((x3 − x1) × (x4 − x2))z / 2.
pub fn planar_area(mesh: &QuadMesh) -> f64 {
    mesh.elements
        .iter()
        .map(|element| {
            let x = |k: usize| mesh.nodes[element[k].index()];
            let (d1, d2) = (x(2) - x(0), x(3) - x(1));
            0.5 * (d1.x * d2.y - d1.y * d2.x)
        })
        .fold(0.0, |sum, a| sum + a)
}

/// The smallest distance between two nodes, by a sweep along x: sort by x, then compare each
/// node with those that follow it while their x is within the best distance so far.
pub fn min_node_distance(nodes: &[Vec3]) -> f64 {
    let mut sorted = nodes.to_vec();
    sorted.sort_by(|a, b| a.x.total_cmp(&b.x));
    let mut best = f64::INFINITY;
    for (k, a) in sorted.iter().enumerate() {
        for b in &sorted[k + 1..] {
            if b.x - a.x >= best {
                break;
            }
            best = best.min((b - a).norm());
        }
    }
    best
}

/// mesh.md, "Circle": the square node (i, j) of the inner square of side 2s about `centre`.
pub fn square_node(centre: Vec2, s: f64, n: usize, i: usize, j: usize) -> Vec2 {
    let n = n as f64;
    centre + Vec2::new(-s + 2.0 * s * (i as f64 / n), -s + 2.0 * s * (j as f64 / n))
}

/// mesh.md, "Circle": the square node (i, j) that ring position p starts from, Sp.
pub fn square_point_ij(n: usize, p: usize) -> (usize, usize) {
    let (b, k) = (p / n, p % n);
    match b {
        0 => (n, k),
        1 => (n - k, n),
        2 => (0, n - k),
        3 => (k, 0),
        _ => panic!("ring position {p} is not below 4N = {}", 4 * n),
    }
}

/// mesh.md, "Circle": the ID of ring node (m, p), with ring 0 the square's boundary.
pub fn ring_node_id(n: usize, m: usize, p: usize) -> usize {
    let p = p % (4 * n);
    if m == 0 {
        let (i, j) = square_point_ij(n, p);
        j * (n + 1) + i
    } else {
        (n + 1) * (n + 1) + (m - 1) * 4 * n + p
    }
}

/// mesh.md, "Circle": the position of ring node (m, p), m >= 1, of the O-grid with the
/// divisions (n, m_max): (1 − t) Sp + t Cp with t = m/M.
pub fn ring_node_position(
    centre: Vec2,
    radius: f64,
    n: usize,
    m_max: usize,
    m: usize,
    p: usize,
) -> Vec2 {
    let s = radius / 2.0;
    let (i, j) = square_point_ij(n, p);
    let sp = square_node(centre, s, n, i, j);
    let phi = -PI / 4.0 + p as f64 * PI / (2.0 * n as f64);
    let cp = centre + radius * Vec2::new(phi.cos(), phi.sin());
    let t = m as f64 / m_max as f64;
    (1.0 - t) * sp + t * cp
}
