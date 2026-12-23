//! Acceptance test of the mesh pass's determinism (FS-105, criterion 14; R-EXP-02 and
//! ADR-0005, "Determinism"): every output of `step`, and the time steps of `time_steps`, are
//! bit-identical in rayon pools of 1, 2, 3, 7 and 16 threads. formsim-core's
//! `check_thread_counts` runs the pools and compares the bits.

mod common;

use common::{bh250_material, params};
use formsim_core::id::NodeId;
use formsim_core::math::Vec3;
use formsim_core::testing::{SplitMix64, THREAD_COUNTS, check_thread_counts};
use formsim_element::{ElementStates, Kinematics, StepOutputs, step, time_steps};

const N: usize = 64;
const STEPS: usize = 3;
const NIP: usize = 7;
const DENSITY: f64 = 7.85e-9;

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

/// What a run writes: the time steps at x0, the outputs of each step, and the states after
/// the last one.
struct Run {
    initial_time_steps: Vec<f64>,
    outputs: Vec<StepOutputs>,
    states: ElementStates,
}

/// `time_steps` at x0, then STEPS steps of the pass with random velocities and angular
/// velocities (SplitMix64 seed 1), large enough to yield, all in the current rayon pool.
fn run() -> Run {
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
    let mut initial_time_steps = vec![0.0; elements.len()];
    time_steps(
        &x,
        &elements,
        &material.elastic,
        DENSITY,
        &mut initial_time_steps,
    );
    let mut states = ElementStates::new(elements.len(), &p, 1.0);
    let mut outputs = Vec::new();
    for _ in 0..STEPS {
        let v: Vec<Vec3> = x.iter().map(|_| random(1e4)).collect();
        let omega: Vec<Vec3> = x.iter().map(|_| random(1e4)).collect();
        let x_next: Vec<Vec3> = x.iter().zip(&v).map(|(xi, vi)| xi + dt * vi).collect();
        let mut out = StepOutputs::new(elements.len());
        let kinematics = Kinematics {
            x_n: &x,
            x_next: &x_next,
            velocity: &v,
            angular_velocity: &omega,
            dt,
        };
        step(
            &elements,
            &kinematics,
            &material,
            DENSITY,
            &p,
            &mut states,
            &mut out,
        )
        .expect("no element fails");
        outputs.push(out);
        x = x_next;
    }
    Run {
        initial_time_steps,
        outputs,
        states,
    }
}

/// Everything a run writes, in a fixed order; `beyond_table` as 0 or 1.
fn values(run: &Run) -> Vec<f64> {
    let mut all = run.initial_time_steps.clone();
    for o in &run.outputs {
        all.extend(o.forces().iter().flatten());
        all.extend(o.time_steps());
        all.extend(o.hourglass_energy());
        all.extend(o.beyond_table().iter().map(|&b| f64::from(u8::from(b))));
    }
    let states = &run.states;
    all.extend(states.thickness());
    for point in states.points() {
        let s = point.stress;
        all.extend([s.s11, s.s22, s.s12, point.eps_p]);
    }
    all.extend(states.transverse_shear().iter().flatten());
    all.extend(states.hourglass().iter().flatten());
    all
}

/// Criterion 14.
#[test]
fn mesh_pass_is_bit_identical_for_any_thread_count() {
    assert_eq!(THREAD_COUNTS, [1, 2, 3, 7, 16], "the criterion's pools");

    // The run is what the criterion asks for: plastic, with hourglass energy in every step.
    let reference = run();
    let points = reference.states.points();
    let plastic = points.iter().filter(|p| p.eps_p > 0.0).count();
    assert!(
        plastic > points.len() / 2,
        "{plastic} of {} points yield",
        points.len()
    );
    assert!(
        reference
            .outputs
            .iter()
            .all(|o| o.hourglass_energy().iter().any(|e| *e != 0.0)),
        "hourglass energy in every step"
    );

    let compared = check_thread_counts(|| values(&run())).unwrap_or_else(|error| panic!("{error}"));
    // Every output is in the comparison: per element, Δte at x0; in each step four slots of
    // six, Δte, ΔEhg and beyond_table; then t, NIP points of four values, two transverse shear
    // stresses and five hourglass resultants.
    let n = N * N;
    assert_eq!(
        compared.len(),
        n + STEPS * (4 * 6 + 3) * n + (1 + 4 * NIP + 2 + 5) * n
    );
    // And rayon's global pool, with as many threads as the machine has, gives the same bits.
    let global = values(&reference);
    assert_eq!(global.len(), compared.len());
    if let Some(k) = (0..global.len()).find(|&k| global[k].to_bits() != compared[k].to_bits()) {
        panic!(
            "the global pool gives value {k} = {:e}, 1 thread {:e}",
            global[k], compared[k]
        );
    }
}
