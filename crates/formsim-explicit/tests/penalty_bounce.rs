//! Acceptance tests of the penalty bounce (FS-106, criterion 3; R-QA-01's contact rung):
//! explicit.md, "Reference values", "Penalty contact". A node of mass m = 1e-8 t rests with
//! g = 0 on a flat tool face that moves toward it at V = 1000 mm/s from the start (a stroke
//! with tr = 0); t0 = 1 mm and a constant step Δt = 3e-7 s.
//!
//! The first test drives the loop's pieces and formsim-contact's pass with the reference's own
//! m and Δt; the second runs the bounce through the solver's loop, `Solver::step`.

mod common;

use common::{assert_rel, elastic_material, plate, setup};
use formsim_contact::{ContactForces, ContactTool, ToolSurface, contact_pass};
use formsim_core::id::NodeId;
use formsim_core::math::Vec3;
use formsim_explicit::{
    Motion, Solver, Stroke, Tool, accelerations, advance, half_step, kinetic_energy,
    tool_work_increment, work_increment,
};
use formsim_mesh::QuadMesh;

const MASS: f64 = 1e-8;
const DT: f64 = 3e-7;
const SPEED: f64 = 1000.0;
const T0: f64 = 1.0;

/// What the bounce gives after the node has left the face.
struct Bounce {
    steps_in_contact: usize,
    velocity: f64,
    tool_work: f64,
    contact_work: f64,
    kinetic: f64,
}

fn bounce() -> Bounce {
    // The face z = 0 of the tool's own frame, normal +Z, under the node; it moves up.
    let surface = ToolSurface::new(plate(-10.0, -10.0, 20.0, 1, 0.0, true));
    let stroke = Stroke::new(1.0, SPEED, 0.0).expect("a valid stroke");
    let motion = Motion::prescribed(Vec3::z(), stroke).expect("a valid axis");
    let tool = |t: f64| {
        [ContactTool {
            surface: &surface,
            translation: motion.translation(t),
        }]
    };
    let mass = [MASS];
    let no_internal_force = [Vec3::zeros()];
    // At rest with g = 0: the mid-surface t0/2 above the face, off the face's diagonal.
    let (mut x, mut v, mut a) = (
        [Vec3::new(1.0, 2.0, T0 / 2.0)],
        [Vec3::zeros()],
        [Vec3::zeros()],
    );
    let (mut x_next, mut v_half) = ([Vec3::zeros()], [Vec3::zeros()]);
    let (mut forces, mut forces_next) = (ContactForces::new(1, 1), ContactForces::new(1, 1));
    // The start: the contact pass at x0 with the step that follows, then a0.
    let mut t = 0.0;
    contact_pass(&x, &mass, T0, DT, &tool(t), &mut forces).expect("no failure");
    accelerations(
        &no_internal_force,
        Some(forces.node_forces()),
        &mass,
        &mut a,
    );
    let (mut tool_work, mut contact_work, mut steps_in_contact) = (0.0, 0.0, 0);
    for _ in 0..1000 {
        let t_next = t + DT;
        half_step(&v, &a, DT, &mut v_half);
        advance(&x, &v_half, DT, &mut x_next);
        contact_pass(&x_next, &mass, T0, DT, &tool(t_next), &mut forces_next).expect("no failure");
        accelerations(
            &no_internal_force,
            Some(forces_next.node_forces()),
            &mass,
            &mut a,
        );
        half_step(&v_half, &a, DT, &mut v);
        contact_work +=
            work_increment(forces.node_forces(), forces_next.node_forces(), &v_half, DT);
        tool_work += tool_work_increment(
            forces.tool_forces()[0],
            forces_next.tool_forces()[0],
            motion.axis(),
            motion.stroke_at(t_next) - motion.stroke_at(t),
        );
        let touching = forces_next.node_forces()[0] != Vec3::zeros();
        steps_in_contact += usize::from(touching);
        std::mem::swap(&mut forces, &mut forces_next);
        x = x_next;
        t = t_next;
        // The node has left: no force, and it moves away faster than the face.
        if !touching && t > DT && v[0].z > SPEED {
            return Bounce {
                steps_in_contact,
                velocity: v[0].z,
                tool_work,
                contact_work,
                kinetic: kinetic_energy(&mass, &v),
            };
        }
    }
    panic!("the node never left the face");
}

