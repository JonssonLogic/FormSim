//! Tests of the plastic corrector beyond the scaffold's (FS-104, review rounds 1 and 2): steps
//! over a kink of the table that need Newton's steps from the right of the root, and the
//! rounding case F(0) <= 0.

use formsim_core::math::{Strain2, Stress2};
use formsim_core::testing::SplitMix64;
use formsim_material::{Elastic, Hardening, HardeningTable, PointState, VonMises};

const E: f64 = 207_000.0;
const NU: f64 = 0.28;

/// σy of a table, linear between points and continued past the last, by a linear scan that
/// shares no code with the material.
fn table_sigma_y(points: &[(f64, f64)], eps_p: f64) -> f64 {
    let k = points
        .iter()
        .rposition(|&(x, _)| x <= eps_p)
        .expect("ε̄p >= 0")
        .min(points.len() - 2);
    let ((x0, y0), (x1, y1)) = (points[k], points[k + 1]);
    y0 + (y1 - y0) / (x1 - x0) * (eps_p - x0)
}

/// Asserts |actual − expected| <= rtol·|expected|.
fn assert_rel(actual: f64, expected: f64, rtol: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= rtol * expected.abs(),
        "{what}: {actual:e}, expected {expected:e} within {rtol:e} relative"
    );
}

/// A flat segment followed by a very steep one: F bends sharply at the kink.
const KINK_TABLE: [(f64, f64); 4] = [
    (0.0, 250.0),
    (0.022, 250.0),
    (0.0226, 9680.0),
    (0.037, 9680.0),
];

fn material(points: &[(f64, f64)]) -> VonMises {
    VonMises {
        elastic: Elastic::new(E, NU).expect("valid elastic constants"),
        hardening: Hardening::Table(HardeningTable::new(points.to_vec()).expect("a valid table")),
    }
}

/// Admissible steps over the kink that an iteration without Newton's steps from the right of
/// the root does not finish in 50 evaluations of F: it bisects after every overshoot and
/// converges only linearly. Which steps show this depends on the test of Newton's speed. With
/// rtsafe's test, which compares Newton's step with the step before the last, the step of
/// review round 1 fails. With the corrector's variant, which compares it with the last step,
/// that step converges in 33 evaluations, but the two steps of review round 2 fail. With
/// Newton's steps from either side of the root, each step needs at most 17 evaluations, with
/// either test.
#[test]
fn steps_over_the_kink_that_need_newton_steps_from_the_right_converge() {
    let steps = [
        (
            "the step of review round 1",
            PointState {
                stress: Stress2 {
                    s11: -71.482_892_093_352_7,
                    s22: 166.755_611_734_821_14,
                    s12: -74.587_158_957_263_16,
                },
                eps_p: 0.001_018_891_241_485_113_7,
            },
            Strain2 {
                e11: 0.001_473_978_677_847_265_2,
                e22: -0.013_391_666_514_274_57,
                g12: 0.031_787_670_136_891_31,
            },
        ),
        (
            "the first step of review round 2",
            PointState {
                stress: Stress2 {
                    s11: 44.721_474_780_713_04,
                    s22: 15.011_672_998_118_717,
                    s12: -39.700_280_534_307_88,
                },
                eps_p: 0.000_980_565_092_015_352,
            },
            Strain2 {
                e11: -0.001_455_460_653_613_752,
                e22: 0.014_432_388_845_620_217,
                g12: -0.026_583_315_245_022_276,
            },
        ),
        (
            "the second step of review round 2",
            PointState {
                stress: Stress2 {
                    s11: -7.792_942_129_818_217_5,
                    s22: 55.899_985_936_714_515,
                    s12: 48.626_847_546_390_294,
                },
                eps_p: 0.002_830_905_102_340_448,
            },
            Strain2 {
                e11: 0.001_949_030_788_965_064_3,
                e22: 0.017_075_396_821_983_668,
                g12: 0.002_512_611_032_180_367_4,
            },
        ),
    ];
    let material = material(&KINK_TABLE);
    for (what, start, d_eps) in steps {
        assert!(
            start.stress.von_mises() <= table_sigma_y(&KINK_TABLE, start.eps_p),
            "{what}: the start is admissible"
        );
        let update = material
            .update(&start, &d_eps)
            .unwrap_or_else(|error| panic!("{what}: {error}"));
        assert!(update.d_gamma > 0.0, "{what}: plastic: {update:?}");
        assert_eq!(
            update.state.eps_p,
            start.eps_p + update.d_eps_p,
            "{what}: ε̄pn+1"
        );
        assert_rel(
            update.state.stress.von_mises(),
            table_sigma_y(&KINK_TABLE, update.state.eps_p),
            1e-12,
            &format!("{what}: σ̄ = σy(ε̄pn+1)"),
        );
    }
}

