//! Acceptance tests of the return mapping (FS-104, criteria 1 to 3 and 8; material.md,
//! "Return mapping" and "Reference values").

mod common;

use common::{E, NU, assert_rel, table_sigma_y};
use formsim_core::math::{Strain2, Stress2};
use formsim_core::testing::SplitMix64;
use formsim_material::{
    Elastic, Hardening, HardeningTable, MaterialError, PointState, Swift, Update, VonMises,
};

/// The table of material.md, "Reference values": illustrative, not a real material.
const TABLE: [(f64, f64); 4] = [(0.0, 300.0), (0.01, 340.0), (0.05, 400.0), (0.2, 480.0)];

/// Case F's Swift hardening: K = 550 MPa, ε0 = 0.01 and n = 0.22, also illustrative.
fn swift_sigma_y(eps_p: f64) -> f64 {
    550.0 * (0.01 + eps_p).powf(0.22)
}

fn with_table(points: Vec<(f64, f64)>) -> VonMises {
    VonMises {
        elastic: Elastic::new(E, NU).expect("valid elastic constants"),
        hardening: Hardening::Table(HardeningTable::new(points).expect("a valid table")),
    }
}

fn with_swift() -> VonMises {
    VonMises {
        elastic: Elastic::new(E, NU).expect("valid elastic constants"),
        hardening: Hardening::Swift(Swift::new(550.0, 0.01, 0.22).expect("valid parameters")),
    }
}

fn state(stress: [f64; 3], eps_p: f64) -> PointState {
    PointState {
        stress: Stress2 {
            s11: stress[0],
            s22: stress[1],
            s12: stress[2],
        },
        eps_p,
    }
}

fn strain(d_eps: [f64; 3]) -> Strain2 {
    Strain2 {
        e11: d_eps[0],
        e22: d_eps[1],
        g12: d_eps[2],
    }
}

/// |σ − σref| <= rtol·|σref|, the Euclidean norm of the three components (material.md,
/// "Reference values": component by component, E's σ22 cannot be held to 1e-12).
fn assert_stress(actual: &Stress2, expected: [f64; 3], rtol: f64, what: &str) {
    let a = [actual.s11, actual.s22, actual.s12];
    let error: f64 = a
        .iter()
        .zip(&expected)
        .map(|(a, e)| (a - e).powi(2))
        .sum::<f64>()
        .sqrt();
    let norm: f64 = expected.iter().map(|e| e * e).sum::<f64>().sqrt();
    assert!(
        error <= rtol * norm,
        "{what}: σ = {a:?}, expected {expected:?}; error {error:e} > {rtol:e}·|σref|"
    );
}

/// One case of material.md, "Reference values": the input and the expected result.
struct Case {
    name: &'static str,
    swift: bool,
    stress: [f64; 3],
    eps_p: f64,
    d_eps: [f64; 3],
    stress_ref: [f64; 3],
    d_eps_p: f64,
    d_eps33: f64,
    d_gamma: f64,
    /// Only case E ends past the table's last point.
    beyond_table: bool,
}

