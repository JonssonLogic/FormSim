//! The solver's contact composition, replayed step by step (FS-106, criterion 3; explicit.md,
//! the start's step 4, the loop's steps 1, 4, 6, 7 and 10, and "Energies"; the task's
//! pitfalls). On the pressed plate, whose time step changes while its three tools touch it,
//! each step's contact forces must be FS-112's pass at xn+1 with the stiffness of the step
//! that follows, Δtn+3/2, and the tools at s(tn+1); and each step's ΔWtool and ΔWc must be
//! the trapezoidal rule's. A bounce at a constant Δt (`tests/penalty_bounce.rs`) cannot tell
//! Δtn+1/2 from Δtn+3/2, nor s(tn) from s(tn+1).

mod common;

use common::pressed_plate;
use formsim_contact::{ContactForces, ContactTool, ToolSurface, contact_pass};
use formsim_core::math::Vec3;
use formsim_explicit::{Energies, Motion, Solver, tool_work_increment, work_increment};

/// FS-112's contact pass at the solver's positions, with the tools at `time` and the
/// stiffness 0.1 m/Δt² of the step `dt_next`.
fn replay(
    solver: &Solver,
    surfaces: &[ToolSurface],
    motions: &[Motion],
    t0: f64,
    time: f64,
    dt_next: f64,
) -> ContactForces {
    let tools: Vec<ContactTool<'_>> = surfaces
        .iter()
        .zip(motions)
        .map(|(surface, motion)| ContactTool {
            surface,
            translation: motion.translation(time),
        })
        .collect();
    let mut forces = ContactForces::new(solver.positions().len(), tools.len());
    contact_pass(
        solver.positions(),
        solver.masses(),
        t0,
        dt_next,
        &tools,
        &mut forces,
    )
    .expect("no node crosses a tool");
    forces
}

/// The bits of each vector's components, for comparisons bit for bit.
fn bits(vectors: &[Vec3]) -> Vec<[u64; 3]> {
    vectors
        .iter()
        .map(|v| [v.x.to_bits(), v.y.to_bits(), v.z.to_bits()])
        .collect()
}

/// Wc, the work of the contact forces on the blank: Wtool − Ec.
fn contact_work(e: &Energies) -> f64 {
    e.tool_work - e.contact
}

#[test]
fn each_step_s_contact_forces_and_work_follow_the_loop() {
    let setup = pressed_plate();
    let t0 = setup.thickness;
    let surfaces: Vec<ToolSurface> = setup
        .tools
        .iter()
        .map(|tool| ToolSurface::new(tool.mesh.clone()))
        .collect();
    let motions: Vec<Motion> = setup.tools.iter().map(|tool| tool.motion).collect();
    let mut solver = Solver::new(&setup).expect("a valid setup");

    // At t = 0: the pass at x0 with Δt1/2, and the strokes at 0.
    let start = replay(
        &solver,
        &surfaces,
        &motions,
        t0,
        0.0,
        solver.first_time_step(),
    );
    assert_eq!(bits(solver.contact_forces()), bits(start.node_forces()));
    assert_eq!(bits(solver.tool_forces()), bits(start.tool_forces()));
    assert!(
        solver.tool_forces()[1].z < 0.0,
        "the stop presses on the blank from the start"
    );
    assert!(solver.tool_strokes().iter().all(|&s| s.to_bits() == 0));

    let mut changed_in_contact = 0_u64;
    while solver.time() < setup.end_time {
        let time = solver.time();
        let dt = solver.next_time_step();
        let contact = solver.contact_forces().to_vec();
        let tool_forces = solver.tool_forces().to_vec();
        let strokes = solver.tool_strokes().to_vec();
        let before = *solver.energies();
        solver.step().expect("no failure");
        let step = solver.steps();

        // The step's time, and the strokes at tn+1.
        assert_eq!(solver.time_step().to_bits(), dt.to_bits(), "step {step}");
        assert_eq!(
            solver.time().to_bits(),
            (time + dt).to_bits(),
            "step {step}"
        );
        for (t, motion) in motions.iter().enumerate() {
            assert_eq!(
                solver.tool_strokes()[t].to_bits(),
                motion.stroke_at(solver.time()).to_bits(),
                "the stroke of tool {t} in step {step}"
            );
        }

        // Step 7: the pass at xn+1, with the tools at s(tn+1) and the stiffness of Δtn+3/2.
        let pass = replay(
            &solver,
            &surfaces,
            &motions,
            t0,
            solver.time(),
            solver.next_time_step(),
        );
        assert_eq!(
            bits(solver.contact_forces()),
            bits(pass.node_forces()),
            "the contact forces in step {step}"
        );
        assert_eq!(
            bits(solver.tool_forces()),
            bits(pass.tool_forces()),
            "the tool forces in step {step}"
        );

        // The work increments: ΔWtool = Σ ½ (FTn + FTn+1)·a ΔsT over the tools, and
        // ΔWc = ½ Σ (fcn + fcn+1)·Δt vn+1/2 over the nodes. Wc is Wtool − Ec here, so the
        // tolerance is relative to the largest of the energies.
        let after = solver.energies();
        let tool_work: f64 = motions
            .iter()
            .enumerate()
            .map(|(t, motion)| {
                tool_work_increment(
                    tool_forces[t],
                    solver.tool_forces()[t],
                    motion.axis(),
                    solver.tool_strokes()[t] - strokes[t],
                )
            })
            .sum();
        let contact_increment = work_increment(
            &contact,
            solver.contact_forces(),
            solver.half_step_velocities(),
            dt,
        );
        let scale = [
            before.tool_work,
            after.tool_work,
            before.contact,
            after.contact,
        ]
        .iter()
        .fold(0.0, |largest: f64, e| largest.max(e.abs()));
        let tool_error = (after.tool_work - before.tool_work - tool_work).abs();
        assert!(
            tool_error <= 1e-12 * scale,
            "ΔWtool in step {step}: {:e}, not {tool_work:e}",
            after.tool_work - before.tool_work
        );
        let contact_error = (contact_work(after) - contact_work(&before) - contact_increment).abs();
        assert!(
            contact_error <= 1e-12 * scale,
            "ΔWc in step {step}: {:e}, not {contact_increment:e}",
            contact_work(after) - contact_work(&before)
        );

        let touching = solver.contact_forces().iter().any(|f| *f != Vec3::zeros());
        if touching && solver.next_time_step() != dt {
            changed_in_contact += 1;
        }
    }
    assert!(
        changed_in_contact > 100,
        "Δtn+3/2 differs from Δtn+1/2 in contact in only {changed_in_contact} steps"
    );
    let work = solver.energies().tool_work;
    assert!(work > 0.0, "the tools work on the blank: Wtool = {work:e}");
}