#[test]
fn the_penalty_bounce_matches_the_reference() {
    let b = bounce();
    assert_eq!(b.steps_in_contact, 9, "steps in contact");
    assert_rel(b.velocity / SPEED, 2.0048668310, 1e-9, "exit velocity / V");
    assert_rel(b.tool_work, 0.02004866831, 1e-9, "W_tool in N·mm");
    // After the separation the balance closes: E_kin = W_c, so E_bal = 0.
    assert_rel(b.kinetic, b.contact_work, 1e-12, "E_kin against W_c");
    // E_c = W_tool − W_c is the scheme's error, 0.24 % of W_tool.
    assert_rel(b.tool_work - b.contact_work, -4.879e-5, 1e-3, "E_c in N·mm");
}

/// The bounce through the solver's loop: a single free 1 × 1 mm element, t0 = 1 mm, whose
/// mid-surface lies t0/2 above the face z = 0 of the tool (g = 0), off the face's diagonal;
/// the face rises at V from the start. The element translates rigidly, so its Δt stays the
/// first step and each of its nodes bounces as the reference's node does: the reference's
/// numbers are dimensionless (kΔt²/m = 0.1), with the exit velocity proportional to V and the
/// energies to m V². Returns the solver after the step in which the nodes have left the face,
/// and the steps in contact.
fn element_bounce() -> (Solver, usize) {
    let z = T0 / 2.0;
    let mesh = QuadMesh {
        nodes: vec![
            Vec3::new(2.0, 4.5, z),
            Vec3::new(3.0, 4.5, z),
            Vec3::new(3.0, 5.5, z),
            Vec3::new(2.0, 5.5, z),
        ],
        elements: vec![[0, 1, 2, 3].map(NodeId::new)],
    };
    let mut s = setup(mesh, elastic_material(), 3, 1.0);
    // A single element: at most 0.79 (the task's pitfalls).
    s.time_step_factor = 0.5;
    s.tools = vec![Tool {
        name: "wall".into(),
        mesh: plate(-10.0, -10.0, 20.0, 1, 0.0, true),
        motion: Motion::prescribed(
            Vec3::z(),
            Stroke::new(1.0, SPEED, 0.0).expect("a valid stroke"),
        )
        .expect("a valid axis"),
    }];
    let mut solver = Solver::new(&s).expect("a valid setup");
    let dt = solver.first_time_step();
    assert!(solver.contact_forces().iter().all(|f| *f == Vec3::zeros()));
    let mut steps_in_contact = 0;
    for _ in 0..1000 {
        solver.step().expect("no failure");
        assert_eq!(
            (
                solver.time_step().to_bits(),
                solver.next_time_step().to_bits()
            ),
            (dt.to_bits(), dt.to_bits()),
            "the step stays Δt1/2 in step {}",
            solver.steps()
        );
        let touching = solver.contact_forces().iter().any(|f| *f != Vec3::zeros());
        steps_in_contact += usize::from(touching);
        // The nodes have left: no force, and they move away faster than the face.
        if !touching && solver.time() > dt && solver.velocities().iter().all(|v| v.z > SPEED) {
            return (solver, steps_in_contact);
        }
    }
    panic!("the element never left the face");
}

#[test]
fn the_penalty_bounce_through_the_solver_matches_the_reference() {
    let (solver, steps_in_contact) = element_bounce();
    assert_eq!(steps_in_contact, 9, "steps in contact");
    for (node, v) in solver.velocities().iter().enumerate() {
        assert_rel(
            v.z / SPEED,
            2.0048668310,
            1e-9,
            &format!("exit velocity / V at node {node}"),
        );
    }
    // The reference's energies per m V², with m = 1e-8 t, against the element's per M V²,
    // with M its mass.
    let mv2 = MASS * SPEED * SPEED;
    let element_mv2 = solver.masses().iter().sum::<f64>() * SPEED * SPEED;
    let e = solver.energies();
    assert_rel(
        e.tool_work / element_mv2,
        0.02004866831 / mv2,
        1e-9,
        "W_tool / (M V²)",
    );
    // The element translates rigidly: no internal or hourglass work, and no rotation.
    assert_eq!((e.internal, e.hourglass), (0.0, 0.0));
    assert!(
        solver
            .angular_velocities()
            .iter()
            .all(|w| *w == Vec3::zeros())
    );
    // After the separation the balance closes: E_kin = W_c = W_tool − E_c.
    assert_rel(
        e.kinetic,
        e.tool_work - e.contact,
        1e-12,
        "E_kin against W_c",
    );
    assert_rel(
        e.contact / element_mv2,
        -4.879e-5 / mv2,
        1e-3,
        "E_c / (M V²)",
    );
}
