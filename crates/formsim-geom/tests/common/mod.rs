//! What the acceptance tests share: STL writers, meshes to read or build, an independent model
//! of the normals, and comparisons.

#![allow(dead_code, reason = "each test file uses a part of the helpers")]

use std::fmt::Write as _;

use formsim_core::math::Vec3;
use formsim_core::testing::SplitMix64;
use formsim_geom::{TriMesh, VertexId};

/// A facet of an STL file: the stored normal and the three corners.
#[derive(Clone, Copy, Debug)]
pub struct Facet {
    /// The normal stored in the file, which the import does not use.
    pub normal: [f32; 3],
    /// The corners, in the file's order.
    pub corners: [[f32; 3]; 3],
}

/// A facet with the stored normal (0, 0, 0), which many exporters write.
pub fn facet(corners: [[f32; 3]; 3]) -> Facet {
    Facet {
        normal: [0.0; 3],
        corners,
    }
}

/// A binary STL file: an 80-byte header that starts with `header`, the little-endian triangle
/// count, and 50 bytes per facet.
pub fn binary_stl(header: &[u8], facets: &[Facet]) -> Vec<u8> {
    let mut bytes = vec![0_u8; 80];
    bytes[..header.len()].copy_from_slice(header);
    let count = u32::try_from(facets.len()).expect("a small test file");
    bytes.extend_from_slice(&count.to_le_bytes());
    for facet in facets {
        for point in std::iter::once(&facet.normal).chain(&facet.corners) {
            for value in point {
                bytes.extend_from_slice(&value.to_le_bytes());
            }
        }
        bytes.extend_from_slice(&0_u16.to_le_bytes());
    }
    bytes
}

/// An ASCII STL file with one solid per entry (name, facets). Numbers are written with `{}`,
/// the shortest text that parses back to the same f32.
pub fn ascii_stl(solids: &[(&str, &[Facet])]) -> String {
    let mut text = String::new();
    for (name, facets) in solids {
        writeln!(text, "solid {name}").expect("a String takes any text");
        for facet in *facets {
            let [nx, ny, nz] = facet.normal;
            writeln!(text, "  facet normal {nx} {ny} {nz}").expect("a String takes any text");
            text.push_str("    outer loop\n");
            for [x, y, z] in facet.corners {
                writeln!(text, "      vertex {x} {y} {z}").expect("a String takes any text");
            }
            text.push_str("    endloop\n  endfacet\n");
        }
        writeln!(text, "endsolid {name}").expect("a String takes any text");
    }
    text
}

/// The cube [−1, 1]³ as 12 facets, two per face, counterclockwise seen from outside, with the
/// outward face normals stored.
pub fn cube_facets() -> Vec<Facet> {
    // Each face as (outward normal, its corners counterclockwise seen from outside).
    let faces: [([f32; 3], [[f32; 3]; 4]); 6] = [
        (
            [0.0, 0.0, 1.0],
            [
                [-1.0, -1.0, 1.0],
                [1.0, -1.0, 1.0],
                [1.0, 1.0, 1.0],
                [-1.0, 1.0, 1.0],
            ],
        ),
        (
            [0.0, 0.0, -1.0],
            [
                [-1.0, -1.0, -1.0],
                [-1.0, 1.0, -1.0],
                [1.0, 1.0, -1.0],
                [1.0, -1.0, -1.0],
            ],
        ),
        (
            [1.0, 0.0, 0.0],
            [
                [1.0, -1.0, -1.0],
                [1.0, 1.0, -1.0],
                [1.0, 1.0, 1.0],
                [1.0, -1.0, 1.0],
            ],
        ),
        (
            [-1.0, 0.0, 0.0],
            [
                [-1.0, -1.0, -1.0],
                [-1.0, -1.0, 1.0],
                [-1.0, 1.0, 1.0],
                [-1.0, 1.0, -1.0],
            ],
        ),
        (
            [0.0, 1.0, 0.0],
            [
                [-1.0, 1.0, -1.0],
                [-1.0, 1.0, 1.0],
                [1.0, 1.0, 1.0],
                [1.0, 1.0, -1.0],
            ],
        ),
        (
            [0.0, -1.0, 0.0],
            [
                [-1.0, -1.0, -1.0],
                [1.0, -1.0, -1.0],
                [1.0, -1.0, 1.0],
                [-1.0, -1.0, 1.0],
            ],
        ),
    ];
    faces
        .iter()
        .flat_map(|&(normal, [p0, p1, p2, p3])| {
            [
                Facet {
                    normal,
                    corners: [p0, p1, p2],
                },
                Facet {
                    normal,
                    corners: [p0, p2, p3],
                },
            ]
        })
        .collect()
}

