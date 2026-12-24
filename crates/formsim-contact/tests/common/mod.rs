//! Helpers for the contact tests: tool surfaces, a pass into fresh forces, an independent gap,
//! and comparisons.

#![allow(dead_code, reason = "each test file uses some of the helpers")]

use formsim_contact::{ContactError, ContactForces, ContactTool, ToolSurface, contact_pass};
use formsim_core::id::{NodeId, ToolId};
use formsim_core::math::Vec3;
use formsim_core::testing::SplitMix64;
use formsim_geom::{TriMesh, VertexId, closest_brute_force};

/// The blank's initial thickness t0, in mm.
pub const T0: f64 = 1.0;
/// A node's mass, in t.
pub const MASS: f64 = 1e-8;
/// The following time step Δt, in s.
pub const DT: f64 = 3e-7;
/// k = 0.1 m/Δt² for MASS and DT, exactly 10⁵/9 = 11111.1111111111 N/mm (explicit.md,
/// "Reference values").
pub const K: f64 = 100_000.0 / 9.0;

/// Node `a`.
pub fn node(a: usize) -> NodeId {
    NodeId::new(u32::try_from(a).expect("a small mesh"))
}

/// Tool `t`.
pub fn tool_id(t: usize) -> ToolId {
    ToolId::new(u32::try_from(t).expect("a few tools"))
}

fn tri(a: u32, b: u32, c: u32) -> [VertexId; 3] {
    [VertexId::new(a), VertexId::new(b), VertexId::new(c)]
}

/// The square plate [x0, x0 + size] × [y0, y0 + size] at the height z, made of n × n squares,
/// each split into two triangles along its diagonal from its corner with the smallest
/// coordinates. Its normal is +Z when `up`, else −Z. An open surface: the edges on its border
/// are boundary edges, and the vertices there are on the boundary.
pub fn plate(x0: f64, y0: f64, size: f64, n: u32, z: f64, up: bool) -> ToolSurface {
    let mut vertices = Vec::new();
    for j in 0..=n {
        for i in 0..=n {
            vertices.push(Vec3::new(
                x0 + size * (f64::from(i) / f64::from(n)),
                y0 + size * (f64::from(j) / f64::from(n)),
                z,
            ));
        }
    }
    let id = |i: u32, j: u32| j * (n + 1) + i;
    let mut triangles = Vec::new();
    for j in 0..n {
        for i in 0..n {
            let (a, b, c, d) = (id(i, j), id(i + 1, j), id(i + 1, j + 1), id(i, j + 1));
            if up {
                triangles.push(tri(a, b, c));
                triangles.push(tri(a, c, d));
            } else {
                triangles.push(tri(a, c, b));
                triangles.push(tri(a, d, c));
            }
        }
    }
    ToolSurface::new(TriMesh::new(vertices, triangles).expect("a valid plate"))
}

/// Two rectangles meeting at 90° along the Y axis: the top face z = 0 for −10 ≤ x ≤ 0
/// (normal +Z) and the side face x = 0 for −10 ≤ z ≤ 0 (normal +X), both for 0 ≤ y ≤ 10.
/// Their shared edge is a convex interior edge, with the pseudo-normal (1, 0, 1)/√2.
pub fn roof() -> ToolSurface {
    let vertices = vec![
        Vec3::new(-10.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 10.0, 0.0),
        Vec3::new(-10.0, 10.0, 0.0),
        Vec3::new(0.0, 0.0, -10.0),
        Vec3::new(0.0, 10.0, -10.0),
    ];
    let triangles = vec![tri(0, 1, 2), tri(0, 2, 3), tri(1, 4, 5), tri(1, 5, 2)];
    ToolSurface::new(TriMesh::new(vertices, triangles).expect("a valid roof"))
}

