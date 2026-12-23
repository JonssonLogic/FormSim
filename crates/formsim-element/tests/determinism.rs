//! Acceptance test of the mesh pass's determinism (FS-105, criterion 14; R-EXP-02 and
//! ADR-0005, "Determinism"): every output is bit-identical in rayon pools of 1, 2, 3, 7 and 16
//! threads. Every comparison is bit for bit (`f64::to_bits`).

mod common;

use common::{bh250_material, params};
use formsim_core::id::NodeId;
use formsim_core::math::Vec3;
use formsim_core::testing::SplitMix64;
use formsim_element::{ElementStates, Kinematics, StepOutputs, step};

const N: usize = 64;
const STEPS: usize = 3;
const NIP: usize = 7;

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

/// Everything the pass writes, as bits.
fn bits(states: &ElementStates, outputs: &[StepOutputs]) -> Vec<u64> {
    let mut all = Vec::new();
    all.extend(states.thickness().iter().map(|x| x.to_bits()));
    for point in states.points() {
        let s = point.stress;
        all.extend([s.s11, s.s22, s.s12, point.eps_p].map(f64::to_bits));
    }
    all.extend(
        states
            .transverse_shear()
            .iter()
            .flatten()
            .map(|x| x.to_bits()),
    );
    all.extend(states.hourglass().iter().flatten().map(|x| x.to_bits()));
    for o in outputs {
        all.extend(o.forces().iter().flatten().map(|x| x.to_bits()));
        all.extend(o.time_steps().iter().map(|x| x.to_bits()));
        all.extend(o.hourglass_energy().iter().map(|x| x.to_bits()));
        all.extend(o.beyond_table().iter().map(|&b| u64::from(b)));
    }
    all
}

/// STEPS steps of the pass with random velocities and angular velocities (SplitMix64 seed 1),
/// large enough to yield, in a pool of `threads` threads.
fn run(threads: usize) -> (ElementStates, Vec<StepOutputs>) {
    let (mut x, elements) = mesh();
    let mut rng = SplitMix64::new(1);
    let mut random = |scale: f64| {
        Vec3::new(
            rng.uniform(-scale, scale),
            rng.uniform(-scale, scale),
            rng.uniform(-scale, scale),
        )
    };
    let dt = 1e-6;
    let p = params(NIP);
    let material = bh250_material();
    let mut states = ElementStates::new(elements.len(), &p, 1.0);
    let mut all_outputs = Vec::new();
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .expect("a thread pool");
    for _ in 0..STEPS {
        let v: Vec<Vec3> = x.iter().map(|_| random(1e4)).collect();
        let omega: Vec<Vec3> = x.iter().map(|_| random(1e4)).collect();
        let x_next: Vec<Vec3> = x.iter().zip(&v).map(|(xi, vi)| xi + dt * vi).collect();
        let mut outputs = StepOutputs::new(elements.len());
        let kinematics = Kinematics {
            x_n: &x,
            x_next: &x_next,
            velocity: &v,
            angular_velocity: &omega,
            dt,
        };
        pool.install(|| {
            step(
                &elements,
                &kinematics,
                &material,
                7.85e-9,
                &p,
                &mut states,
                &mut outputs,
            )
        })
        .expect("no element fails");
        all_outputs.push(outputs);
        x = x_next;
    }
    (states, all_outputs)
}

/// Criterion 14.
#[test]
fn mesh_pass_is_bit_identical_for_any_thread_count() {
    let (states, outputs) = run(1);
    // The run is what the criterion asks for: plastic, with hourglass energy.
    let plastic = states.points().iter().filter(|p| p.eps_p > 0.0).count();
    assert!(
        plastic > states.points().len() / 2,
        "{plastic} of {} points yield",
        states.points().len()
    );
    assert!(
        outputs
            .iter()
            .all(|o| o.hourglass_energy().iter().any(|e| *e != 0.0)),
        "hourglass energy in every step"
    );
    let reference = bits(&states, &outputs);
    for threads in [2, 3, 7, 16] {
        let (states, outputs) = run(threads);
        let actual = bits(&states, &outputs);
        assert_eq!(actual.len(), reference.len());
        if let Some(k) = (0..actual.len()).find(|&k| actual[k] != reference[k]) {
            panic!(
                "{threads} threads: value {k} differs: {:e} against {:e} with 1 thread",
                f64::from_bits(actual[k]),
                f64::from_bits(reference[k])
            );
        }
    }
}
