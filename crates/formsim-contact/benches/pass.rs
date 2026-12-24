//! The contact pass that the explicit loop calls in every time step (FS-112; explicit.md,
//! "Contact in M1"). The baseline for FS-235.
//!
//! The tool is a tessellated sphere of 19 800 triangles and radius 100 mm. The blank has
//! 10 000 nodes at random directions, between 100 and 102 mm from the centre (t0 = 1 mm), so
//! that about a quarter of them get a force, none has crossed the surface, about a quarter
//! are within t0 of it without a force, and about half are beyond t0, where the query finds
//! nothing. The benchmark runs in
//! rayon's global pool: set `RAYON_NUM_THREADS` for another thread count.

use std::f64::consts::PI;
use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use formsim_contact::{ContactForces, ContactTool, ToolSurface, contact_pass};
use formsim_core::math::Vec3;
use formsim_core::testing::SplitMix64;
use formsim_geom::{TriMesh, VertexId};

/// The radius of the tool, mm.
const SPHERE_RADIUS: f64 = 100.0;
/// The blank's initial thickness t0, mm.
const T0: f64 = 1.0;
/// The blank's nodes.
const NODES: usize = 10_000;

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

/// Nodes at a random direction and a distance of 100 to 102 mm from the centre.
fn blank_nodes(rng: &mut SplitMix64) -> Vec<Vec3> {
    (0..NODES)
        .map(|_| {
            let z = rng.uniform(-1.0, 1.0);
            let phi = rng.uniform(0.0, 2.0 * PI);
            let r = (1.0 - z * z).sqrt();
            let radius = SPHERE_RADIUS + rng.uniform(0.0, 2.0 * T0);
            radius * Vec3::new(r * phi.cos(), r * phi.sin(), z)
        })
        .collect()
}

fn pass(c: &mut Criterion) {
    let surface = ToolSurface::new(sphere(100, 100));
    assert_eq!(surface.mesh().triangles().len(), 19_800);
    let tools = [ContactTool {
        surface: &surface,
        translation: Vec3::zeros(),
    }];
    let mut rng = SplitMix64::new(1);
    let nodes = blank_nodes(&mut rng);
    let masses: Vec<f64> = (0..NODES).map(|_| rng.uniform(0.5e-8, 2e-8)).collect();
    let mut forces = ContactForces::new(NODES, 1);
    contact_pass(&nodes, &masses, T0, 3e-7, &tools, &mut forces).expect("no crossing");
    let touching = forces
        .node_forces()
        .iter()
        .filter(|f| **f != Vec3::zeros())
        .count();
    assert!(touching > 500, "only {touching} nodes touch the sphere");

    c.bench_function("contact_pass_10000_nodes_sphere_20k_triangles", |b| {
        b.iter(|| {
            contact_pass(
                black_box(&nodes),
                black_box(&masses),
                T0,
                3e-7,
                black_box(&tools),
                &mut forces,
            )
            .expect("no crossing");
        });
    });
}

criterion_group!(benches, pass);
criterion_main!(benches);
