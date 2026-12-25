//! Acceptance tests of the output (FS-106, criterion 8; explicit.md, "Output"): what `run`
//! writes, read back through FS-102's reader, against a solver driven step by step beside it.

mod common;

use common::{
    bh250_material, clamps, go_on, hemisphere, rectangle, results_path, run_to_file, setup,
};
use formsim_core::math::Vec3;
use formsim_explicit::{Fixed, FormingSetup, Motion, Outcome, Solver, Stroke, Tool};
use formsim_results::{FileEnd, OperationKind, Results};

/// The end time: the stroke's end, 1 mm at 1000 mm/s with ramps of 0.2 ms.
const END: f64 = 1.2e-3;

/// A 10 × 10 mm blank about the origin in 4 × 4 elements, t0 1 mm, NIP 3, the BH250 curve,
/// its boundary clamped, pressed 1 mm from below by a sphere of radius 4 mm whose apex starts
/// 0.1 mm below the blank: it yields under the punch. Three output times, in no order.
fn pressed_plate() -> FormingSetup {
    let mesh = rectangle(-5.0, -5.0, 10.0, 10.0, 2.5);
    let boundary = mesh.boundary_nodes();
    let mut s = setup(mesh, bh250_material(), 3, END);
    s.clamps = clamps(&boundary, Fixed::All);
    s.tools = vec![Tool {
        name: "punch".into(),
        mesh: hemisphere(Vec3::new(0.0, 0.0, -4.6), 4.0, 8, 8, true),
        motion: Motion::prescribed(
            Vec3::z(),
            Stroke::new(1.0, 1000.0, 2e-4).expect("a valid stroke"),
        )
        .expect("a valid axis"),
    }];
    s.output_times = vec![0.6e-3, 0.3e-3, 0.9e-3];
    s
}

/// What the file must hold for one state and its history row, from the solver.
struct Expected {
    time: f64,
    nodes: Vec<[f32; 3]>,
    thickness: Vec<f32>,
    stress: Vec<[f32; 3]>,
    plastic_strain: Vec<f32>,
    transverse_shear: Vec<[f32; 2]>,
    tool_positions: Vec<[f32; 3]>,
    time_step: f32,
    energies: [f32; 7],
    balance_error: f32,
    tool_forces: Vec<[f32; 3]>,
    tool_strokes: Vec<f32>,
}

fn f32x3(v: &Vec3) -> [f32; 3] {
    [v.x as f32, v.y as f32, v.z as f32]
}

fn expected(solver: &Solver) -> Expected {
    let states = solver.element_states();
    let e = solver.energies();
    Expected {
        time: solver.time(),
        nodes: solver.positions().iter().map(f32x3).collect(),
        thickness: states.thickness().iter().map(|&t| t as f32).collect(),
        stress: states
            .points()
            .iter()
            .map(|p| {
                [
                    p.stress.s11 as f32,
                    p.stress.s22 as f32,
                    p.stress.s12 as f32,
                ]
            })
            .collect(),
        plastic_strain: states.points().iter().map(|p| p.eps_p as f32).collect(),
        transverse_shear: states
            .transverse_shear()
            .iter()
            .map(|&[a, b]| [a as f32, b as f32])
            .collect(),
        tool_positions: solver.tool_positions().iter().map(f32x3).collect(),
        time_step: solver.time_step() as f32,
        energies: [
            e.kinetic as f32,
            e.internal as f32,
            e.hourglass as f32,
            e.contact as f32,
            e.tool_work as f32,
            e.external_work as f32,
            solver.balance_error() as f32,
        ],
        balance_error: solver.balance_error() as f32,
        tool_forces: solver.tool_forces().iter().map(f32x3).collect(),
        tool_strokes: solver.tool_strokes().iter().map(|&s| s as f32).collect(),
    }
}

/// The states that the run must write: at t = 0, at the first step at or after each output
/// time, and at the first step at or after the end time; from a solver of `setup`.
fn expected_states(setup: &FormingSetup) -> Vec<Expected> {
    let mut times = setup.output_times.clone();
    times.sort_by(f64::total_cmp);
    let mut solver = Solver::new(setup).expect("a valid setup");
    let mut states = vec![expected(&solver)];
    let mut next = 0;
    while solver.time() < setup.end_time {
        solver.step().expect("no failure");
        let mut due = solver.time() >= setup.end_time;
        while next < times.len() && times[next] <= solver.time() {
            next += 1;
            due = true;
        }
        if due {
            states.push(expected(&solver));
        }
    }
    states
}

