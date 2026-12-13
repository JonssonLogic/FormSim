//! Acceptance tests of `formsim_core::testing` (FS-005, criteria 10 to 13).

use formsim_core::testing::{
    FdMismatch, FdOptions, SplitMix64, check_gradient, check_jacobian, fd_gradient, fd_jacobian,
};
use nalgebra::DMatrix;

/// 2⁻⁵³, the spacing of the values next_f64 returns.
const TWO_POW_M53: f64 = 1.0 / 9_007_199_254_740_992.0;

// ---------------------------------------------------------------------------------------------
// SplitMix64 (criterion 13)

#[test]
fn splitmix64_seed_0_gives_the_reference_stream() {
    // The SplitMix64 of JDK 8's SplittableRandom and splitmix64.c: the GOLDEN_GAMMA of Steele,
    // Lea & Flood (2014) with Stafford's Mix13 as the output mix. (The MurmurHash3 mix64 of
    // the paper's Figure 16 would give 0x9CA066F1A4AB2EEA first.) Values computed
    // independently by the orchestrator.
    let mut rng = SplitMix64::new(0);
    assert_eq!(rng.next_u64(), 0xE220_A839_7B1D_CDAF);
    assert_eq!(rng.next_u64(), 0x6E78_9E6A_A1B9_65F4);
    assert_eq!(rng.next_u64(), 0x06C4_5D18_8009_454F);
}

#[test]
fn first_next_f64_after_seed_0() {
    let mut rng = SplitMix64::new(0);
    assert_eq!(rng.next_f64(), 0.8833108082136426);
}

#[test]
fn next_f64_takes_the_top_53_bits_of_one_draw() {
    // The documented formula applied to the reference stream of seed 0.
    let stream = [
        0xE220_A839_7B1D_CDAF_u64,
        0x6E78_9E6A_A1B9_65F4,
        0x06C4_5D18_8009_454F,
    ];
    let mut rng = SplitMix64::new(0);
    for (i, u) in stream.iter().enumerate() {
        let expected = (u >> 11) as f64 * TWO_POW_M53;
        assert_eq!(rng.next_f64(), expected, "draw {i}");
    }
    // Each next_f64 used exactly one draw, so the stream goes on where it left off.
    let mut rng = SplitMix64::new(0);
    rng.next_f64();
    assert_eq!(rng.next_u64(), stream[1]);
}

#[test]
fn next_f64_stays_in_the_unit_interval() {
    let mut rng = SplitMix64::new(1);
    for _ in 0..100_000 {
        let x = rng.next_f64();
        assert!((0.0..1.0).contains(&x), "{x} is outside [0, 1)");
    }
}

#[test]
fn uniform_scales_next_f64() {
    let mut rng = SplitMix64::new(0);
    // lo + (hi − lo)·next_f64() with the first next_f64 of seed 0.
    assert_eq!(rng.uniform(-8.0, 8.0), -8.0 + 16.0 * 0.8833108082136426);

    // In general the result is in [lo, hi], but for these bounds it stays below hi: 16·u is at
    // most 16 − 2⁻⁴⁹, and −8 plus that is exactly 8 − 2⁻⁴⁹.
    let mut rng = SplitMix64::new(1);
    for _ in 0..10_000 {
        let x = rng.uniform(-8.0, 8.0);
        assert!((-8.0..8.0).contains(&x), "{x} is outside [-8, 8)");
    }
}

#[test]
fn a_clone_continues_the_same_stream() {
    let mut rng = SplitMix64::new(42);
    rng.next_u64();
    let mut copy = rng.clone();
    for _ in 0..10 {
        assert_eq!(rng.next_u64(), copy.next_u64());
    }
}

// ---------------------------------------------------------------------------------------------
// Finite differences: the step rule

#[test]
fn fd_options_default() {
    let options = FdOptions::default();
    assert_eq!(options.rel_step, 1e-6);
    assert_eq!(options.rtol, 1e-6);
    assert_eq!(options.atol, 0.0);
}

/// f(x) = x0³ + x1³. A central difference of x³ with step h is exactly 3x² + h².
fn cubes(x: &[f64]) -> f64 {
    x[0] * x[0] * x[0] + x[1] * x[1] * x[1]
}