/// Cases A to F of material.md, "Reference values" (tools/refcalc/fs_004_theory_m1.py).
const CASES: [Case; 6] = [
    Case {
        name: "A: first yield, within one segment",
        swift: false,
        stress: [0.0, 0.0, 0.0],
        eps_p: 0.0,
        d_eps: [0.004, -0.001, 0.003],
        stress_ref: [308.893558792542, 60.3891265382656, 74.5513296762829],
        d_eps_p: 0.00289494821886064,
        d_eps33: -0.00221505129688137,
        d_gamma: 1.39367905993406e-5,
        beyond_table: false,
    },
    Case {
        name: "B: crosses the table point at 0.01",
        swift: false,
        stress: [0.0, 0.0, 0.0],
        eps_p: 0.0,
        d_eps: [0.02, -0.005, 0.01],
        stress_ref: [379.958458956891, 100.404076072150, 55.9108765769482],
        d_eps_p: 0.0196740566463229,
        d_eps33: -0.0139789395390687,
        d_gamma: 8.32444632077573e-5,
        beyond_table: false,
    },
    Case {
        name: "C: from a prestrained state",
        swift: false,
        stress: [250.0, 120.0, 60.0],
        eps_p: 0.03,
        d_eps: [-0.002, 0.006, -0.004],
        stress_ref: [125.240419357341, 406.740559202060, -63.7230445459446],
        d_eps_p: 0.00487486174061892,
        d_eps33: -0.00365569260596069,
        d_gamma: 1.93799480009748e-5,
        beyond_table: false,
    },
    Case {
        name: "D: elastic, from a prestrained state",
        swift: false,
        stress: [250.0, 120.0, 60.0],
        eps_p: 0.03,
        d_eps: [0.0005, 0.0, 0.0],
        stress_ref: [362.3046875, 151.4453125, 60.0],
        d_eps_p: 0.0,
        d_eps33: -1.94444444444444e-4,
        d_gamma: 0.0,
        beyond_table: false,
    },
    Case {
        name: "E: beyond the last table point",
        swift: false,
        stress: [470.0, 0.0, 0.0],
        eps_p: 0.19,
        d_eps: [0.03, -0.015, 0.0],
        stress_ref: [490.396298933587, -0.434727011618081, 0.0],
        d_eps_p: 0.0299008879221518,
        d_eps33: -0.0149575696055765,
        d_gamma: 9.14188130321370e-5,
        beyond_table: true,
    },
    Case {
        name: "F: Swift hardening",
        swift: true,
        stress: [0.0, 0.0, 0.0],
        eps_p: 0.0,
        d_eps: [0.01, 0.002, 0.004],
        stress_ref: [265.707503375435, 164.892292653872, 25.2038026803907],
        d_eps_p: 0.0115312663181042,
        d_eps33: -0.0110847154094063,
        d_gamma: 7.31695301010805e-5,
        beyond_table: false,
    },
];

fn run(case: &Case) -> Update {
    let material = if case.swift {
        with_swift()
    } else {
        with_table(TABLE.to_vec())
    };
    material
        .update(&state(case.stress, case.eps_p), &strain(case.d_eps))
        .unwrap_or_else(|error| panic!("case {}: {error}", case.name))
}

/// Cases A to F to 1e-12: the stress normwise, Δε̄p, Δε33 and Δγ relative, and case D's
/// zeros exactly (material.md, "Reference values", "Tolerance"). A factor of 2 in the shear,
/// 2G in place of E/(3(1 − ν)), the hardening at the start of the step or the old stress in
/// the thickness strain each move a value by far more.
///
/// Verifies R-MAT-01 and R-MAT-02.
#[test]
#[ignore = "FS-104"]
fn cases_a_to_f_match_the_reference_values() {
    for case in &CASES {
        let update = run(case);
        assert_stress(&update.state.stress, case.stress_ref, 1e-12, case.name);
        assert_rel(
            update.d_eps_p,
            case.d_eps_p,
            1e-12,
            &format!("{}: Δε̄p", case.name),
        );
        assert_rel(
            update.d_eps33,
            case.d_eps33,
            1e-12,
            &format!("{}: Δε33", case.name),
        );
        assert_rel(
            update.d_gamma,
            case.d_gamma,
            1e-12,
            &format!("{}: Δγ", case.name),
        );
    }
    // Case D is elastic: its zeros, and σ12 = 60 MPa with Δγ12 = 0, are exact.
    let d = run(&CASES[3]);
    assert_eq!(d.d_eps_p, 0.0, "D: Δε̄p");
    assert_eq!(d.d_gamma, 0.0, "D: Δγ");
    assert_eq!(d.state.stress.s12, 60.0, "D: σ12");
}

