//! Acceptance tests of the failure checks (FS-106, criterion 9; explicit.md, "Central
//! differences", "Failure checks"): an inverted element, a collapsing time step and a node
//! that crosses a tool each stop the run with an error that names the element or node (and
//! the tool) and the step; the results file then holds every state written before.
//!
//! The fourth check, a non-finite acceleration, is the backstop for the forces and moments,
//! which the element pass does not check for finite values (FS-262). No test input is known
//! that reaches it before an earlier check fails, so unit tests in `src/run.rs` put a NaN into
//! an acceleration and into an angular acceleration.

mod common;

use std::path::Path;

use common::{
    clamps, go_on, plate, rectangle, results_path, run_to_file, setup, table_material, translating,
};
use formsim_contact::ContactError;
use formsim_core::id::{ElemId, NodeId, ToolId};
use formsim_core::math::Vec3;
use formsim_element::{ElementError, ShellParams};
use formsim_explicit::{ExplicitError, Fixed, FormingSetup, Motion, Solver, Stroke, Tool};
use formsim_results::{FileEnd, Results};

/// The most steps that the collapsing square may take before its time step collapses.
const COLLAPSE_CAP: u64 = 1000;

/// A von Mises material that flows at 1 MPa: it offers almost no resistance.
fn soft() -> formsim_material::VonMises {
    table_material(vec![(0.0, 1.0), (1.0, 1.0)])
}

/// Output times every `every` s up to `end`.
fn every(every: f64, end: f64) -> Vec<f64> {
    (1..)
        .map(|k| every * f64::from(k))
        .take_while(|&t| t <= end)
        .collect()
}

/// Checks the results file of a failed run: it opens (finished by the test), holds the
/// states that the writer was given, and each lies before the failed step's time `failed`.
fn check_states_before(path: &Path, states: u64, failed: f64) {
    let results = Results::open(path).expect("the results open");
    assert_eq!(*results.end(), FileEnd::Closed);
    assert!(states >= 3, "{states} states before the failure");
    assert_eq!(results.n_states() as u64, states);
    let times: Vec<f64> = (0..results.n_states())
        .map(|i| results.state(i).expect("a state").time)
        .collect();
    assert_eq!(times[0], 0.0);
    assert!(times.windows(2).all(|w| w[0] < w[1]), "{times:?}");
    assert!(
        *times.last().expect("states") < failed,
        "the last state at {:e} s, the failure at {failed:e} s",
        times.last().expect("states")
    );
}

#[test]
fn an_inverted_element_stops_the_run() {
    // One 10 × 10 mm element with three corners clamped; the fourth, at (10, 10), moves
    // toward the centre at 10⁵ mm/s, through the diagonal between its neighbours. Without
    // hourglass control and with the soft material, nothing holds it back.
    let mesh = rectangle(0.0, 0.0, 10.0, 10.0, 10.0);
    let corner_node = mesh
        .nodes
        .iter()
        .position(|x| *x == Vec3::new(10.0, 10.0, 0.0))
        .expect("the corner (10, 10)");
    let corner = mesh.elements[0]
        .iter()
        .position(|n| n.index() == corner_node)
        .expect("the corner's place in the element");
    let others: Vec<NodeId> = (0..4)
        .filter(|&n| n != corner_node)
        .map(|n| NodeId::new(n as u32))
        .collect();
    let mut velocities = vec![Vec3::zeros(); 4];
    velocities[corner_node] = Vec3::new(-1.0, -1.0, 0.0).normalize() * 1e5;
    let mut s = setup(mesh, soft(), 3, 1e-3);
    s.shell = ShellParams::new(3, 0.0, 0.0, 0.0).expect("valid parameters");
    s.clamps = clamps(&others, Fixed::All);
    s.initial_velocities = translating(velocities);
    s.output_times = every(1e-5, 1e-3);

    let path = results_path("inverted");
    let (result, written) = run_to_file(&s, &path, go_on);
    let error = result.expect_err("the element inverts");
    let ExplicitError::Element {
        step,
        time,
        error:
            ElementError::InvalidCorner {
                element,
                corner: failed_corner,
                jacobian,
            },
    } = &error
    else {
        panic!("not an inverted element: {error}");
    };
    assert_eq!(*element, ElemId::new(0));
    assert_eq!(*failed_corner, corner, "the moving corner");
    assert!(*jacobian <= 0.0);
    let message = error.to_string();
    assert!(message.contains(&format!("in step {step} ")), "{message}");
    assert!(message.contains("element 0 is inverted"), "{message}");
    check_states_before(&path, written.states, *time);
}