#[test]
fn fd_gradient_uses_central_differences_with_the_documented_step() {
    // rel_step 0.25 at x = (4, 0.5): h0 = 0.25·4 = 1 and h1 = 0.25·max(0.5, 1) = 0.25, so the
    // differences are 3·16 + 1 = 49 and 3·0.25 + 0.0625 = 0.8125, both exact in f64. A fixed
    // step 0.25 would give 48.0625 for x0, a step without the floor 0.765625 for x1, a forward
    // difference 61, and a divisor h instead of 2h 98.
    assert_eq!(fd_gradient(cubes, &[4.0, 0.5], 0.25), vec![49.0, 0.8125]);
    // The step scales with |x_j|: max(x_j, 1) without the absolute value would give 48.0625.
    assert_eq!(fd_gradient(cubes, &[-4.0, -0.5], 0.25), vec![49.0, 0.8125]);
}

#[test]
fn fd_jacobian_puts_df_i_dx_j_in_row_i_column_j() {
    // F(x) = (x0³, x1³ + x0) at x = (4, 0.5) with rel_step 0.25, steps 1 and 0.25 as above.
    let f = |x: &[f64]| vec![x[0] * x[0] * x[0], x[1] * x[1] * x[1] + x[0]];
    let expected = DMatrix::from_row_slice(2, 2, &[49.0, 0.0, 1.0, 0.8125]);
    assert_eq!(fd_jacobian(f, &[4.0, 0.5], 0.25), expected);
}

#[test]
fn finite_differences_of_no_variables_are_empty() {
    assert!(fd_gradient(|_: &[f64]| 1.0, &[], 1e-6).is_empty());
    let jacobian = fd_jacobian(|_: &[f64]| vec![1.0, 2.0], &[], 1e-6);
    assert_eq!(jacobian.shape(), (2, 0));
    assert_eq!(
        check_gradient(|_: &[f64]| 1.0, &[], &[], FdOptions::default()),
        Ok(())
    );
}

// ---------------------------------------------------------------------------------------------
// check_gradient (criteria 10 and 11)

/// Criterion 10's point.
const X10: [f64; 6] = [0.3, -1.1, 0.7, 1.9, -0.4, 0.05];

/// f(x) = Σ sin(x_i)·x_((i+1) mod 6).
fn ring(x: &[f64]) -> f64 {
    (0..6)
        .map(|i| x[i].sin() * x[(i + 1) % 6])
        .fold(0.0, |sum, term| sum + term)
}

/// ∂f/∂x_k = cos(x_k)·x_(k+1) + sin(x_(k−1)), indices mod 6.
fn ring_gradient(x: &[f64]) -> Vec<f64> {
    (0..6)
        .map(|k| x[k].cos() * x[(k + 1) % 6] + x[(k + 5) % 6].sin())
        .collect()
}

#[test]
fn check_gradient_passes_the_analytic_gradient() {
    let gradient = ring_gradient(&X10);
    assert_eq!(
        check_gradient(ring, &gradient, &X10, FdOptions::default()),
        Ok(())
    );
}

#[test]
fn check_gradient_finds_every_doubled_or_negated_component() {
    let gradient = ring_gradient(&X10);
    for k in 0..6 {
        for (change, factor) in [("doubled", 2.0), ("negated", -1.0)] {
            let mut wrong = gradient.clone();
            wrong[k] *= factor;
            let mismatch = check_gradient(ring, &wrong, &X10, FdOptions::default())
                .expect_err(&format!("component {k} {change} passed"));
            assert_eq!(
                (mismatch.row, mismatch.col),
                (0, k),
                "component {k} {change}"
            );
            assert_eq!(mismatch.analytic, wrong[k]);
            assert!(mismatch.error > mismatch.allowed, "{mismatch:?}");
            // The finite difference is the true derivative within the allowed error, criterion
            // 10's tolerance (here 1e-6 of the largest entry, at most 2.0018).
            assert!(
                (mismatch.finite_difference - gradient[k]).abs() <= mismatch.allowed,
                "{mismatch:?}"
            );
        }
    }
}

