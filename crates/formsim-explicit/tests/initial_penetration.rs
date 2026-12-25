//! Acceptance tests of the initial-penetration check (FS-106, criterion 10; explicit.md,
//! "Contact in M1", "Initial penetration").

mod common;

use common::{elastic_material, go_on, plate, rectangle, results_path, run_to_file, setup};
use formsim_core::id::{NodeId, ToolId};
use formsim_core::math::Vec3;
use formsim_explicit::{ExplicitError, FormingSetup, Motion, Solver, Tool};

/// A fixed tool named `name` with the surface `mesh`.
fn fixed_tool(name: &str, mesh: formsim_geom::TriMesh) -> Tool {
    Tool {
        name: name.into(),
        mesh,
        motion: Motion::Fixed,
    }
}

/// The node at (x, y, 0) of `setup`'s mesh.
fn node_at(setup: &FormingSetup, x: f64, y: f64) -> NodeId {
    let n = setup
        .mesh
        .nodes
        .iter()
        .position(|p| *p == Vec3::new(x, y, 0.0))
        .expect("a node there");
    NodeId::new(n as u32)
}

/// A 10 × 10 mm plate in 4 × 4 elements at z = 0, t0 1 mm, with two small square tools of
/// 2 × 2 mm, normals +Z: tool 0 under the node P at (2.5, 2.5), 0.3 mm below it (gap −0.2 mm,
/// from −t0/2 to −0.01 t0: the blank lies within half its thickness of the tool), and tool 1
/// at the node Q at (7.5, 7.5), 0.2 mm above it (gap −0.7 mm, below −t0/2: Q lies behind the
/// tool's surface). Every other node's closest point lies on a tool's open boundary.
fn two_penetrations() -> (FormingSetup, NodeId, NodeId) {
    let mut s = setup(
        rectangle(0.0, 0.0, 10.0, 10.0, 2.5),
        elastic_material(),
        3,
        1e-3,
    );
    s.tools = vec![
        fixed_tool("close", plate(1.5, 1.5, 2.0, 2, -0.3, true)),
        fixed_tool("behind", plate(6.5, 6.5, 2.0, 2, 0.2, true)),
    ];
    let (p, q) = (node_at(&s, 2.5, 2.5), node_at(&s, 7.5, 7.5));
    (s, p, q)
}

#[test]
fn nodes_inside_a_tool_stop_the_run_before_the_first_step() {
    let (s, p, q) = two_penetrations();
    let path = results_path("initial-penetration");
    let (result, written) = run_to_file(&s, &path, go_on);
    let error = result.expect_err("the run does not start");
    assert_eq!(written.records, 0, "nothing is written");

    let ExplicitError::InitialPenetration {
        thickness,
        penetrations,
    } = &error
    else {
        panic!("not an initial penetration: {error}");
    };
    assert_eq!(*thickness, 1.0);
    assert_eq!(penetrations.len(), 2, "{penetrations:?}");
    assert!(p < q);
    assert_eq!(
        (penetrations[0].node, penetrations[0].tool),
        (p, ToolId::new(0))
    );
    assert!((penetrations[0].gap - -0.2).abs() < 1e-12);
    assert_eq!(
        (penetrations[1].node, penetrations[1].tool),
        (q, ToolId::new(1))
    );
    assert!((penetrations[1].gap - -0.7).abs() < 1e-12);

    // The message tells the two cases apart, each with its fix.
    let message = error.to_string();
    assert!(
        message.contains(&format!(
            "node {} lies within half the blank's thickness of tool 0",
            p.0
        )),
        "{message}"
    );
    assert!(
        message.contains("move the tool or the blank apart"),
        "{message}"
    );
    assert!(
        message.contains(&format!("node {} lies behind the surface of tool 1", q.0)),
        "{message}"
    );
    assert!(
        message.contains("check the tool's normals and its position"),
        "{message}"
    );

    let from_solver = Solver::new(&s).expect_err("the solver does not start either");
    assert_eq!(from_solver.to_string(), message);
}

#[test]
fn a_long_list_names_ten_nodes_and_counts_the_rest() {
    // A tool under the whole plate, 0.3 mm below it: all 25 nodes are within half the
    // blank's thickness of it.
    let mut s = setup(
        rectangle(0.0, 0.0, 10.0, 10.0, 2.5),
        elastic_material(),
        3,
        1e-3,
    );
    s.tools = vec![fixed_tool("under", plate(-5.0, -5.0, 20.0, 4, -0.3, true))];
    let error = Solver::new(&s).expect_err("the solver does not start");
    let message = error.to_string();
    assert!(
        message.contains(
            "nodes 0, 1, 2, 3, 4, 5, 6, 7, 8, 9 and 15 more lie within half the blank's \
             thickness of tool 0"
        ),
        "{message}"
    );
}

#[test]
fn a_gap_above_minus_one_percent_of_t0_is_no_penetration() {
    // explicit.md lists a node only below −0.01 t0: a tool 0.495 mm under the plate gives
    // each node the gap g = d − t0/2 = −0.005 mm, and the run starts. The first pass pushes
    // each node out along the tool's normal +Z with the stiffness of the first step,
    // 0.1 m/Δt1/2², and step 8 at t = 0 gives a0 = fc/m: the blank is at rest and unstressed.
    let mut s = setup(
        rectangle(0.0, 0.0, 10.0, 10.0, 2.5),
        elastic_material(),
        3,
        1e-3,
    );
    s.tools = vec![fixed_tool(
        "under",
        plate(-5.0, -5.0, 20.0, 4, -0.495, true),
    )];
    let solver = Solver::new(&s).expect("the run starts");
    let dt = solver.first_time_step();
    let gap = (0.0 - -0.495) - s.thickness / 2.0;
    let forces = solver.contact_forces();
    for (a, (f, acceleration)) in forces.iter().zip(solver.accelerations()).enumerate() {
        // The lumped mass: a quarter of ρ t0 Ae from each 2.5 × 2.5 mm element at the node.
        let node = NodeId::new(a as u32);
        let elements = s.mesh.elements.iter().filter(|e| e.contains(&node)).count();
        let mass = s.density * s.thickness * 2.5 * 2.5 / 4.0 * elements as f64;
        let expected = Vec3::z() * (0.1 * mass / (dt * dt) * -gap);
        assert!(
            (f - expected).norm() <= 1e-12 * expected.norm(),
            "the contact force at node {a}: {f:?}, not {expected:?}"
        );
        assert_eq!(*acceleration, f / solver.masses()[a], "a0 at node {a}");
    }
}