#[test]
fn a_collapsing_time_step_stops_the_run() {
    // One free 10 × 10 mm square of the soft material contracts toward its centre at
    // ε̇ = 3·10⁴ /s: each step shrinks it by about 5 %, and its Δte with it.
    let mesh = rectangle(0.0, 0.0, 10.0, 10.0, 10.0);
    let centre = Vec3::new(5.0, 5.0, 0.0);
    let velocities = mesh.nodes.iter().map(|x| (x - centre) * -3e4).collect();
    let mut s = setup(mesh, soft(), 3, 1e-3);
    s.initial_velocities = translating(velocities);
    s.output_times = every(1e-5, 1e-3);

    // First a solver with a cap on the steps: the square shrinks by about the same ratio in
    // each step, so its time never reaches the end time, and without the check a run would
    // not end.
    let mut solver = Solver::new(&s).expect("a valid setup");
    let failure = loop {
        if let Err(error) = solver.step() {
            break error;
        }
        assert!(
            solver.steps() < COLLAPSE_CAP,
            "no failure within {COLLAPSE_CAP} steps; the time step is {:e} s, the first {:e} s",
            solver.next_time_step(),
            solver.first_time_step()
        );
    };
    assert!(
        matches!(failure, ExplicitError::TimeStepCollapse { .. }),
        "{failure}"
    );

    // Then through run, which writes the states before the failure.
    let path = results_path("collapse");
    let (result, written) = run_to_file(&s, &path, go_on);
    let error = result.expect_err("the time step collapses");
    let ExplicitError::TimeStepCollapse {
        step,
        time,
        element,
        time_step,
        first,
    } = &error
    else {
        panic!("not a collapsing time step: {error}");
    };
    assert_eq!(*element, ElemId::new(0));
    assert!(*time_step < 0.01 * first);
    let message = error.to_string();
    assert!(message.contains(&format!("in step {step} ")), "{message}");
    assert!(message.contains("at element 0"), "{message}");
    assert_eq!(
        message,
        failure.to_string(),
        "the same failure as the solver's"
    );
    check_states_before(&path, written.states, *time);
}

#[test]
fn a_node_that_crosses_a_tool_stops_the_run() {
    // A free 10 × 10 mm plate in 4 × 4 elements; a flat tool under it rises at 7·10⁵ mm/s,
    // about 0.3 mm per step, from 2 mm under its lower surface: the penalty cannot push the
    // nodes away fast enough, and they pass through the tool's surface.
    let mesh = rectangle(0.0, 0.0, 10.0, 10.0, 2.5);
    let mut s = setup(mesh, soft(), 3, 1e-5);
    s.tools = vec![Tool {
        name: "lower".into(),
        mesh: plate(-5.0, -5.0, 20.0, 4, -2.5, true),
        motion: Motion::prescribed(
            Vec3::z(),
            Stroke::new(5.0, 7e5, 0.0).expect("a valid stroke"),
        )
        .expect("a valid axis"),
    }];
    s.output_times = every(1e-6, 1e-5);
    assert_crossing(&s);
}

fn assert_crossing(s: &FormingSetup) {
    let path = results_path("crossing");
    let (result, written) = run_to_file(s, &path, go_on);
    let error = result.expect_err("a node crosses the tool");
    let ExplicitError::Contact {
        step,
        time,
        error:
            ContactError::Crossing {
                node,
                tool,
                distance,
            },
    } = &error
    else {
        panic!("not a crossing: {error}");
    };
    assert_eq!(*tool, ToolId::new(0));
    assert!(*distance < 0.0);
    let message = error.to_string();
    assert!(message.contains(&format!("in step {step} ")), "{message}");
    assert!(
        message.contains(&format!(
            "node {} has passed through the surface of tool 0",
            node.0
        )),
        "{message}"
    );
    check_states_before(&path, written.states, *time);
}