/// f(x) = ½Σx_i² + x0·x1, gradient (x0 + x1, x0 + x1, x2).
fn quadratic(x: &[f64]) -> f64 {
    0.5 * (x[0] * x[0] + x[1] * x[1] + x[2] * x[2]) + x[0] * x[1]
}

#[test]
fn check_gradient_passes_at_large_coordinates() {
    // Criterion 11: at |x| ~ 1e8, f ~ 5e16, rounded in steps of 8. A fixed step of 1e-6 makes
    // a difference of 200 for x0, of which one such step is 4 % (relative error 0.04, computed
    // by the orchestrator), far above rtol 1e-6. The relative step 1e-6·|x_j| makes
    // differences of 2e10 to 1.8e11.
    let x = [1e8, -2e8, 3e8];
    let gradient = [x[0] + x[1], x[0] + x[1], x[2]];
    assert_eq!(
        check_gradient(quadratic, &gradient, &x, FdOptions::default()),
        Ok(())
    );

    // Steps of about 1e-6 (rel_step 1e-14 gives 1e-6, 2e-6 and 3e-6) fail at the same point,
    // so this point does test the step rule.
    let tiny_steps = FdOptions {
        rel_step: 1e-14,
        ..FdOptions::default()
    };
    assert!(check_gradient(quadratic, &gradient, &x, tiny_steps).is_err());
}

#[test]
fn check_gradient_passes_at_zero() {
    // The floor max(|x_j|, 1) keeps the step at 1e-6 at x_j = 0; a purely relative step would
    // be 0 and give 0/0.
    let f = |x: &[f64]| x[0].sin() + x[1] * x[1];
    assert_eq!(
        check_gradient(f, &[1.0, 0.0], &[0.0, 0.0], FdOptions::default()),
        Ok(())
    );
}

#[test]
fn small_entries_are_judged_against_the_largest_entry() {
    // f = 1000·x0 + x1: the scale is 1000, so the allowed error is 1e-6·1000 = 1e-3 for every
    // entry, also for the derivative 1.
    let f = |x: &[f64]| 1000.0 * x[0] + x[1];
    let x = [0.3, 0.7];
    assert_eq!(
        check_gradient(f, &[1000.0, 1.0 + 5e-4], &x, FdOptions::default()),
        Ok(())
    );
    let mismatch = check_gradient(f, &[1000.0, 1.0 + 2e-3], &x, FdOptions::default())
        .expect_err("an error of 2e-3 exceeds 1e-3");
    assert_eq!(mismatch.col, 1);
    // The scale is 1000 up to the rounding of the finite difference (about 3e-8), so the
    // allowed error is 1e-3 within 1e-13; 1e-12 leaves room for that and nothing more.
    assert!((mismatch.allowed - 1e-3).abs() <= 1e-12, "{mismatch:?}");
}

#[test]
fn the_scale_takes_both_analytic_and_finite_difference_values() {
    let x = [0.3, 0.7];
    // f = 10·x0 + x1 with rtol 0.1: the largest |d| is 10, so 1.0 is allowed and the error
    // 0.99 at x1 passes. A scale of the |a| alone, 9.5, would allow only 0.95.
    let f = |x: &[f64]| 10.0 * x[0] + x[1];
    let rtol_tenth = FdOptions {
        rtol: 0.1,
        ..FdOptions::default()
    };
    assert_eq!(check_gradient(f, &[9.5, 1.99], &x, rtol_tenth), Ok(()));

    // f = x0 + x1 with rtol 0.5: the largest |a| is 1.9, so 0.95 is allowed and the error 0.9
    // at x0 passes. A scale of the |d| alone, 1, would allow only 0.5.
    let g = |x: &[f64]| x[0] + x[1];
    let rtol_half = FdOptions {
        rtol: 0.5,
        ..FdOptions::default()
    };
    assert_eq!(check_gradient(g, &[1.9, 1.0], &x, rtol_half), Ok(()));
}

