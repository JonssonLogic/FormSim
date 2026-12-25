//! Benchmark of one time step of the explicit solver (FS-106) on a 100 × 100 mesh with one
//! tool, in rayon's default pool: the element pass, the gather, the contact pass, the
//! central-difference updates and the energies. FS-235 tracks it.
//!
//! The blank is 100 × 100 mm of 1 mm elements, t0 1 mm, NIP 7, the BH250 curve, its rim
//! clamped; a hemispherical punch of radius 25 mm, which starts touching its lower surface,
//! presses it along +Z at 2000 mm/s with ramps of 1 ms. The measured step starts from the
//! state after 200 steps, when the punch is in contact and the blank moves, cloned for each
//! iteration so that every iteration takes the same step.

use std::f64::consts::FRAC_PI_2;

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use formsim_core::math::{Vec2, Vec3};
use formsim_element::ShellParams;
use formsim_explicit::{Clamp, Fixed, FormingSetup, Motion, Solver, Stroke, Tool};
use formsim_geom::{TriMesh, VertexId};
use formsim_material::{Elastic, Hardening, HardeningTable, VonMises};
use formsim_mesh::Rectangle;

/// Steps taken before the measured one.
const WARM_STEPS: usize = 200;

/// The BH250 curve of formsim-material's test data: 251 points (ε̄p, σy in MPa).
fn bh250() -> Vec<(f64, f64)> {
    include_str!("../../formsim-material/tests/data/bh250.csv")
        .lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("eps_p"))
        .map(|line| {
            let (eps_p, sigma_y) = line.split_once(',').expect("two columns");
            (
                eps_p.parse().expect("ε̄p is a number"),
                sigma_y.parse().expect("σy is a number"),
            )
        })
        .collect()
}

/// The upper half of the sphere of radius `r` about `centre`, normals outward: 32 rings from
/// the pole to the equator, 128 vertices each.
fn upper_hemisphere(centre: Vec3, r: f64) -> TriMesh {
    let (rings, around) = (32_u32, 128_u32);
    let mut vertices = vec![centre + Vec3::new(0.0, 0.0, r)];
    for k in 1..=rings {
        let alpha = FRAC_PI_2 * (f64::from(k) / f64::from(rings));
        for j in 0..around {
            let phi = 4.0 * FRAC_PI_2 * (f64::from(j) / f64::from(around));
            vertices.push(
                centre
                    + Vec3::new(
                        r * alpha.sin() * phi.cos(),
                        r * alpha.sin() * phi.sin(),
                        r * alpha.cos(),
                    ),
            );
        }
    }
    let ring = |k: u32, j: u32| VertexId::new(1 + (k - 1) * around + j % around);
    let mut triangles = Vec::new();
    for j in 0..around {
        triangles.push([VertexId::new(0), ring(1, j), ring(1, j + 1)]);
    }
    for k in 1..rings {
        for j in 0..around {
            let (a, b) = (ring(k, j), ring(k, j + 1));
            let (c, d) = (ring(k + 1, j + 1), ring(k + 1, j));
            triangles.push([a, d, c]);
            triangles.push([a, c, b]);
        }
    }
    TriMesh::new(vertices, triangles).expect("a valid hemisphere")
}

fn setup() -> FormingSetup {
    let mesh = Rectangle {
        corner: Vec2::new(-50.0, -50.0),
        width: 100.0,
        height: 100.0,
    }
    .mesh(0.0, 1.0)
    .expect("a valid rectangle");
    assert_eq!(mesh.elements.len(), 100 * 100);
    let clamps = mesh
        .boundary_nodes()
        .into_iter()
        .map(|node| Clamp {
            node,
            fixed: Fixed::All,
        })
        .collect();
    FormingSetup {
        mesh,
        thickness: 1.0,
        density: 7.85e-9,
        material: VonMises {
            elastic: Elastic::new(207_000.0, 0.28).expect("valid elastic constants"),
            hardening: Hardening::Table(HardeningTable::new(bh250()).expect("a valid table")),
        },
        shell: ShellParams::new(7, 0.05, 0.05, 0.05).expect("valid parameters"),
        clamps,
        tools: vec![Tool {
            name: "punch".into(),
            mesh: upper_hemisphere(Vec3::new(0.0, 0.0, -25.5), 25.0),
            motion: Motion::prescribed(
                Vec3::z(),
                Stroke::new(20.0, 2000.0, 1e-3).expect("a valid stroke"),
            )
            .expect("a valid axis"),
        }],
        end_time: 1.0,
        time_step_factor: 0.9,
        output_times: Vec::new(),
        initial_velocities: None,
    }
}

fn one_step(c: &mut Criterion) {
    let mut solver = Solver::new(&setup()).expect("a valid setup");
    for _ in 0..WARM_STEPS {
        solver.step().expect("no failure");
    }
    assert!(
        solver.tool_forces()[0].z > 0.0,
        "the punch is in contact after {WARM_STEPS} steps"
    );
    c.bench_function("solver_step_100x100_nip7_bh250_one_tool", |b| {
        b.iter_batched_ref(
            || solver.clone(),
            |solver| solver.step().expect("no failure"),
            BatchSize::LargeInput,
        );
    });
}

criterion_group!(benches, one_step);
criterion_main!(benches);