/// Every plastic case ends on the yield surface of the new ε̄p, with σy computed here, apart
/// from the material; ε̄pn+1 is the sum ε̄pn + Δε̄p; only case E reports beyond_table.
#[test]
#[ignore = "FS-104"]
fn plastic_cases_end_on_the_yield_surface_of_the_new_plastic_strain() {
    for case in CASES.iter().filter(|case| case.d_gamma > 0.0) {
        let update = run(case);
        let eps_p = update.state.eps_p;
        assert_eq!(eps_p, case.eps_p + update.d_eps_p, "{}: ε̄pn+1", case.name);
        let sigma_y = if case.swift {
            swift_sigma_y(eps_p)
        } else {
            table_sigma_y(&TABLE, eps_p)
        };
        assert_rel(
            update.state.stress.von_mises(),
            sigma_y,
            1e-12,
            &format!("{}: σ̄ = σy(ε̄pn+1)", case.name),
        );
    }
    for case in &CASES {
        assert_eq!(
            run(case).beyond_table,
            case.beyond_table,
            "{}: beyond_table",
            case.name
        );
    }
    assert_rel(
        run(&CASES[4]).state.eps_p,
        0.219900887922152,
        1e-12,
        "E: ε̄pn+1",
    );
}

/// Case D's trial stress lies above σy(0) = 300 MPa but below σy(0.03) = 370 MPa: a yield
/// check against the hardening at ε̄p = 0 makes it plastic.
#[test]
#[ignore = "FS-104"]
fn the_yield_check_uses_the_hardening_at_the_start_of_the_step() {
    let case = &CASES[3];
    let trial = state(case.stress_ref, 0.0).stress.von_mises();
    assert_rel(trial, 331.859944319954, 1e-12, "D: σ̄(σ*)");
    let update = run(case);
    assert_eq!(update.d_gamma, 0.0, "D is elastic");
    assert_eq!(update.state.eps_p, 0.03, "D keeps ε̄p");
    assert_stress(&update.state.stress, case.stress_ref, 1e-12, "D: σ* itself");
}

/// Steps whose trial stress exceeds σy(0) = 300 MPa by about 1.9e-7 MPa (6.4e-10 relative,
/// Δε11 = 1e-12) and by about 4.8e-10 MPa (1.6e-12 relative, Δε11 = 2.5e-15) are plastic: the
/// check has no tolerance, so one that allows even 2e-12 relative fails here. In the second
/// step F(0) is about 3 times the corrector's convergence threshold 1e-12·σy²/3, so the
/// corrector must still iterate.
#[test]
#[ignore = "FS-104"]
fn the_yield_check_has_no_tolerance() {
    let start = state([300.0, 0.0, 0.0], 0.0);
    for d11 in [1e-12, 2.5e-15] {
        let update = with_table(TABLE.to_vec())
            .update(&start, &strain([d11, 0.0, 0.0]))
            .expect("the update converges");
        assert!(update.d_gamma > 0.0, "Δε11 = {d11}: plastic: {update:?}");
        assert!(update.d_eps_p > 0.0, "Δε11 = {d11}: plastic: {update:?}");
        assert_rel(
            update.state.stress.von_mises(),
            table_sigma_y(&TABLE, update.state.eps_p),
            1e-12,
            &format!("Δε11 = {d11}: σ̄ = σy(ε̄pn+1)"),
        );
    }
}

