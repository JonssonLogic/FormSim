//! Acceptance tests of the energy balance (FS-106, criterion 4; R-EXP-01; ADR-0012): an
//! elastic, clamped 8 × 8 plate started with a transverse velocity and the Kirchhoff rotation
//! rates.

mod common;

use std::f64::consts::PI;
use std::sync::OnceLock;

use common::{assert_rel, clamps, elastic_material, rectangle, setup};
use formsim_core::math::Vec3;
use formsim_explicit::{Fixed, NodeVelocity, Solver, kinetic_energy};

/// The verifier's Ekin(0), 1.0096227030817449213e-3 N·mm in 50 digits
/// (tools/refcalc/fs_106_explicit_loop.py), as the nearest f64.
const EKIN_0: f64 = 1.009622703081745e-3;

/// The plate of criterion 4: 10 × 10 mm in 8 × 8 elements, t0 1 mm, NIP 3, the elastic steel,
/// all six degrees of freedom of the boundary nodes clamped, at the time-step factor 0.2. The
/// free nodes start with v_z = 100 sin(πx/10) sin(πy/10) mm/s and the Kirchhoff rotation
/// rates ω_x = ∂v_z/∂y = 10π sin(πx/10) cos(πy/10) rad/s and
/// ω_y = −∂v_z/∂x = −10π cos(πx/10) sin(πy/10) rad/s (ADR-0012), for which the transverse
/// shear rates of the start vanish (shell.md, "Velocity strains"); the boundary nodes start at
/// rest.
fn plate() -> Solver {
    let mesh = rectangle(0.0, 0.0, 10.0, 10.0, 1.25);
    assert_eq!(mesh.elements.len(), 64, "8 × 8 elements");
    let boundary = mesh.boundary_nodes();
    let start = mesh
        .nodes
        .iter()
        .enumerate()
        .map(|(n, x)| {
            if boundary.iter().any(|b| b.index() == n) {
                return NodeVelocity::default();
            }
            let (sx, cx) = (PI * x.x / 10.0).sin_cos();
            let (sy, cy) = (PI * x.y / 10.0).sin_cos();
            NodeVelocity {
                velocity: Vec3::new(0.0, 0.0, 100.0 * sx * sy),
                angular_velocity: Vec3::new(10.0 * PI * sx * cy, -10.0 * PI * cx * sy, 0.0),
            }
        })
        .collect();
    let mut s = setup(mesh, elastic_material(), 3, 1.0);
    s.clamps = clamps(&boundary, Fixed::All);
    s.time_step_factor = 0.2;
    s.initial_velocities = Some(start);
    Solver::new(&s).expect("a valid setup")
}

/// What 5000 steps of the plate give.
#[derive(Debug)]
struct Record {
    /// The largest |Ekin + Eint + Ehg − Ekin(0)| / Ekin(0), and its step.
    drift: (f64, u64),
    /// The largest balance error, and its step.
    balance: (f64, u64),
    /// The first step whose balance error is 1e-3 or more, with that error.
    first_balance_over: Option<(u64, f64)>,
    /// The solver's own largest balance error.
    largest_balance_error: f64,
}

/// The plate's 5000 steps, run once for the tests of this file.
fn record() -> &'static Record {
    static RECORD: OnceLock<Record> = OnceLock::new();
    RECORD.get_or_init(|| {
        let mut solver = plate();
        let e0 = solver.energies().initial_kinetic;
        let mut record = Record {
            drift: (0.0, 0),
            balance: (0.0, 0),
            first_balance_over: None,
            largest_balance_error: 0.0,
        };
        for _ in 0..5000 {
            solver.step().expect("an elastic plate does not fail");
            let e = solver.energies();
            let step = solver.steps();
            let drift = ((e.kinetic + e.internal + e.hourglass - e0) / e0).abs();
            let balance = solver.balance_error();
            if drift > record.drift.0 {
                record.drift = (drift, step);
            }
            if balance > record.balance.0 {
                record.balance = (balance, step);
            }
            if record.first_balance_over.is_none() && balance >= 1e-3 {
                record.first_balance_over = Some((step, balance));
            }
        }
        record.largest_balance_error = solver.largest_balance_error();
        record
    })
}

#[test]
fn the_start_matches_the_verifier() {
    let solver = plate();
    // The verifier's values (tools/refcalc/fs_106_explicit_loop.py). Ekin(0) now holds rotary
    // kinetic energy: over the 49 free nodes, with m = me = ρ·1.25²·t0 and
    // I = αe·me, αe = A0/8 = 0.1953125 mm² (shell.md, "Mass and rotary inertia"), and
    // Σ_{i=1..7} sin²(iπ/8) = 4, Σ_{i=1..7} cos²(iπ/8) = 3:
    // ½ Σ m v_z² = ½·me·100²·4·4 = 9.8125e-4 N·mm and
    // ½ Σ I |ω|² = ½·αe·me·(10π)²·(4·3 + 3·4) = 2.8372703081744921e-5 N·mm.
    let e = solver.energies();
    assert_rel(e.initial_kinetic, EKIN_0, 1e-12, "Ekin(0) in N·mm");
    assert_eq!(e.kinetic, e.initial_kinetic, "Ekin at t = 0 is Ekin(0)");
    assert_rel(
        kinetic_energy(solver.masses(), solver.velocities()),
        9.8125e-4,
        1e-12,
        "the translational part in N·mm",
    );
    assert_rel(
        kinetic_energy(solver.rotary_inertias(), solver.angular_velocities()),
        2.8372703081744921e-5,
        1e-12,
        "the rotary part in N·mm",
    );
    assert_rel(
        solver.first_time_step(),
        4.673700702962222e-8,
        1e-12,
        "Δt1/2 in s",
    );
}

#[test]
fn an_elastic_plate_keeps_its_energy() {
    let r = record();
    assert!(
        r.drift.0 < 1e-3,
        "Ekin + Eint + Ehg drifts from Ekin(0) by {:e} relative at step {}",
        r.drift.0,
        r.drift.1
    );
    // The solver's own record of the largest balance error is the largest of the steps.
    assert_eq!(r.largest_balance_error, r.balance.0);
}

#[test]
fn the_balance_error_stays_below_1e_3_at_every_step() {
    let r = record();
    assert!(
        r.balance.0 < 1e-3,
        "largest balance error {:e} at step {}; first at or above 1e-3: {:?}",
        r.balance.0,
        r.balance.1,
        r.first_balance_over
    );
}

#[test]
fn the_largest_deviation_and_balance_error_agree_with_the_verifier() {
    // The verifier's linear BT plate (#33) gives the largest deviation 2.0683691891e-4 at
    // step 4379 and the largest balance error 2.8459107728e-4 at step 4423. Its model leaves
    // out the geometric nonlinearity, of order (w/t)² = 6.6e-8, and the change of Δt, at most
    // 3.9e-10 relative; the neighbouring steps are 4e-3 to 4e-2 lower and the next local
    // maxima 0.46 % and 1.66 % lower. So a correct solver gives the same steps, and values
    // within 1e-4 relative leave a wide margin. A sign error in the rotation rates leaves
    // Ekin(0) unchanged and gives a balance error of 5.05e-3.
    let r = record();
    assert_rel(r.drift.0, 2.0683691891e-4, 1e-4, "the largest deviation");
    assert_eq!(r.drift.1, 4379, "the step of the largest deviation");
    assert_rel(
        r.balance.0,
        2.8459107728e-4,
        1e-4,
        "the largest balance error",
    );
    assert_eq!(r.balance.1, 4423, "the step of the largest balance error");
}