/// 100 000 random admissible steps on the kink table: every one converges. Without Newton's
/// steps from the right of the root, 38 of them fail with rtsafe's speed test (the code of
/// review round 1), and 2 with the corrector's variant: steps 41 117 and 96 766, the steps of
/// review round 2 above.
#[test]
fn random_steps_on_the_kink_table_converge() {
    let material = material(&KINK_TABLE);
    let mut rng = SplitMix64::new(7);
    for i in 0..100_000 {
        let eps_p = rng.uniform(0.0, 0.037);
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
        let scale =
            rng.uniform(0.0, 1.0) * table_sigma_y(&KINK_TABLE, eps_p) / direction.von_mises();
        let start = PointState {
            stress: Stress2 {
                s11: direction.s11 * scale,
                s22: direction.s22 * scale,
                s12: direction.s12 * scale,
            },
            eps_p,
        };
        let d_eps = Strain2 {
            e11: rng.uniform(-0.05, 0.05),
            e22: rng.uniform(-0.05, 0.05),
            g12: rng.uniform(-0.05, 0.05),
        };
        let update = material
            .update(&start, &d_eps)
            .unwrap_or_else(|error| panic!("step {i} from {start:?} with {d_eps:?}: {error}"));
        if update.d_gamma > 0.0 {
            assert_rel(
                update.state.stress.von_mises(),
                table_sigma_y(&KINK_TABLE, update.state.eps_p),
                1e-12,
                &format!("step {i}: σ̄ = σy"),
            );
        }
    }
}

/// The trial stress exceeds σy(ε̄pn) by less than the rounding of the eigenbasis, so that F(0)
/// is not positive: the step returns exactly what an elastic step returns, σ* and the elastic
/// Δε33, and not a stress rebuilt through the eigenbasis.
#[test]
fn a_trial_stress_on_the_surface_to_rounding_is_returned_as_it_is() {
    let points = [(0.0, 300.0), (0.01, 340.0), (0.05, 400.0), (0.2, 480.0)];
    let material = material(&points);
    let start = PointState {
        stress: Stress2 {
            s11: 226.338_343_690_320_02,
            s22: -198.562_822_845_915_4,
            s12: -149.671_354_066_623_54,
        },
        eps_p: 0.144_381_354_551_773_45,
    };
    let d_eps = Strain2 {
        e11: 9.158_452_076_945_522e-18,
        e22: 9.395_263_122_903_174e-18,
        g12: 0.0,
    };
    let d_sigma = material.elastic.stress_increment(&d_eps);
    let trial = Stress2 {
        s11: start.stress.s11 + d_sigma.s11,
        s22: start.stress.s22 + d_sigma.s22,
        s12: start.stress.s12 + d_sigma.s12,
    };
    let sigma_y = table_sigma_y(&points, start.eps_p);
    assert!(
        trial.von_mises() > sigma_y,
        "the trial stress is just above the surface: {} against {sigma_y}",
        trial.von_mises()
    );
    let update = material.update(&start, &d_eps).expect("the update works");
    assert_eq!(update.state.stress, trial, "σn+1 = σ*");
    assert_eq!(update.state.eps_p, start.eps_p, "ε̄p");
    assert_eq!(update.d_eps_p, 0.0, "Δε̄p");
    assert_eq!(update.d_gamma, 0.0, "Δγ");
    assert_eq!(
        update.d_eps33,
        -(NU / E) * (d_sigma.s11 + d_sigma.s22),
        "Δε33 is the elastic one"
    );
    assert!(!update.beyond_table, "ε̄p = 0.144 lies inside the table");
}
