//! Finite input that the arithmetic cannot handle: an overflow in C Δε gives an error with the
//! input, never a result with NaN in it (FS-104, implementation notes; material.md,
//! "Pitfalls": no silent failures). Added by the implementation, beside the scaffold's tests.

use formsim_core::math::{Strain2, Stress2};
use formsim_material::{
    Elastic, Hardening, HardeningTable, MaterialError, PointState, Swift, VonMises,
};

const E: f64 = 207_000.0;
const NU: f64 = 0.28;

fn table_material() -> VonMises {
    VonMises {
        elastic: Elastic::new(E, NU).expect("valid elastic constants"),
        hardening: Hardening::Table(
            HardeningTable::new(vec![
                (0.0, 300.0),
                (0.01, 340.0),
                (0.05, 400.0),
                (0.2, 480.0),
            ])
            .expect("a valid table"),
        ),
    }
}

fn swift_material() -> VonMises {
    VonMises {
        elastic: Elastic::new(E, NU).expect("valid elastic constants"),
        hardening: Hardening::Swift(Swift::new(550.0, 0.01, 0.22).expect("valid parameters")),
    }
}

/// An increment of 1e306 overflows E/(1 − ν²) · Δε to infinity, and infinity minus infinity in
/// the eigenbasis is NaN: the corrector cannot converge, and says so with the input.
#[test]
fn an_overflow_in_the_elastic_predictor_is_not_converged_with_the_input() {
    let state = PointState {
        stress: Stress2 {
            s11: 100.0,
            s22: -50.0,
            s12: 10.0,
        },
        eps_p: 0.1,
    };
    let d_eps = Strain2 {
        e11: 1e306,
        e22: -1e306,
        g12: 0.0,
    };
    for material in [table_material(), swift_material()] {
        match material.update(&state, &d_eps) {
            Err(MaterialError::NotConverged {
                state: got_state,
                d_eps: got_d_eps,
            }) => {
                assert_eq!(got_state, state, "the state");
                assert_eq!(got_d_eps, d_eps, "the increment");
            }
            other => panic!("expected NotConverged, got {other:?}"),
        }
    }
}

/// Very large but representable increments either converge to a finite state on the yield
/// surface or return an error; they never return a state with NaN or infinity.
#[test]
fn large_increments_give_a_finite_state_or_an_error() {
    let state = PointState {
        stress: Stress2 {
            s11: 200.0,
            s22: 100.0,
            s12: -30.0,
        },
        eps_p: 0.05,
    };
    for scale in [1.0, 1e3, 1e6, 1e9, 1e12, 1e20, 1e100] {
        let d_eps = Strain2 {
            e11: 0.01 * scale,
            e22: -0.003 * scale,
            g12: 0.02 * scale,
        };
        for material in [table_material(), swift_material()] {
            if let Ok(update) = material.update(&state, &d_eps) {
                let s = update.state.stress;
                assert!(
                    [s.s11, s.s22, s.s12, update.state.eps_p, update.d_eps33]
                        .iter()
                        .all(|x| x.is_finite()),
                    "scale {scale}: {update:?}"
                );
                assert!(update.d_gamma > 0.0, "scale {scale}: plastic");
            }
        }
    }
}

/// A negative ε̄pn, which only a caller's error gives, never panics (the documentation of
/// `VonMises::update`).
#[test]
fn a_negative_plastic_strain_does_not_panic() {
    let d_eps = Strain2 {
        e11: 0.004,
        e22: -0.001,
        g12: 0.003,
    };
    for eps_p in [-0.001, -0.5, -1.0] {
        let state = PointState {
            stress: Stress2::default(),
            eps_p,
        };
        for material in [table_material(), swift_material()] {
            let _ = material.update(&state, &d_eps);
        }
    }
}
