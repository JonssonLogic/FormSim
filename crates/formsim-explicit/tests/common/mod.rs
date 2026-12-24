//! What the acceptance tests share: tool surfaces, materials and blanks, runs into temporary
//! results files, and comparisons.

#![allow(dead_code, reason = "each test file uses some of the helpers")]

use formsim_core::math::Vec3;
use formsim_geom::{TriMesh, VertexId};

/// |actual − expected| <= rel·|expected|.
pub fn assert_rel(actual: f64, expected: f64, rel: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= rel * expected.abs(),
        "{what}: {actual:e}, expected {expected:e} within {rel:e} relative"
    );
}

fn tri(a: u32, b: u32, c: u32) -> [VertexId; 3] {
    [VertexId::new(a), VertexId::new(b), VertexId::new(c)]
}

/// The square plate [x0, x0 + size] × [y0, y0 + size] at the height z, made of n × n squares,
/// each split into two triangles. Its normal is +Z when `up`, else −Z. An open surface: its
/// border is an open boundary.
pub fn plate(x0: f64, y0: f64, size: f64, n: u32, z: f64, up: bool) -> TriMesh {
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
    TriMesh::new(vertices, triangles).expect("a valid plate")
}
