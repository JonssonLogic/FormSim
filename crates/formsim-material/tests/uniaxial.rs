//! The uniaxial material-point test with the BH250 curve (FS-104, criterion 7; material.md,
//! "Uniaxial check").
//!
//! The driver prescribes Δε11 = ±0.001 per step with Δγ12 = 0, and finds Δε22 such that σ22 = 0
//! after the step. Under uniaxial stress σ̄ = |σ11|, so every plastic step must land on the
//! hardening curve, with r = 1 and ε̄p equal to the sum of |Δε11ᵖ|.

mod common;

use common::{E, NU, assert_rel, table_sigma_y};
use formsim_core::math::Strain2;
use formsim_material::{Elastic, Hardening, HardeningTable, PointState, Update, VonMises};

/// The tolerance of the driver on σ22: |σ22| <= 1e-9·|σ11| (FS-104, criterion 7; material.md,
/// "Uniaxial check", gives 1e-9·σy, which is the same once the point yields).
const SIGMA22_TOLERANCE: f64 = 1e-9;

fn bh250() -> VonMises {
    VonMises {
        elastic: Elastic::new(E, NU).expect("valid elastic constants"),
        hardening: Hardening::Table(HardeningTable::new(common::bh250()).expect("a valid table")),
    }
}

/// One step with Δε11 = `d11` and Δγ12 = 0, with Δε22 such that σ22 = 0 after the step, by the
/// Illinois variant of regula falsi on the bracket [−|d11|, |d11|], in which σ22 rises with
/// Δε22 and changes sign.
fn uniaxial_step(material: &VonMises, start: &PointState, d11: f64) -> (Strain2, Update) {
    let step = |d22: f64| {
        let d_eps = Strain2 {
            e11: d11,
            e22: d22,
            g12: 0.0,
        };
        let update = material
            .update(start, &d_eps)
            .unwrap_or_else(|error| panic!("Δε = {d_eps:?} from {start:?}: {error}"));
        (d_eps, update)
    };
    let (mut lo, mut hi) = (-d11.abs(), d11.abs());
    let (mut f_lo, mut f_hi) = (step(lo).1.state.stress.s22, step(hi).1.state.stress.s22);
    assert!(
        f_lo < 0.0 && f_hi > 0.0,
        "σ22 = {f_lo} at Δε22 = {lo} and {f_hi} at {hi} do not bracket 0"
    );
    // Which end the last iteration replaced: 1 the lower, -1 the upper, 0 none yet.
    let mut replaced = 0;
    for _ in 0..200 {
        let d22 = (lo * f_hi - hi * f_lo) / (f_hi - f_lo);
        let (d_eps, update) = step(d22);
        let f = update.state.stress.s22;
        if f.abs() <= SIGMA22_TOLERANCE * update.state.stress.s11.abs() {
            return (d_eps, update);
        }
        // Illinois: when the same end is replaced twice in a row, halve σ22 at the other end.
        if f < 0.0 {
            (lo, f_lo) = (d22, f);
            if replaced == 1 {
                f_hi *= 0.5;
            }
            replaced = 1;
        } else {
            (hi, f_hi) = (d22, f);
            if replaced == -1 {
                f_lo *= 0.5;
            }
            replaced = -1;
        }
    }
    panic!("no Δε22 with σ22 = 0 for Δε11 = {d11} from {start:?}");
}

/// The most steps the test takes: about 600 steps of |Δε11| = 0.001 bring ε̄p to 0.6, so a
/// material that never yields fails here instead of looping for ever.
const MAX_STEPS: usize = 1000;

/// Loads in steps of Δε11 = `d11` until ε̄p reaches 0.6, past the end of the curve at 0.5,
/// and checks every step.
fn uniaxial_test(d11: f64) {
    let points = common::bh250();
    let material = bh250();
    let mut state = PointState::default();
    let mut sum_plastic = 0.0;
    let (mut steps, mut plastic_steps, mut beyond_steps) = (0, 0, 0);
    while state.eps_p < 0.6 {
        assert!(
            steps < MAX_STEPS,
            "ε̄p = {} after {MAX_STEPS} steps of Δε11 = {d11}; about 600 steps reach 0.6",
            state.eps_p
        );
        steps += 1;
        let (d_eps, update) = uniaxial_step(&material, &state, d11);
        let new = update.state;
        let what = format!("Δε11 = {d11}, step to ε̄p = {}", new.eps_p);
        // The plastic strain increment from the strains: Δεᵖ = Δε − C⁻¹Δσ.
        let (ds11, ds22) = (
            new.stress.s11 - state.stress.s11,
            new.stress.s22 - state.stress.s22,
        );
        let dp11 = d_eps.e11 - (ds11 - NU * ds22) / E;
        let dp22 = d_eps.e22 - (ds22 - NU * ds11) / E;
        if update.d_gamma > 0.0 {
            plastic_steps += 1;
            sum_plastic += dp11.abs();
            // The tolerances of FS-104, criterion 7: |σ11| = σy within 1e-8 relative, where
            // σ̄ and |σ11| differ by about |σ22|/2 <= 5e-10·|σ11|; Δε22ᵖ/Δε11ᵖ = −0.5 within
            // 1e-6, because the driver's σ22 tilts the flow direction by about 1e-9 and the
            // rest is room for the cancellation in Δεᵖ = Δε − C⁻¹Δσ when the plastic part of a
            // step is small; and ε̄p = Σ|Δε11ᵖ| within 1e-9 relative.
            let sigma_y = table_sigma_y(&points, new.eps_p);
            assert_rel(
                new.stress.s11.abs(),
                sigma_y,
                1e-8,
                &format!("{what}: |σ11| = σy"),
            );
            assert!(
                (dp22 / dp11 + 0.5).abs() <= 1e-6,
                "{what}: Δε22ᵖ/Δε11ᵖ = {}, expected −0.5",
                dp22 / dp11
            );
            assert_rel(
                new.eps_p,
                sum_plastic,
                1e-9,
                &format!("{what}: ε̄p = Σ|Δε11ᵖ|"),
            );
        } else {
            assert_eq!(new.eps_p, state.eps_p, "{what}: an elastic step keeps ε̄p");
        }
        assert_eq!(update.beyond_table, new.eps_p > 0.5, "{what}: beyond_table");
        if update.beyond_table {
            beyond_steps += 1;
        }
        state = new;
    }
    assert!(plastic_steps > 500, "{plastic_steps} plastic steps");
    assert!(beyond_steps > 0, "the test runs past the end of the curve");
    assert_eq!(
        state.stress.s11.signum(),
        d11.signum(),
        "σ11 has the sign of the load"
    );
}

/// Verifies R-MAT-03.
#[test]
#[ignore = "FS-104"]
fn uniaxial_tension_reproduces_the_bh250_curve() {
    uniaxial_test(0.001);
}

/// Verifies R-MAT-03.
#[test]
#[ignore = "FS-104"]
fn uniaxial_compression_reproduces_the_bh250_curve() {
    uniaxial_test(-0.001);
}
