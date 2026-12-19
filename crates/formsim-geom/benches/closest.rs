//! The closest-point query that contact calls for every blank node and tool in every time
//! step (FS-107; geometry.md, "Bounding-volume hierarchy"). The baseline for FS-235.
//!
//! The tool is a tessellated sphere of 19 800 triangles and radius 100 mm. The queries are
//! points in the shell 2 mm either side of its surface, as blank nodes near a tool are, with
//! the search radius t0 = 1 mm. A second benchmark queries at an infinite radius, and a third
//! builds the hierarchy.

use std::f64::consts::PI;
use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use formsim_core::math::Vec3;
use formsim_core::testing::SplitMix64;
use formsim_geom::{Bvh, TriMesh, VertexId};

/// The radius of the tool, mm.
const SPHERE_RADIUS: f64 = 100.0;
/// The search radius: the blank's initial thickness t0, mm.
const T0: f64 = 1.0;
/// The queries of one iteration.
const POINTS: usize = 1_000;

/// A closed UV sphere with a vertex at each pole, oriented outward: `rings` - 1 rings of
/// `segments` vertices, and 2 · `segments` · (`rings` - 1) triangles.
fn sphere(rings: u32, segments: u32) -> TriMesh {
    let mut vertices = vec![Vec3::new(0.0, 0.0, SPHERE_RADIUS)];
    for i in 1..rings {
        let theta = PI * f64::from(i) / f64::from(rings);
        for j in 0..segments {
            let phi = 2.0 * PI * f64::from(j) / f64::from(segments);
            vertices.push(
                SPHERE_RADIUS
                    * Vec3::new(
                        theta.sin() * phi.cos(),
                        theta.sin() * phi.sin(),
                        theta.cos(),
                    ),
            );
        }
    }
    let south = u32::try_from(vertices.len()).expect("a small mesh");
    vertices.push(Vec3::new(0.0, 0.0, -SPHERE_RADIUS));
    let ring = |i: u32, j: u32| VertexId::new(1 + (i - 1) * segments + j % segments);
    let pole = VertexId::new;
    let mut triangles = Vec::new();
    for j in 0..segments {
        triangles.push([pole(0), ring(1, j), ring(1, j + 1)]);
    }
    for i in 1..rings - 1 {
        for j in 0..segments {
            let (a, b, c, d) = (
                ring(i, j),
                ring(i + 1, j),
                ring(i + 1, j + 1),
                ring(i, j + 1),
            );
            triangles.push([a, b, c]);
            triangles.push([a, c, d]);
        }
    }
    for j in 0..segments {
        triangles.push([ring(rings - 1, j), pole(south), ring(rings - 1, j + 1)]);
    }
    TriMesh::new(vertices, triangles).expect("a valid sphere")
}

/// Points at a random direction and a distance of 98 to 102 mm from the centre.
fn shell_points(rng: &mut SplitMix64) -> Vec<Vec3> {
    (0..POINTS)
        .map(|_| {
            let z = rng.uniform(-1.0, 1.0);
            let phi = rng.uniform(0.0, 2.0 * PI);
            let r = (1.0 - z * z).sqrt();
            let radius = SPHERE_RADIUS + rng.uniform(-2.0 * T0, 2.0 * T0);
            radius * Vec3::new(r * phi.cos(), r * phi.sin(), z)
        })
        .collect()
}

fn closest(c: &mut Criterion) {
    let mesh = sphere(100, 100);
    assert_eq!(mesh.triangles().len(), 19_800);
    let bvh = Bvh::build(&mesh);
    let points = shell_points(&mut SplitMix64::new(1));
    c.bench_function("closest_1000_points_radius_t0_20k_triangles", |b| {
        b.iter(|| {
            let mut found = 0_usize;
            for &x in &points {
                found += usize::from(black_box(bvh.closest(&mesh, black_box(x), T0)).is_some());
            }
            found
        });
    });
    c.bench_function("closest_1000_points_infinite_radius_20k_triangles", |b| {
        b.iter(|| {
            let mut found = 0_usize;
            for &x in &points {
                found += usize::from(
                    black_box(bvh.closest(&mesh, black_box(x), f64::INFINITY)).is_some(),
                );
            }
            found
        });
    });
    c.bench_function("build_20k_triangles", |b| {
        b.iter(|| Bvh::build(black_box(&mesh)));
    });
}

criterion_group!(benches, closest);
criterion_main!(benches);