/// A flat segment followed by a very steep one bends F(Δγ) sharply at the kink between them:
/// plain Newton's method, without the bracket of material.md, "Solving F(Δγ) = 0", jumps
/// between the two segments and does not converge in 50 iterations. The bracketed iteration
/// converges on the steep segment, at ε̄pn+1 ≈ 0.0221. The reference is the table itself.
#[test]
#[ignore = "FS-104"]
fn the_bracket_keeps_newton_converging_at_a_kink_of_the_table() {
    let points = [
        (0.0, 250.0),
        (0.022, 250.0),
        (0.0226, 9680.0),
        (0.037, 9680.0),
    ];
    let start = state([-100.0, 0.0, 0.0], 0.014);
    let update = with_table(points.to_vec())
        .update(&start, &strain([0.0006, 0.0184, -0.00075]))
        .expect("the update converges");
    let eps_p = update.state.eps_p;
    assert_eq!(eps_p, start.eps_p + update.d_eps_p, "ε̄pn+1");
    assert!(
        eps_p > 0.022 && eps_p < 0.0226,
        "ε̄pn+1 = {eps_p} lies on the steep segment"
    );
    assert_rel(
        update.state.stress.von_mises(),
        table_sigma_y(&points, eps_p),
        1e-12,
        "σ̄ = σy(ε̄pn+1)",
    );
}

/// On the yield surface (σ̄ = σy(ε̄pn) exactly, at table points), a zero increment changes
/// nothing.
#[test]
#[ignore = "FS-104"]
fn on_the_yield_surface_a_zero_increment_stays_elastic() {
    let material = with_table(TABLE.to_vec());
    for start in [
        state([300.0, 0.0, 0.0], 0.0),
        state([400.0, 400.0, 0.0], 0.05),
    ] {
        let update = material
            .update(&start, &strain([0.0, 0.0, 0.0]))
            .expect("an elastic step");
        assert_eq!(
            update,
            Update {
                state: start,
                d_eps_p: 0.0,
                d_eps33: 0.0,
                d_gamma: 0.0,
                beyond_table: false,
            },
            "from {start:?}"
        );
    }
}

/// Unloading from the yield surface is elastic: σ = σn + C Δε and Δε33 = −(ν/E)(Δσ11 + Δσ22),
/// with C Δε = (−22.4609375, −6.2890625, 0) MPa for Δε = (−1e-4, 0, 0) and
/// (−28.75, −28.75, 0) MPa for (−1e-4, −1e-4, 0).
#[test]
#[ignore = "FS-104"]
fn unloading_from_the_yield_surface_is_elastic() {
    let material = with_table(TABLE.to_vec());
    let cases = [
        (
            state([300.0, 0.0, 0.0], 0.0),
            [-1e-4, 0.0, 0.0],
            [277.539_062_5, -6.289_062_5, 0.0],
            0.28 * 28.75 / 207_000.0,
        ),
        (
            state([400.0, 400.0, 0.0], 0.05),
            [-1e-4, -1e-4, 0.0],
            [371.25, 371.25, 0.0],
            0.28 * 57.5 / 207_000.0,
        ),
    ];
    for (start, d_eps, stress, d_eps33) in cases {
        let update = material
            .update(&start, &strain(d_eps))
            .expect("an elastic step");
        let what = format!("from {start:?} with {d_eps:?}");
        assert_eq!(update.d_gamma, 0.0, "{what}: Δγ");
        assert_eq!(update.d_eps_p, 0.0, "{what}: Δε̄p");
        assert_eq!(update.state.eps_p, start.eps_p, "{what}: ε̄p");
        assert_stress(&update.state.stress, stress, 1e-12, &what);
        assert_rel(update.d_eps33, d_eps33, 1e-12, &format!("{what}: Δε33"));
    }
}

/// An elastic step reports `beyond_table` for its ε̄p, which is ε̄pn: true past the table's
/// last point (0.2), false at that point itself.
#[test]
#[ignore = "FS-104"]
fn an_elastic_step_reports_beyond_table_for_its_plastic_strain() {
    let material = with_table(TABLE.to_vec());
    for (eps_p, beyond) in [(0.25, true), (0.2, false)] {
        let start = state([0.0, 0.0, 0.0], eps_p);
        let update = material
            .update(&start, &strain([1e-4, 0.0, 0.0]))
            .expect("an elastic step");
        assert_eq!(update.d_gamma, 0.0, "ε̄p = {eps_p}: elastic");
        assert_eq!(update.state.eps_p, eps_p, "ε̄p = {eps_p}: kept");
        assert_eq!(update.beyond_table, beyond, "ε̄p = {eps_p}: beyond_table");
    }
}

