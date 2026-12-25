//! Acceptance tests of the dome (FS-106, criteria 7 and 13): a smoke test of the whole loop
//! with plasticity, contact and output, and its determinism over rayon pools.

mod common;

use std::fs;
use std::path::Path;

use common::{bh250_material, clamps, go_on, hemisphere, results_path, run_to_file, setup};
use formsim_core::math::{Vec2, Vec3};
use formsim_core::testing::THREAD_COUNTS;
use formsim_explicit::{Control, Fixed, FormingSetup, Motion, Outcome, Progress, Stroke, Tool};
use formsim_mesh::Circle;
use formsim_results::{Results, element_areas, nodal_mean, thinning};

/// The stroke's end: 5 mm at 2000 mm/s with ramps of 1 ms, T = S/V + tr.
const END: f64 = 5.0 / 2000.0 + 1e-3;

/// The dome of criterion 7, set up as FS-110's coarse dome but smaller: a circular blank of
/// R 25 mm at z = 0 meshed with h 5 mm (108 elements, mesh.md), t0 1 mm, NIP 7, the BH250
/// curve, its rim clamped in all six degrees of freedom; pressed 5 mm at 2000 mm/s along +Z,
/// with ramps of 1 ms, by a sphere of radius 10 mm whose apex starts 0.1 mm below the blank's
/// lower surface, tessellated with four-fold symmetry. Ten states after the initial one.
fn dome() -> FormingSetup {
    let mesh = Circle {
        centre: Vec2::zeros(),
        radius: 25.0,
    }
    .mesh(0.0, 5.0)
    .expect("a valid circle");
    assert_eq!(mesh.elements.len(), 108, "mesh.md's 108 elements");
    let rim = mesh.boundary_nodes();
    let mut s = setup(mesh, bh250_material(), 7, END);
    s.clamps = clamps(&rim, Fixed::All);
    s.tools = vec![Tool {
        name: "punch".into(),
        mesh: hemisphere(Vec3::new(0.0, 0.0, -10.6), 10.0, 16, 16, true),
        motion: Motion::prescribed(
            Vec3::z(),
            Stroke::new(5.0, 2000.0, 1e-3).expect("a valid stroke"),
        )
        .expect("a valid axis"),
    }];
    s.output_times = (1..=10).map(|k| END * (f64::from(k) / 10.0)).collect();
    s
}

/// Each node's thinning at the last state, the area-weighted mean of its elements'.
fn nodal_thinning(results: &Results) -> Vec<f32> {
    let state = results.state(results.n_states() - 1).expect("a last state");
    let mesh = state.mesh;
    let n_elements = mesh.elements.len();
    let mut element_thinning = vec![0.0; n_elements];
    thinning(
        mesh.initial_thickness,
        state.thickness,
        &mut element_thinning,
    );
    let mut areas = vec![0.0; n_elements];
    element_areas(state.nodes, mesh.elements, &mut areas);
    let mut nodal = vec![0.0; mesh.nodes.len()];
    nodal_mean(mesh.elements, &areas, &element_thinning, &mut nodal);
    nodal
}

#[test]
fn the_dome_runs_to_the_end_with_a_plausible_result() {
    let path = results_path("dome");
    let mut calls: Vec<Progress> = Vec::new();
    let (result, _) = run_to_file(&dome(), &path, |progress: &Progress| {
        calls.push(*progress);
        Control::Continue
    });
    let summary = result.expect("the dome runs to the end");
    assert_eq!(summary.outcome, Outcome::Completed);
    assert!(summary.time >= END, "the run ends at the end time");
    assert!(summary.warnings.is_empty(), "{:?}", summary.warnings);

    // Progress at the start, at a bounded rate between, and at the end (criterion 12).
    let steps: Vec<u64> = calls.iter().map(|c| c.step).collect();
    assert_eq!(steps.first(), Some(&0));
    assert_eq!(steps.last(), Some(&summary.steps));
    assert!(steps.windows(2).all(|w| w[0] < w[1]), "{steps:?}");
    assert!(
        steps.len() >= 3 && steps.len() as u64 <= summary.steps / 100,
        "{} calls in {} steps",
        steps.len(),
        summary.steps
    );
    assert_eq!(calls.last().map(|c| c.energies), Some(summary.energies));

    let results = Results::open(&path).expect("the results open");
    assert_eq!(
        results.n_states(),
        11,
        "t = 0 and ten output times, the last of which is the end time"
    );

    // The balance error at every history row.
    let mut rows = 0;
    for chunk in results.history().chunks() {
        for (time, &error) in chunk.time.iter().zip(chunk.balance_error) {
            assert!(error < 0.01, "balance error {error:e} at t = {time:e} s");
            rows += 1;
        }
    }
    assert!(rows >= 1000, "{rows} history rows");

    let thin = nodal_thinning(&results);
    let mesh = results.mesh().expect("a mesh");
    let (largest_node, largest) = thin
        .iter()
        .copied()
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .expect("nodes");
    assert!(largest > 0.0, "the punch thins the blank: {largest}");
    let [x, y, _] = mesh.nodes[largest_node];
    let radius = f64::from(x).hypot(f64::from(y));
    assert!(
        radius <= 5.0,
        "the largest thinning {largest} lies at node {largest_node}, {radius} mm from the pole"
    );

    // Thinning at nodes that a quarter turn maps onto each other.
    for (a, &[x, y, _]) in mesh.nodes.iter().enumerate() {
        let turned = [-y, x];
        let b = mesh
            .nodes
            .iter()
            .position(|&[u, v, _]| (u - turned[0]).abs() < 1e-4 && (v - turned[1]).abs() < 1e-4)
            .unwrap_or_else(|| panic!("node {a} has a partner a quarter turn on"));
        let difference = (thin[a] - thin[b]).abs();
        assert!(
            difference <= 0.01 * largest,
            "thinning {} at node {a} and {} at node {b}, a quarter turn on: {difference:e} > 1 % \
             of the largest, {largest}",
            thin[a],
            thin[b]
        );
    }
}

#[test]
fn the_dome_gives_the_same_bytes_in_every_pool() {
    let setup = dome();
    // The pools run at the same time, each on a thread of its own, to save time; each run's
    // result does not depend on what else runs.
    let files: Vec<(usize, Vec<u8>)> = std::thread::scope(|scope| {
        let runs: Vec<_> = THREAD_COUNTS
            .iter()
            .map(|&threads| {
                let setup = &setup;
                scope.spawn(move || {
                    let path = results_path(&format!("dome-{threads}-threads"));
                    rayon::ThreadPoolBuilder::new()
                        .num_threads(threads)
                        .build()
                        .expect("a pool")
                        .install(|| run_to_file(setup, &path, go_on))
                        .0
                        .expect("the dome runs to the end");
                    (threads, read(&path))
                })
            })
            .collect();
        runs.into_iter()
            .map(|run| run.join().expect("the run does not panic"))
            .collect()
    });
    let (first_threads, first) = &files[0];
    for (threads, bytes) in &files[1..] {
        assert_eq!(
            bytes.len(),
            first.len(),
            "{threads} threads give {} bytes, {first_threads} give {}",
            bytes.len(),
            first.len()
        );
        if let Some(at) = bytes.iter().zip(first).position(|(a, b)| a != b) {
            panic!("{threads} threads differ from {first_threads} at byte {at}");
        }
    }
}

fn read(path: &Path) -> Vec<u8> {
    fs::read(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}
