//! Acceptance test of the penalty bounce (FS-106, criterion 3; R-QA-01's contact rung):
//! explicit.md, "Reference values", "Penalty contact", through the loop's pieces and
//! formsim-contact's pass. A node of mass m = 1e-8 t rests with g = 0 on a flat tool face that
//! moves toward it at V = 1000 mm/s from the start (a stroke with tr = 0); t0 = 1 mm and a
//! constant step Δt = 3e-7 s.

mod common;

use common::{assert_rel, plate};
use formsim_contact::{ContactForces, ContactTool, ToolSurface, contact_pass};
use formsim_core::math::Vec3;
use formsim_explicit::{
    Motion, Stroke, accelerations, advance, half_step, kinetic_energy, tool_work_increment,
    work_increment,
};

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