/// 1000 random admissible states on the BH250 curve, with increments of up to 0.05 per
/// component that cross many of its points and run past its end: every update converges, the
/// new state is admissible, ends on the yield surface after a plastic step, and ε̄p never
/// decreases.
#[test]
#[ignore = "FS-104"]
fn random_steps_on_the_bh250_curve_converge_and_stay_admissible() {
    let points = common::bh250();
    let material = with_table(points.clone());
    let mut rng = SplitMix64::new(1);
    for i in 0..1000 {
        let eps_p = rng.uniform(0.0, 0.5);
        let direction = loop {
            let u = Stress2 {
                s11: rng.uniform(-1.0, 1.0),
                s22: rng.uniform(-1.0, 1.0),
                s12: rng.uniform(-1.0, 1.0),
            };
            if u.von_mises() > 1e-3 {
                break u;
            }
        };
        let scale = rng.uniform(0.0, 1.0) * table_sigma_y(&points, eps_p) / direction.von_mises();
        let start = state(
            [
                direction.s11 * scale,
                direction.s22 * scale,
                direction.s12 * scale,
            ],
            eps_p,
        );
        let d_eps = strain([
            rng.uniform(-0.05, 0.05),
            rng.uniform(-0.05, 0.05),
            rng.uniform(-0.05, 0.05),
        ]);
        let update = material
            .update(&start, &d_eps)
            .unwrap_or_else(|error| panic!("step {i}: {error}"));
        let new = update.state;
        let sigma_y = table_sigma_y(&points, new.eps_p);
        let what = format!("step {i} from {start:?} with {d_eps:?}");
        assert!(
            new.eps_p >= start.eps_p,
            "{what}: ε̄p decreased to {}",
            new.eps_p
        );
        assert!(
            new.stress.von_mises() <= sigma_y * (1.0 + 1e-12),
            "{what}: σ̄ = {} > σy = {sigma_y}",
            new.stress.von_mises()
        );
        if update.d_gamma > 0.0 {
            assert_rel(
                new.stress.von_mises(),
                sigma_y,
                1e-12,
                &format!("{what}: σ̄ = σy"),
            );
        }
        assert_eq!(update.beyond_table, new.eps_p > 0.5, "{what}: beyond_table");
    }
}

/// A NaN or infinite component of the state or of the increment gives NotFinite with the
/// input, bit for bit, never a result.
#[test]
#[ignore = "FS-104"]
fn a_value_that_is_not_finite_gives_not_finite_with_the_input() {
    let material = with_table(TABLE.to_vec());
    let base = ([250.0, 120.0, 60.0, 0.03], [0.001, 0.0, 0.0]);
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for k in 0..7 {
            let (mut s, mut d) = base;
            if k < 4 {
                s[k] = bad;
            } else {
                d[k - 4] = bad;
            }
            let (start, d_eps) = (state([s[0], s[1], s[2]], s[3]), strain(d));
            match material.update(&start, &d_eps) {
                Err(MaterialError::NotFinite {
                    state: got_state,
                    d_eps: got_d_eps,
                }) => {
                    let bits = |p: &PointState, e: &Strain2| {
                        [
                            p.stress.s11,
                            p.stress.s22,
                            p.stress.s12,
                            p.eps_p,
                            e.e11,
                            e.e22,
                            e.g12,
                        ]
                        .map(f64::to_bits)
                    };
                    assert_eq!(
                        bits(&got_state, &got_d_eps),
                        bits(&start, &d_eps),
                        "the input"
                    );
                }
                other => panic!("{bad} in input {k}: expected NotFinite, got {other:?}"),
            }
        }
    }
}
