//! Writes the punch of the M1 dome (benchmarks/dome/README.md): a hemisphere of radius 25 mm
//! about the Z axis, its apex at z = −0.6 mm and its rim, open, at z = −25.6 mm, as a binary STL
//! file in mm whose triangles face outward, away from the sphere's centre.
//!
//! The script needs nothing but Rust's standard library. From the repository's root:
//!
//! ```text
//! rustc --edition 2024 -O --out-dir target benchmarks/dome/punch.rs
//! target/punch benchmarks/dome/tools/punch.stl benchmarks/dome/coarse/tools/punch.stl
//! ```
//!
//! It writes the same bytes to every file it is given. The tests in
//! `crates/formsim-api/tests/m1_dome.rs` include this file and check that the committed STL
//! files are its output.
//!
//! **The surface** is the upper half of an octahedron, its four faces about the Z axis each
//! divided into N² triangles ([`DIVISIONS`]), with every vertex projected onto the sphere. The
//! first face lies between the +X axis, the +Y axis and the apex: its vertices are the points
//! (a, b, c)/√(a² + b² + c²) of the unit sphere, for whole numbers a, b, c ≥ 0 with
//! a + b + c = N, scaled by the radius and moved to the sphere's centre. The other three faces
//! are the first one turned by 90°, 180° and 270° about the Z axis.
//!
//! **The same file on every system:** the coordinates come from +, −, ×, ÷ and √ of whole
//! numbers and the apex's height, which IEEE 754 rounds the same way everywhere, and a quarter
//! turn only swaps two coordinates and changes a sign. Nothing uses sin or cos, whose last bit
//! depends on the system's maths library. So the file is the same on every system, and its
//! four-fold symmetry is exact.

use std::path::PathBuf;
use std::process::ExitCode;

/// The sphere's radius, in mm.
pub const RADIUS: f64 = 25.0;

/// The height z of the apex, in mm: 0.1 mm below the lower surface of the blank, whose
/// mid-surface lies at z = 0 and whose thickness is 1 mm.
pub const APEX_Z: f64 = -0.6;

/// N: each edge of the octahedron's faces is divided into N parts, and each face into N²
/// triangles, so the punch has 4N² triangles. With N = 60 the largest chordal error is about
/// 0.007 mm, below the dome's limit of 0.01 mm.
pub const DIVISIONS: u32 = 60;

/// The start of the file's 80-byte header, which spaces fill up. A binary STL file's header is
/// free text.
const HEADER: &str = "FormSim M1 dome punch: hemisphere R 25 mm, apex at z = -0.6 mm, in mm";

const _: () = assert!(HEADER.len() <= 80, "the header has 80 bytes");

/// The triangles of the punch, three vertices each in mm, counterclockwise seen from outside
/// the sphere: those of the first face, row by row from the apex, then those of the first face
/// turned by 90°, 180° and 270°.
pub fn triangles() -> Vec<[[f32; 3]; 3]> {
    let n = DIVISIONS;
    // Point k of row r, counted from the apex: (a, b, c) = (r − k, k, N − r).
    let point = |r: u32, k: u32| vertex(r - k, k, n - r);
    let mut face = Vec::new();
    for r in 1..=n {
        for k in 0..r {
            // The triangle whose tip points to the apex, then the one beside it, whose tip
            // points away from it.
            face.push([point(r - 1, k), point(r, k), point(r, k + 1)]);
            if k + 1 < r {
                face.push([point(r - 1, k), point(r, k + 1), point(r - 1, k + 1)]);
            }
        }
    }
    (0..4)
        .flat_map(|turns| {
            face.iter()
                .map(move |triangle| triangle.map(|p| turned(p, turns)))
        })
        .collect()
}

/// Vertex (a, b, c) of the first face, a + b + c = N: the point (a, b, c)/√(a² + b² + c²) of
/// the unit sphere, scaled by the radius and moved to the sphere's centre, in f32, as STL
/// stores it.
fn vertex(a: u32, b: u32, c: u32) -> [f32; 3] {
    let (a, b, c) = (f64::from(a), f64::from(b), f64::from(c));
    // Whole numbers far below 2⁵³, so the sum of the squares is exact.
    let length = (a * a + b * b + c * c).sqrt();
    let centre_z = APEX_Z - RADIUS;
    [
        (RADIUS * a / length) as f32,
        (RADIUS * b / length) as f32,
        (centre_z + RADIUS * c / length) as f32,
    ]
}

/// The point `p` turned by `turns` quarter turns about the Z axis, counterclockwise seen from
/// +Z. A quarter turn takes (x, y) to (−y, x), exactly. Adding 0 makes −0 into +0, so that a
/// vertex that two faces share has the same bits in both.
fn turned(p: [f32; 3], turns: u32) -> [f32; 3] {
    let [x, y, z] = p;
    let (x, y) = match turns % 4 {
        0 => (x, y),
        1 => (-y, x),
        2 => (-x, -y),
        _ => (y, -x),
    };
    [x + 0.0, y + 0.0, z]
}

/// The unit normal of a triangle by the right-hand rule, for the file's facet normal. FormSim
/// takes the geometry's normal from the order of the vertices; it reads the stored normal only
/// to count the facets whose stored normal disagrees with that order (the STL import's
/// `flipped_facet_normals`). Other programs may use it.
fn normal(triangle: [[f32; 3]; 3]) -> [f32; 3] {
    let [p, q, r] = triangle.map(|v| v.map(f64::from));
    let (u, v) = (
        [0, 1, 2].map(|i| q[i] - p[i]),
        [0, 1, 2].map(|i| r[i] - p[i]),
    );
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let length = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    n.map(|c| (c / length) as f32)
}

/// The binary STL file of the punch: the 80-byte header, the number of triangles, and per
/// triangle its normal, its three vertices and an attribute of 0, all little-endian.
pub fn stl() -> Vec<u8> {
    let triangles = triangles();
    let count = u32::try_from(triangles.len()).expect("fewer than 2³² triangles");
    let mut bytes = format!("{HEADER:<80}").into_bytes();
    bytes.extend_from_slice(&count.to_le_bytes());
    for triangle in triangles {
        let normal = normal(triangle);
        for value in normal.into_iter().chain(triangle.into_iter().flatten()) {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        bytes.extend_from_slice(&0_u16.to_le_bytes());
    }
    bytes
}

/// Writes the punch to each file named on the command line.
fn main() -> ExitCode {
    let files: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    if files.is_empty() {
        eprintln!("usage: punch <STL file>...: writes the dome's punch to each file");
        return ExitCode::from(2);
    }
    let bytes = stl();
    for file in &files {
        if let Err(error) = std::fs::write(file, &bytes) {
            eprintln!("cannot write {}: {error}", file.display());
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}
