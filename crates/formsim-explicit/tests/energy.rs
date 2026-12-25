//! Acceptance tests of the energy balance (FS-106, criterion 4; R-EXP-01): an elastic,
//! clamped 8 × 8 plate started with a transverse velocity.

mod common;

use std::f64::consts::PI;
use std::sync::OnceLock;

use common::{assert_rel, clamps, elastic_material, rectangle, setup};
use formsim_core::math::Vec3;
use formsim_explicit::{Fixed, Solver};

/// The plate of criterion 4: 10 × 10 mm in 8 × 8 elements, t0 1 mm, NIP 3, the elastic steel,
/// all six degrees of freedom of the boundary nodes clamped, started with
/// v_z = 100 sin(πx/10) sin(πy/10) mm/s, at the time-step factor 0.2.
fn plate() -> Solver {
    let mesh = rectangle(0.0, 0.0, 10.0, 10.0, 1.25);
    assert_eq!(mesh.elements.len(), 64, "8 × 8 elements");
    let boundary = mesh.boundary_nodes();
    let velocities = mesh
        .nodes
        .iter()
        .map(|x| {
            let w = 100.0 * (PI * x.x / 10.0).sin() * (PI * x.y / 10.0).sin();
            Vec3::new(0.0, 0.0, w)
        })
        .collect();
    let mut s = setup(mesh, elastic_material(), 3, 1.0);
    s.clamps = clamps(&boundary, Fixed::All);
    s.time_step_factor = 0.2;
    s.initial_velocities = Some(velocities);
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
    // The verifier's values (tools/refcalc/fs_106_explicit_loop.py). Ekin(0) is also exact by
    // hand: the 49 free nodes have m = ρ·1.25²·t0 and Σ sin²(πi/8) sin²(πj/8) = 4·4, so
    // Ekin(0) = ½·7.85e-9·1.5625·10⁴·16.
    assert_rel(
        solver.energies().initial_kinetic,
        9.8125e-4,
        1e-12,
        "Ekin(0) in N·mm",
    );
    assert_rel(solver.first_time_step(), 4.6737007e-8, 1e-7, "Δt1/2 in s");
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
#[ignore = "criterion 4's limit is not reachable as written: the verifier's reference \
            (tools/refcalc/fs_106_explicit_loop.py) reaches a balance error of 1.52e-3, first \
            above 1e-3 at step 25, because the w-only start excites rotation-against-shear \
            modes; this solver gives 1.5224e-3 at step 1248, first 1.079e-3 at step 25. A \
            changed limit is the owner's decision (ADR); run with --ignored to see it"]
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
