//! Benchmark of the mesh pass `step` on a 100 × 100 mesh with the BH250 curve and NIP 7: an
//! elastic step and a plastic step from a stress-free blank, in rayon's default pool. The
//! explicit loop calls `step` once per time step, so these numbers are the baseline of the
//! element's cost (FS-105; FS-235 tracks them).

use std::hint::black_box;

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use formsim_core::id::NodeId;
use formsim_core::math::Vec3;
use formsim_core::testing::SplitMix64;
use formsim_element::{ElementStates, Kinematics, ShellParams, StepOutputs, step};
use formsim_material::{Elastic, Hardening, HardeningTable, VonMises};

/// The mesh is N × N unit squares.
const N: usize = 100;
/// The time step, in s.
const DT: f64 = 1e-6;
/// Steel's density, in t/mm³.
const DENSITY: f64 = 7.85e-9;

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

/// An N × N mesh of unit squares in the XY plane; node (i, j) is j(N + 1) + i.
fn mesh() -> (Vec<Vec3>, Vec<[NodeId; 4]>) {
    let row = N + 1;
    let nodes = (0..row * row)
        .map(|n| Vec3::new((n % row) as f64, (n / row) as f64, 0.0))
        .collect();
    let mut elements = Vec::with_capacity(N * N);
    for j in 0..N {
        for i in 0..N {
            let n0 = (j * row + i) as u32;
            let r = row as u32;
            elements.push([n0, n0 + 1, n0 + r + 1, n0 + r].map(NodeId));
        }
    }
    (nodes, elements)
}

/// The nodal kinematics of one step: x_n, x_{n+1}, and the velocities and angular
/// velocities.
struct Motion {
    x_n: Vec<Vec3>,
    x_next: Vec<Vec3>,
    velocity: Vec<Vec3>,
    angular_velocity: Vec<Vec3>,
}

/// The kinematics of one step from `x_n` with random velocities and angular velocities of up
/// to `scale` (mm/s and rad/s; SplitMix64 seed 1): 10 keeps every point elastic, 10⁴ makes
/// most of them yield.
fn motion(x_n: &[Vec3], scale: f64) -> Motion {
    let mut rng = SplitMix64::new(1);
    let mut random = || {
        Vec3::new(
            rng.uniform(-scale, scale),
            rng.uniform(-scale, scale),
            rng.uniform(-scale, scale),
        )
    };
    let velocity: Vec<Vec3> = x_n.iter().map(|_| random()).collect();
    let angular_velocity: Vec<Vec3> = x_n.iter().map(|_| random()).collect();
    let x_next = x_n.iter().zip(&velocity).map(|(x, v)| x + DT * v).collect();
    Motion {
        x_n: x_n.to_vec(),
        x_next,
        velocity,
        angular_velocity,
    }
}

fn mesh_pass(c: &mut Criterion) {
    let material = VonMises {
        elastic: Elastic::new(207_000.0, 0.28).expect("valid elastic constants"),
        hardening: Hardening::Table(HardeningTable::new(bh250()).expect("a valid table")),
    };
    let params = ShellParams::new(7, 0.05, 0.05, 0.05).expect("valid parameters");
    let (x0, elements) = mesh();
    let fresh = ElementStates::new(elements.len(), &params, 1.0);

    for (name, scale, plastic) in [
        ("step_elastic_100x100_nip7_bh250", 10.0, false),
        ("step_plastic_100x100_nip7_bh250", 1e4, true),
    ] {
        let m = motion(&x0, scale);
        let kinematics = Kinematics {
            x_n: &m.x_n,
            x_next: &m.x_next,
            velocity: &m.velocity,
            angular_velocity: &m.angular_velocity,
            dt: DT,
        };
        let mut outputs = StepOutputs::new(elements.len());

        // The step is what its name says.
        let mut states = fresh.clone();
        step(
            &elements,
            &kinematics,
            &material,
            DENSITY,
            &params,
            &mut states,
            &mut outputs,
        )
        .expect("no element fails");
        let yielded = states.points().iter().filter(|p| p.eps_p > 0.0).count();
        assert_eq!(yielded > states.points().len() / 2, plastic, "{name}");
        assert!(plastic || yielded == 0, "{name}: {yielded} points yield");

        c.bench_function(name, |b| {
            b.iter_batched_ref(
                || fresh.clone(),
                |states| {
                    step(
                        black_box(&elements),
                        black_box(&kinematics),
                        &material,
                        DENSITY,
                        &params,
                        states,
                        &mut outputs,
                    )
                },
                BatchSize::LargeInput,
            );
        });
    }
}

criterion_group!(benches, mesh_pass);
criterion_main!(benches);