/// The welded corners in order of first appearance (triangle order, then corner order), with
/// −0.0 made +0.0; every facet must be non-degenerate.
pub fn first_appearance(facets: &[Facet]) -> Vec<[f32; 3]> {
    let mut vertices: Vec<[f32; 3]> = Vec::new();
    for facet in facets {
        for corner in facet.corners {
            let corner = corner.map(|x| if x == 0.0 { 0.0 } else { x });
            if !vertices
                .iter()
                .any(|v| v.map(f32::to_bits) == corner.map(f32::to_bits))
            {
                vertices.push(corner);
            }
        }
    }
    vertices
}

/// An f32 corner as a Vec3, unscaled.
pub fn to_vec3(corner: [f32; 3]) -> Vec3 {
    Vec3::new(
        f64::from(corner[0]),
        f64::from(corner[1]),
        f64::from(corner[2]),
    )
}

/// The parts of a mesh for `TriMesh::new`: the vertices and the triangles.
pub type Parts = (Vec<Vec3>, Vec<[VertexId; 3]>);

/// The triangle (a, b, c) of vertex numbers.
pub fn tri(a: u32, b: u32, c: u32) -> [VertexId; 3] {
    [VertexId::new(a), VertexId::new(b), VertexId::new(c)]
}

/// The fan of FS-107's criterion 7: triangles from the origin to (2, 0, 0), (0, 1, 0) and
/// (−1, −1, 1), with angles 90°, 125.26° and 125.26° at the origin, which is an interior
/// vertex; the three outer edges are boundary edges.
pub fn fan() -> Parts {
    let vertices = vec![
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(2.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(-1.0, -1.0, 1.0),
    ];
    (vertices, vec![tri(0, 1, 2), tri(0, 2, 3), tri(0, 3, 1)])
}

/// A closed UV sphere of radius 1 with a single vertex at each pole: `rings` − 1 rings of
/// `segments` vertices, fans at the poles; 2·segments·(rings − 1) triangles, oriented outward.
pub fn sphere(rings: u32, segments: u32) -> Parts {
    use std::f64::consts::PI;
    let mut vertices = vec![Vec3::new(0.0, 0.0, 1.0)];
    for i in 1..rings {
        let theta = PI * f64::from(i) / f64::from(rings);
        for j in 0..segments {
            let phi = 2.0 * PI * f64::from(j) / f64::from(segments);
            vertices.push(Vec3::new(
                theta.sin() * phi.cos(),
                theta.sin() * phi.sin(),
                theta.cos(),
            ));
        }
    }
    let south = u32::try_from(vertices.len()).expect("a small mesh");
    vertices.push(Vec3::new(0.0, 0.0, -1.0));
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
    (vertices, triangles)
}

/// An open surface z = h(x, y) over an `nx` by `ny` grid of unit squares, with the random
/// heights `rng.uniform(0.0, height)`, each square split into two triangles oriented toward
/// +z.
pub fn height_field(nx: u32, ny: u32, height: f64, rng: &mut SplitMix64) -> Parts {
    let mut vertices = Vec::new();
    for j in 0..=ny {
        for i in 0..=nx {
            vertices.push(Vec3::new(
                f64::from(i),
                f64::from(j),
                rng.uniform(0.0, height),
            ));
        }
    }
    let at = |i: u32, j: u32| j * (nx + 1) + i;
    let mut triangles = Vec::new();
    for j in 0..ny {
        for i in 0..nx {
            let (p00, p10, p11, p01) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
            triangles.push(tri(p00, p10, p11));
            triangles.push(tri(p00, p11, p01));
        }
    }
    (vertices, triangles)
}

/// A mesh built with `TriMesh::new`, which must accept it.
pub fn mesh(parts: Parts) -> TriMesh {
    TriMesh::new(parts.0, parts.1).unwrap_or_else(|error| panic!("a valid test mesh: {error}"))
}

/// The normals and the boundary of a mesh, computed here from geometry.md's definitions with
/// plain loops, apart from `TriMesh`.
pub struct Model {
    triangles: Vec<[usize; 3]>,
    faces: Vec<Vec3>,
    /// Per triangle and edge k (corner k to corner k + 1), the other triangle of the edge.
    neighbours: Vec<[Option<usize>; 3]>,
    vertex_normals: Vec<Vec3>,
    vertex_on_boundary: Vec<bool>,
}

impl Model {
    /// The model of the mesh (vertices, triangles).
    pub fn new(vertices: &[Vec3], triangles: &[[VertexId; 3]]) -> Model {
        let triangles: Vec<[usize; 3]> = triangles.iter().map(|t| t.map(VertexId::index)).collect();
        let corner = |t: usize, k: usize| vertices[triangles[t][k % 3]];
        let faces: Vec<Vec3> = (0..triangles.len())
            .map(|t| {
                let (v0, v1, v2) = (corner(t, 0), corner(t, 1), corner(t, 2));
                (v1 - v0).cross(&(v2 - v0)).normalize()
            })
            .collect();
        let neighbours: Vec<[Option<usize>; 3]> = (0..triangles.len())
            .map(|t| {
                [0, 1, 2].map(|k| {
                    let (a, b) = (triangles[t][k], triangles[t][(k + 1) % 3]);
                    (0..triangles.len()).find(|&u| {
                        u != t
                            && (0..3)
                                .any(|m| triangles[u][m] == b && triangles[u][(m + 1) % 3] == a)
                    })
                })
            })
            .collect();
        let mut vertex_normals = vec![Vec3::zeros(); vertices.len()];
        let mut vertex_on_boundary = vec![false; vertices.len()];
        for (t, triangle) in triangles.iter().enumerate() {
            for k in 0..3 {
                let e1 = corner(t, k + 1) - corner(t, k);
                let e2 = corner(t, k + 2) - corner(t, k);
                let angle = (e1.dot(&e2) / (e1.norm() * e2.norm()))
                    .clamp(-1.0, 1.0)
                    .acos();
                vertex_normals[triangle[k]] += angle * faces[t];
                if neighbours[t][k].is_none() {
                    vertex_on_boundary[triangle[k]] = true;
                    vertex_on_boundary[triangle[(k + 1) % 3]] = true;
                }
            }
        }
        Model {
            triangles,
            faces,
            neighbours,
            vertex_normals,
            vertex_on_boundary,
        }
    }

    /// The face normal by the right-hand rule.
    pub fn face(&self, t: usize) -> Vec3 {
        self.faces[t]
    }

    /// The pseudo-normal of edge k of triangle t: the normalised sum of its two face normals,
    /// or the face normal on a boundary edge.
    pub fn edge(&self, t: usize, k: usize) -> Vec3 {
        match self.neighbours[t][k] {
            Some(u) => (self.faces[t] + self.faces[u]).normalize(),
            None => self.faces[t],
        }
    }

    /// The angle-weighted pseudo-normal of vertex v.
    pub fn vertex(&self, v: usize) -> Vec3 {
        self.vertex_normals[v].normalize()
    }

    /// Edge k of triangle t belongs to t only.
    pub fn edge_on_boundary(&self, t: usize, k: usize) -> bool {
        self.neighbours[t][k].is_none()
    }

    /// Vertex v lies on a boundary edge.
    pub fn vertex_on_boundary(&self, v: usize) -> bool {
        self.vertex_on_boundary[v]
    }

    /// The number of boundary edges.
    pub fn boundary_edges(&self) -> usize {
        self.neighbours
            .iter()
            .flatten()
            .filter(|n| n.is_none())
            .count()
    }

    /// The vertex number of corner k of triangle t.
    pub fn vertex_of(&self, t: usize, k: usize) -> usize {
        self.triangles[t][k]
    }
}

/// Asserts |actual − expected| <= rtol·|expected|, or <= atol where the expected value is 0.
pub fn assert_close(actual: f64, expected: f64, rtol: f64, atol: f64, what: &str) {
    let tolerance = if expected == 0.0 {
        atol
    } else {
        rtol * expected.abs()
    };
    assert!(
        (actual - expected).abs() <= tolerance,
        "{what}: {actual:e}, expected {expected:e} within {tolerance:e}"
    );
}

/// Asserts |actual − expected| <= tolerance, as vectors.
pub fn assert_vec_close(actual: Vec3, expected: Vec3, tolerance: f64, what: &str) {
    assert!(
        (actual - expected).norm() <= tolerance,
        "{what}: {actual:?}, expected {expected:?} within {tolerance:e}"
    );
}

/// The bits of a vector's components, for comparisons bit for bit.
pub fn bits(v: Vec3) -> [u64; 3] {
    [v.x.to_bits(), v.y.to_bits(), v.z.to_bits()]
}