#[test]
fn atol_is_added_to_the_allowed_error() {
    let f = |x: &[f64]| x[0];
    let options = FdOptions {
        rtol: 0.0,
        atol: 1e-3,
        ..FdOptions::default()
    };
    assert_eq!(check_gradient(f, &[1.0 + 5e-4], &[2.0], options), Ok(()));
    let mismatch = check_gradient(f, &[1.0 + 2e-3], &[2.0], options)
        .expect_err("an error of 2e-3 exceeds atol 1e-3");
    assert_eq!(mismatch.allowed, 1e-3);

    // Both at once: 1e-3 + 1e-3·1.0015 ≈ 2e-3 is allowed, so the error 1.5e-3 passes. The
    // larger of the two alone would allow only about 1e-3.
    let both = FdOptions {
        rtol: 1e-3,
        atol: 1e-3,
        ..FdOptions::default()
    };
    assert_eq!(check_gradient(f, &[1.0 + 1.5e-3], &[2.0], both), Ok(()));
}

#[test]
fn check_gradient_reports_the_worst_entry() {
    let gradient = ring_gradient(&X10);
    let mut wrong = gradient.clone();
    wrong[1] += 0.1;
    wrong[3] += 0.5;
    wrong[4] -= 0.2;
    let mismatch = check_gradient(ring, &wrong, &X10, FdOptions::default())
        .expect_err("three wrong components passed");
    assert_eq!(mismatch.col, 3);
    // Criterion 10's tolerance, 1e-6 of the largest entry (about 1); the finite differences
    // at this point are within about 3e-11 of the derivatives.
    assert!((mismatch.error - 0.5).abs() <= 1e-6, "{mismatch:?}");
}

#[test]
fn a_nan_error_is_worse_than_any_finite_error() {
    let gradient = ring_gradient(&X10);
    // NaN first: a later finite error must not take its place.
    let mut wrong = gradient.clone();
    wrong[1] = f64::NAN;
    wrong[3] += 0.5;
    let mismatch = check_gradient(ring, &wrong, &X10, FdOptions::default())
        .expect_err("a NaN component passed");
    assert_eq!(mismatch.col, 1, "{mismatch:?}");
    // NaN last: it must take the place of the earlier finite error.
    let mut wrong = gradient.clone();
    wrong[1] += 0.5;
    wrong[3] = f64::NAN;
    let mismatch = check_gradient(ring, &wrong, &X10, FdOptions::default())
        .expect_err("a NaN component passed");
    assert_eq!(mismatch.col, 3, "{mismatch:?}");
}

#[test]
fn non_finite_values_never_pass() {
    let gradient = ring_gradient(&X10);
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut wrong = gradient.clone();
        wrong[2] = bad;
        let mismatch = check_gradient(ring, &wrong, &X10, FdOptions::default())
            .expect_err(&format!("{bad} passed"));
        assert_eq!(mismatch.col, 2, "{bad}");
        // The scale leaves non-finite values out, so the allowed error stays finite.
        assert!(mismatch.allowed.is_finite(), "{bad}: {mismatch:?}");
    }
    // A function that is NaN where it is evaluated cannot be checked either.
    let mismatch = check_gradient(|_: &[f64]| f64::NAN, &[0.0], &[1.0], FdOptions::default())
        .expect_err("a NaN finite difference passed");
    assert_eq!(mismatch.col, 0);
}

#[test]
#[should_panic(expected = "gradient")]
fn check_gradient_panics_on_a_length_mismatch() {
    let _ = check_gradient(ring, &[1.0, 2.0], &X10, FdOptions::default());
}

#[test]
fn mismatch_message_names_the_entry() {
    let mismatch = FdMismatch {
        row: 2,
        col: 5,
        analytic: 1.5,
        finite_difference: 1.0,
        error: 0.5,
        allowed: 1e-6,
    };
    let message = mismatch.to_string();
    assert!(message.contains("(2, 5)"), "{message}");
    assert!(message.contains("error 5e-1"), "{message}");
    assert!(message.contains("allowed 1e-6"), "{message}");

    // A NaN error is not greater than anything, so the message must not claim it is.
    let nan = FdMismatch {
        analytic: f64::NAN,
        error: f64::NAN,
        ..mismatch
    };
    let message = nan.to_string();
    assert!(message.contains("error NaN"), "{message}");
    assert!(!message.contains('>'), "{message}");
}