#[test]
fn the_reader_gives_back_the_mesh_the_tools_the_states_and_the_histories() {
    let setup = pressed_plate();
    let path = results_path("output");
    let (result, written) = run_to_file(&setup, &path, go_on);
    let summary = result.expect("the run completes");
    assert_eq!(summary.outcome, Outcome::Completed);
    let results = Results::open(&path).expect("the results open");
    assert_eq!(*results.end(), FileEnd::Closed);

    // The mesh at t = 0, with the tools' triangle meshes.
    let mesh = results.mesh().expect("a mesh");
    assert_eq!(mesh.integration_points, 3);
    let nodes: Vec<[f32; 3]> = setup.mesh.nodes.iter().map(f32x3).collect();
    assert_eq!(mesh.nodes, &nodes[..]);
    let elements: Vec<[u32; 4]> = setup.mesh.elements.iter().map(|e| e.map(|n| n.0)).collect();
    assert_eq!(mesh.elements, &elements[..]);
    assert_eq!(mesh.initial_thickness, &vec![1.0_f32; elements.len()][..]);
    let operation = results.operation(0).expect("an operation");
    assert_eq!(operation.kind, OperationKind::FORMING);
    assert_eq!(operation.n_tools(), 1);
    let tool = operation.tool(0).expect("a tool");
    let punch = &setup.tools[0].mesh;
    assert_eq!(tool.name, "punch");
    let vertices: Vec<[f32; 3]> = punch.vertices().iter().map(f32x3).collect();
    assert_eq!(tool.vertices, &vertices[..]);
    let triangles: Vec<[u32; 3]> = punch.triangles().iter().map(|t| t.map(|v| v.0)).collect();
    assert_eq!(tool.triangles, &triangles[..]);

    // The states, with their times and every field.
    let expected = expected_states(&setup);
    assert_eq!(expected.len(), 5, "t = 0, three output times and the end");
    assert_eq!(results.n_states(), expected.len());
    assert_eq!(written.states, expected.len() as u64);
    assert_eq!(summary.states, expected.len() as u64);
    for (i, e) in expected.iter().enumerate() {
        let state = results.state(i).expect("a state");
        assert_eq!(state.time, e.time, "state {i}");
        assert_eq!(state.nodes, &e.nodes[..], "state {i}");
        assert_eq!(state.thickness, &e.thickness[..], "state {i}");
        assert_eq!(state.stress, &e.stress[..], "state {i}");
        assert_eq!(state.plastic_strain, &e.plastic_strain[..], "state {i}");
        assert_eq!(state.transverse_shear, &e.transverse_shear[..], "state {i}");
        assert_eq!(state.tool_positions, &e.tool_positions[..], "state {i}");
    }
    let last = expected.last().expect("states");
    assert!(
        last.plastic_strain.iter().any(|&p| p > 0.0),
        "the blank yields"
    );
    assert!(last.transverse_shear.iter().any(|&s| s != [0.0, 0.0]));
    assert_eq!(
        last.tool_positions,
        vec![[0.0, 0.0, 1.0]],
        "the full stroke"
    );
    assert_eq!(summary.time, last.time);

    // The histories: a row at each state's time with the solver's values there, and rows in
    // ascending time, at least as many as states.
    let mut rows = Vec::new();
    for chunk in results.history().chunks() {
        assert_eq!(chunk.n_tools, 1);
        for r in 0..chunk.time.len() {
            rows.push((
                chunk.time[r],
                chunk.time_step[r],
                [
                    chunk.kinetic_energy[r],
                    chunk.internal_energy[r],
                    chunk.hourglass_energy[r],
                    chunk.contact_energy[r],
                    chunk.tool_work[r],
                    chunk.external_work[r],
                    chunk.balance_error[r],
                ],
                chunk.tool_forces[r],
                chunk.tool_strokes[r],
            ));
        }
    }
    assert!(rows.len() >= expected.len());
    assert!(rows.windows(2).all(|w| w[0].0 < w[1].0), "ascending times");
    for e in &expected {
        let row = rows
            .iter()
            .find(|row| row.0 == e.time)
            .unwrap_or_else(|| panic!("a history row at the state's time {:e}", e.time));
        assert_eq!(row.1, e.time_step, "Δt at {:e}", e.time);
        assert_eq!(row.2, e.energies, "energies at {:e}", e.time);
        assert_eq!(row.2[6], e.balance_error);
        assert_eq!(row.3, e.tool_forces[0], "tool force at {:e}", e.time);
        assert_eq!(row.4, e.tool_strokes[0], "stroke at {:e}", e.time);
    }
    assert_eq!(
        rows[0].1, summary.first_time_step as f32,
        "Δt at t = 0 is the first step"
    );
    assert!(
        rows.iter().any(|row| row.3[2] > 0.0),
        "the punch pushes the blank up"
    );
}