/// A closed UV sphere around `centre` with its vertices at `radius`, oriented outward:
/// `rings` − 1 rings of `segments` vertices, and a fan at each pole (as FS-107's tests build
/// it). Its faces lie inside the sphere, so a point at `radius` or farther from the centre is
/// outside the tool.
pub fn sphere(centre: Vec3, radius: f64, rings: u32, segments: u32) -> ToolSurface {
    use std::f64::consts::PI;
    let mut vertices = vec![centre + Vec3::new(0.0, 0.0, radius)];
    for i in 1..rings {
        let theta = PI * f64::from(i) / f64::from(rings);
        for j in 0..segments {
            let phi = 2.0 * PI * f64::from(j) / f64::from(segments);
            vertices.push(
                centre
                    + radius
                        * Vec3::new(
                            theta.sin() * phi.cos(),
                            theta.sin() * phi.sin(),
                            theta.cos(),
                        ),
            );
        }
    }
    let south = u32::try_from(vertices.len()).expect("a small mesh");
    vertices.push(centre - Vec3::new(0.0, 0.0, radius));
    // Vertex j of ring i (1 to rings − 1).
    let ring = |i: u32, j: u32| 1 + (i - 1) * segments + j % segments;
    let mut triangles = Vec::new();
    for j in 0..segments {
        triangles.push(tri(0, ring(1, j), ring(1, j + 1)));
    }
    for i in 1..rings - 1 {
        for j in 0..segments {
            let (a, b, c, d) = (
                ring(i, j),
                ring(i + 1, j),
                ring(i + 1, j + 1),
                ring(i, j + 1),
            );
            triangles.push(tri(a, b, c));
            triangles.push(tri(a, c, d));
        }
    }
    for j in 0..segments {
        triangles.push(tri(ring(rings - 1, j), south, ring(rings - 1, j + 1)));
    }
    ToolSurface::new(TriMesh::new(vertices, triangles).expect("a valid sphere"))
}

/// The tool `surface` at rest: no translation.
pub fn at_rest(surface: &ToolSurface) -> ContactTool<'_> {
    ContactTool {
        surface,
        translation: Vec3::zeros(),
    }
}

/// `n` masses of MASS.
pub fn masses(n: usize) -> Vec<f64> {
    vec![MASS; n]
}

/// The pass with t0 = T0 and Δt = DT, into fresh forces.
pub fn run(
    nodes: &[Vec3],
    masses: &[f64],
    tools: &[ContactTool<'_>],
) -> Result<ContactForces, ContactError> {
    let mut forces = ContactForces::new(nodes.len(), tools.len());
    contact_pass(nodes, masses, T0, DT, tools, &mut forces).map(|()| forces)
}

/// A random unit vector, uniform over the sphere's directions.
pub fn random_direction(rng: &mut SplitMix64) -> Vec3 {
    loop {
        let v = Vec3::new(
            rng.uniform(-1.0, 1.0),
            rng.uniform(-1.0, 1.0),
            rng.uniform(-1.0, 1.0),
        );
        let norm = v.norm();
        if norm > 0.1 && norm <= 1.0 {
            return v / norm;
        }
    }
}

/// The gap of a node against a tool with an infinite radius, computed here: formsim-geom's
/// brute-force closest point over every triangle, and the normal of its feature.
pub fn brute_force_gap(tool: &ContactTool<'_>, x: Vec3, t0: f64) -> f64 {
    let q = x - tool.translation;
    let mesh = tool.surface.mesh();
    let closest = closest_brute_force(mesh, q, f64::INFINITY).expect("a mesh with triangles");
    (q - closest.point).dot(&mesh.feature_normal(closest.triangle, closest.feature)) - t0 / 2.0
}

/// The bits of a vector's components.
pub fn bits(v: Vec3) -> [u64; 3] {
    [v.x.to_bits(), v.y.to_bits(), v.z.to_bits()]
}

/// |actual − expected| ≤ rtol |expected|.
pub fn assert_rel(actual: f64, expected: f64, rtol: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= rtol * expected.abs(),
        "{what}: {actual:e}, expected {expected:e} within {rtol:e} relative"
    );
}

/// |actual − expected| ≤ rtol |expected| for vectors: a zero vector is expected exactly, and
/// a direction within about rtol radians.
pub fn assert_vec_rel(actual: Vec3, expected: Vec3, rtol: f64, what: &str) {
    assert!(
        (actual - expected).norm() <= rtol * expected.norm(),
        "{what}: {actual:?}, expected {expected:?} within {rtol:e} relative"
    );
}