// ---------------------------------------------------------------------------------------------
// check_jacobian (criterion 12)

/// Criterion 12's point.
const X12: [f64; 3] = [0.5, -0.3, 1.2];

/// F(x) = (x0·x1, sin x2 + x0², e^x1·x2).
fn mixed(x: &[f64]) -> Vec<f64> {
    vec![x[0] * x[1], x[2].sin() + x[0] * x[0], x[1].exp() * x[2]]
}

fn mixed_jacobian(x: &[f64]) -> DMatrix<f64> {
    #[rustfmt::skip]
    let entries = [
        x[1],       x[0],               0.0,
        2.0 * x[0], 0.0,                x[2].cos(),
        0.0,        x[1].exp() * x[2],  x[1].exp(),
    ];
    DMatrix::from_row_slice(3, 3, &entries)
}

#[test]
fn check_jacobian_passes_the_analytic_jacobian() {
    assert_eq!(
        check_jacobian(mixed, &mixed_jacobian(&X12), &X12, FdOptions::default()),
        Ok(())
    );
}

#[test]
fn check_jacobian_fails_the_transposed_jacobian() {
    let transposed = mixed_jacobian(&X12).transpose();
    let mismatch = check_jacobian(mixed, &transposed, &X12, FdOptions::default())
        .expect_err("the transposed Jacobian passed");
    assert!(mismatch.error > mismatch.allowed, "{mismatch:?}");
    // The largest differences are between the entries (1, 2) and (2, 1), whose analytic
    // values cos 1.2 and 1.2·e^−0.3 differ by 0.53; the finite-difference noise picks one.
    assert!(
        [(1, 2), (2, 1)].contains(&(mismatch.row, mismatch.col)),
        "{mismatch:?}"
    );
}

#[test]
fn check_jacobian_reports_row_and_column_of_a_wrong_entry() {
    // A 2 × 3 Jacobian, so a swapped row and column cannot name a valid entry.
    let f = |x: &[f64]| vec![x[0] * x[1] * x[2], x[0] + 2.0 * x[1] - x[2]];
    let x = [1.0, 2.0, 3.0];
    let mut jacobian = DMatrix::from_row_slice(2, 3, &[6.0, 3.0, 2.0, 1.0, 2.0, -1.0]);
    assert_eq!(
        check_jacobian(f, &jacobian, &x, FdOptions::default()),
        Ok(())
    );

    jacobian[(0, 2)] = 5.0;
    let mismatch =
        check_jacobian(f, &jacobian, &x, FdOptions::default()).expect_err("a wrong entry passed");
    assert_eq!((mismatch.row, mismatch.col), (0, 2));
    assert_eq!(mismatch.analytic, 5.0);
    // The finite difference is the true derivative 2 within the allowed error, 1e-6 of the
    // largest entry, 6. (f_0 is linear in x2, so it is exact up to rounding, about 1e-10.)
    assert!(
        (mismatch.finite_difference - 2.0).abs() <= mismatch.allowed,
        "{mismatch:?}"
    );
}

#[test]
fn check_jacobian_judges_every_entry_against_the_largest_of_the_matrix() {
    // F = (1000·x0, x1): the scale is 1000, so 1e-3 is allowed in row 1 as well, and the
    // error 5e-4 there passes. A scale per row would allow only about 1e-6 in row 1.
    let f = |x: &[f64]| vec![1000.0 * x[0], x[1]];
    let jacobian = DMatrix::from_row_slice(2, 2, &[1000.0, 0.0, 0.0, 1.0 + 5e-4]);
    assert_eq!(
        check_jacobian(f, &jacobian, &[0.3, 0.7], FdOptions::default()),
        Ok(())
    );
}

#[test]
#[should_panic(expected = "Jacobian")]
fn check_jacobian_panics_on_a_shape_mismatch() {
    let _ = check_jacobian(mixed, &DMatrix::zeros(3, 2), &X12, FdOptions::default());
}
