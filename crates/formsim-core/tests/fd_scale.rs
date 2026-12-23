//! Acceptance tests of the per-entry scale of the finite-difference checks in
//! `formsim_core::testing` (FS-017, criteria 1 to 5).
//!
//! Under `FdScale::Global`, FS-005's rule and the default, every entry is judged against the
//! largest |a| or |d| of all entries, so a wrong entry far below the largest one passes. Under
//! `FdScale::Entry` each entry is judged against its own size:
//! allowed = atol + rtol·max(|a|, |d|). FS-005's tests of the global rule are in `testing.rs`.

use formsim_core::testing::{FdOptions, FdScale, check_gradient, check_jacobian};
use nalgebra::DMatrix;

/// The per-entry scale with the given tolerances and the default step.
fn entry(rtol: f64, atol: f64) -> FdOptions {
    FdOptions {
        rtol,
        atol,
        scale: FdScale::Entry,
        ..FdOptions::default()
    }
}

// ---------------------------------------------------------------------------------------------
// The default (criterion 5)

#[test]
fn the_default_scale_is_global() {
    assert_eq!(FdOptions::default().scale, FdScale::Global);
    assert_eq!(FdScale::default(), FdScale::Global);
}

// ---------------------------------------------------------------------------------------------
// A wrong coupling term in a Jacobian (criteria 1 and 3)

/// Criterion 1's point.
const X: [f64; 3] = [0.5, -0.3, 1.2];

/// Criterion 1's F(x) = (1e3·x0 + 1e-4·x1·x2, 1e3·x1 − 1e-4·x0², 1e3·x2 + 1e-4·sin x0): a
/// diagonal of 1e3 and coupling terms seven orders of magnitude smaller, as in a consistent
/// tangent.
fn coupled(x: &[f64]) -> Vec<f64> {
    vec![
        1e3 * x[0] + 1e-4 * x[1] * x[2],
        1e3 * x[1] - 1e-4 * x[0] * x[0],
        1e3 * x[2] + 1e-4 * x[0].sin(),
    ]
}

/// The analytic Jacobian of [`coupled`]; at criterion 1's point J[0][1] = 1e-4·x2 = 1.2e-4.
fn coupled_jacobian(x: &[f64]) -> DMatrix<f64> {
    #[rustfmt::skip]
    let entries = [
        1e3,               1e-4 * x[2], 1e-4 * x[1],
        -2e-4 * x[0],      1e3,         0.0,
        1e-4 * x[0].cos(), 0.0,         1e3,
    ];
    DMatrix::from_row_slice(3, 3, &entries)
}

/// Criterion 1's wrong Jacobian: J[0][1] = −1.2e-4 instead of 1.2e-4.
fn wrong_sign_jacobian() -> DMatrix<f64> {
    let mut jacobian = coupled_jacobian(&X);
    jacobian[(0, 1)] = -1.2e-4;
    jacobian
}

#[test]
fn entry_scale_accepts_the_analytic_jacobian() {
    // The finite differences of the entries of about 1e-4 are rounded by up to about 1.2e-8
    // (FS-017). Even their rounding bound ε·|F_i|/h_j, at most 2.7e-7 here, is below the allowed
    // 1e-6 + 1e-6·|entry|.
    assert_eq!(
        check_jacobian(coupled, &coupled_jacobian(&X), &X, entry(1e-6, 1e-6)),
        Ok(())
    );
}

#[test]
fn entry_scale_with_the_default_atol_0_rejects_the_analytic_jacobian() {
    // With atol 0 an entry of about 1e-4 is allowed rtol·1e-4 = 1e-10, far below the rounding
    // of the finite differences of such entries, up to about 1.2e-8 (FS-017). This is why Entry
    // needs an atol.
    let options = FdOptions {
        scale: FdScale::Entry,
        ..FdOptions::default()
    };
    let mismatch = check_jacobian(coupled, &coupled_jacobian(&X), &X, options)
        .expect_err("the rounding of the small entries passed an allowed error of about 1e-10");
    // A small entry is reported, not a diagonal entry of 1e3.
    assert!(mismatch.analytic.abs() < 1e-3, "{mismatch:?}");
}

#[test]
fn atol_is_the_floor_of_the_entry_scale() {
    // An entry below about atol/2 passes even with the wrong sign: 4e-7 against −4e-7 is off by
    // 8e-7, within the allowed 1e-6 + 1e-6·4e-7. (f is linear, so d is 4e-7 up to rounding.)
    let f = |x: &[f64]| 4e-7 * x[0];
    assert_eq!(
        check_gradient(f, &[-4e-7], &[0.0], entry(1e-6, 1e-6)),
        Ok(())
    );
    // 6e-7 against −6e-7 is off by 1.2e-6, above the allowed 1e-6 + 6e-13.
    let g = |x: &[f64]| 6e-7 * x[0];
    assert!(check_gradient(g, &[-6e-7], &[0.0], entry(1e-6, 1e-6)).is_err());
}

#[test]
fn entry_scale_rejects_a_coupling_term_with_the_wrong_sign() {
    let mismatch = check_jacobian(coupled, &wrong_sign_jacobian(), &X, entry(1e-6, 1e-6))
        .expect_err("J[0][1] with the wrong sign passed");
    assert_eq!((mismatch.row, mismatch.col), (0, 1), "{mismatch:?}");
    assert_eq!(mismatch.analytic, -1.2e-4);
    // The error is 2.4e-4 (FS-017) up to the rounding of the finite difference: F0 ≈ 500 is
    // rounded by at most half an ulp, 2.8e-14, at each of the two points, and the step is 2e-6,
    // so by at most 2.8e-8. 1e-7 leaves room for that.
    assert!((mismatch.error - 2.4e-4).abs() <= 1e-7, "{mismatch:?}");
}

#[test]
fn global_scale_passes_the_coupling_term_with_the_wrong_sign() {
    // Criterion 1: the default options judge J[0][1] against the largest entry, 1e3. The error
    // 2.4e-4 is below the allowed 1e-6·1e3 = 1.0e-3 (computed by the orchestrator), so the
    // wrong sign passes. This is the gap that FdScale::Entry closes.
    assert_eq!(
        check_jacobian(coupled, &wrong_sign_jacobian(), &X, FdOptions::default()),
        Ok(())
    );
}

#[test]
fn entry_scale_reports_the_largest_error_over_allowed() {
    // Criterion 3: J[0][0] = 1000.002 is off by 2e-3 against an allowed 1e-6 + 1e-6·1000.002,
    // about 1e-3: a ratio of about 2. J[0][1] = −1.2e-4 is off by 2.4e-4 against about 1e-6: a
    // ratio of about 240. The largest error is at (0, 0), the largest ratio at (0, 1).
    let mut wrong = wrong_sign_jacobian();
    wrong[(0, 0)] = 1000.002;
    let options = entry(1e-6, 1e-6);
    let mismatch =
        check_jacobian(coupled, &wrong, &X, options).expect_err("two wrong entries passed");
    assert_eq!((mismatch.row, mismatch.col), (0, 1), "{mismatch:?}");

    // `allowed` is atol + rtol·max(|a|, |d|) of the reported entry, up to the rounding of one
    // product and one sum (2.2e-16 relative; 1e-15 leaves room for another order or an FMA).
    let size = mismatch
        .analytic
        .abs()
        .max(mismatch.finite_difference.abs());
    let expected = options.atol + options.rtol * size;
    assert!(
        (mismatch.allowed - expected).abs() <= 1e-15 * expected,
        "{mismatch:?} against allowed {expected:e}"
    );
    // That is 1e-6 + 1e-6·1.2e-4 = 1.00012e-6, up to rtol times the rounding of the finite
    // difference (at most 2.8e-8, as above): 2.8e-14. The allowed error of (0, 0), or the
    // global one, would be about 1e-3.
    assert!(
        (mismatch.allowed - 1.00012e-6).abs() <= 1e-13,
        "{mismatch:?}"
    );

    // The default options allow 1e-6·1000.002, about 1e-3, at every entry: only (0, 0) fails.
    let global = check_jacobian(coupled, &wrong, &X, FdOptions::default())
        .expect_err("J[0][0] = 1000.002 passed the default options");
    assert_eq!((global.row, global.col), (0, 0), "{global:?}");
}

// ---------------------------------------------------------------------------------------------
// A wrong small component of a gradient (criterion 2)

/// Criterion 2's point.
const ONES: [f64; 2] = [1.0, 1.0];

/// Criterion 2's f(x) = 1e3·x0² + 1e-4·x1, with the gradient (2e3·x0, 1e-4).
fn steep_and_flat(x: &[f64]) -> f64 {
    1e3 * x[0] * x[0] + 1e-4 * x[1]
}

#[test]
fn entry_scale_accepts_the_analytic_gradient() {
    assert_eq!(
        check_gradient(steep_and_flat, &[2000.0, 1e-4], &ONES, entry(1e-6, 1e-6)),
        Ok(())
    );
}

#[test]
fn entry_scale_rejects_a_negated_small_component() {
    let mismatch = check_gradient(steep_and_flat, &[2000.0, -1e-4], &ONES, entry(1e-6, 1e-6))
        .expect_err("the negated second component passed");
    assert_eq!((mismatch.row, mismatch.col), (0, 1), "{mismatch:?}");
    assert_eq!(mismatch.analytic, -1e-4);
}

#[test]
fn global_scale_passes_the_negated_small_component() {
    // Criterion 2: the default options allow 1e-6·2000 = 2e-3 at every component (computed by
    // the orchestrator), so the error 2e-4 of the negated component passes, and so does the
    // analytic gradient.
    assert_eq!(
        check_gradient(
            steep_and_flat,
            &[2000.0, -1e-4],
            &ONES,
            FdOptions::default()
        ),
        Ok(())
    );
    assert_eq!(
        check_gradient(steep_and_flat, &[2000.0, 1e-4], &ONES, FdOptions::default()),
        Ok(())
    );
}

// ---------------------------------------------------------------------------------------------
// Zero and non-finite entries (criterion 4)

#[test]
fn a_zero_entry_with_a_zero_finite_difference_passes_with_atol_0() {
    // F(x) = (x0², x1): F0 does not change with x1, nor F1 with x0, so the finite differences of
    // the zero entries (0, 1) and (1, 0) are exactly 0. They pass, 0 <= 0 + rtol·0, where a
    // strict comparison would fail them. ∂(x0²)/∂x0 = 1 at x0 = 0.5.
    let f = |x: &[f64]| vec![x[0] * x[0], x[1]];
    let jacobian = DMatrix::from_row_slice(2, 2, &[1.0, 0.0, 0.0, 1.0]);
    assert_eq!(
        check_jacobian(f, &jacobian, &[0.5, 0.25], entry(1e-6, 0.0)),
        Ok(())
    );
}

#[test]
fn a_non_finite_analytic_entry_fails_with_a_finite_allowed_error() {
    // The scale leaves the non-finite value out, so the allowed error is 1e-6 + 1e-6·|d|, where
    // d is the finite difference of the entry 1e-4·cos 0.5. d is rounded by at most about 1.1e-7
    // (F2 ≈ 1200: half an ulp, 1.1e-13, at each point, over the step 2e-6), which moves the
    // allowed error by 1.1e-13; 1e-12 leaves room for that. A scale of 0 would be off by 8.8e-11.
    let allowed = 1e-6 + 1e-6 * (1e-4 * X[0].cos());
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut wrong = coupled_jacobian(&X);
        wrong[(2, 0)] = bad;
        let mismatch = check_jacobian(coupled, &wrong, &X, entry(1e-6, 1e-6))
            .expect_err(&format!("{bad} passed"));
        assert_eq!((mismatch.row, mismatch.col), (2, 0), "{bad}: {mismatch:?}");
        assert!(mismatch.allowed.is_finite(), "{bad}: {mismatch:?}");
        assert!(
            (mismatch.allowed - allowed).abs() <= 1e-12,
            "{bad}: {mismatch:?} against allowed {allowed:e}"
        );
    }
}

#[test]
fn an_entry_without_a_finite_value_has_the_scale_0() {
    // f is NaN everywhere, so d is NaN; with an infinite analytic value neither is finite, the
    // scale is 0 and the allowed error is atol.
    let mismatch = check_gradient(
        |_: &[f64]| f64::NAN,
        &[f64::INFINITY],
        &[1.0],
        entry(1e-6, 1e-6),
    )
    .expect_err("a NaN finite difference passed");
    assert_eq!(mismatch.col, 0);
    assert_eq!(mismatch.allowed, 1e-6);
}

// ---------------------------------------------------------------------------------------------
// The scale and the report in detail

/// f(x) = x0 + x1 + x2. At x = 0 every central difference is exactly 1: (h − (−h))/(h − (−h)).
fn sum3(x: &[f64]) -> f64 {
    x[0] + x[1] + x[2]
}

const ZERO3: [f64; 3] = [0.0; 3];

#[test]
fn the_entry_scale_is_the_larger_of_the_analytic_and_finite_difference_values() {
    // rtol 0.5 and atol 0. a = 1.9 is off by 0.9 against 0.5·max(1.9, 1) = 0.95, and a = 0.6 is
    // off by 0.4 against 0.5·max(0.6, 1) = 0.5: both pass. A scale of |d| alone would allow only
    // 0.5 at the first, a scale of |a| alone only 0.3 at the second.
    let half = entry(0.5, 0.0);
    assert_eq!(check_gradient(sum3, &[1.9, 0.6, 1.0], &ZERO3, half), Ok(()));

    // A failing entry reports its own allowed error from the same scale: 0.5·2.5 = 1.25 where |a|
    // is the larger, 0.5·1 = 0.5 where |d| is.
    let mismatch =
        check_gradient(sum3, &[2.5, 1.0, 1.0], &ZERO3, half).expect_err("an error of 1.5 passed");
    assert_eq!((mismatch.col, mismatch.allowed), (0, 1.25), "{mismatch:?}");
    let mismatch =
        check_gradient(sum3, &[1.0, 0.4, 1.0], &ZERO3, half).expect_err("an error of 0.6 passed");
    assert_eq!((mismatch.col, mismatch.allowed), (1, 0.5), "{mismatch:?}");
}

/// f(x) = −(x0 + x1 + x2). At x = 0 every central difference is exactly −1.
fn minus_sum3(x: &[f64]) -> f64 {
    -(x[0] + x[1] + x[2])
}

#[test]
fn the_entry_scale_takes_the_magnitudes_of_negative_values() {
    // The test above with every value negated. The scale is max(|a|, |d|): max(a, d) would be
    // −1 for every entry here, and a largest value that started from 0 without taking |·| would
    // stay 0.
    let half = entry(0.5, 0.0);
    assert_eq!(
        check_gradient(minus_sum3, &[-1.9, -0.6, -1.0], &ZERO3, half),
        Ok(())
    );
    let mismatch = check_gradient(minus_sum3, &[-2.5, -1.0, -1.0], &ZERO3, half)
        .expect_err("an error of 1.5 passed");
    assert_eq!((mismatch.col, mismatch.allowed), (0, 1.25), "{mismatch:?}");
    let mismatch = check_gradient(minus_sum3, &[-1.0, -0.4, -1.0], &ZERO3, half)
        .expect_err("an error of 0.6 passed");
    assert_eq!((mismatch.col, mismatch.allowed), (1, 0.5), "{mismatch:?}");
}

#[test]
fn an_error_equal_to_the_allowed_error_passes() {
    // a = 2 against d = 1 with rtol 0.5: the error 1 equals the allowed 0.5·max(2, 1) = 1.
    assert_eq!(
        check_gradient(sum3, &[2.0, 1.0, 1.0], &ZERO3, entry(0.5, 0.0)),
        Ok(())
    );
}

#[test]
fn a_nan_error_ranks_above_every_finite_ratio() {
    // The finite entry 5 against d = 1 has the ratio 4/(1e-6 + 5e-6), about 6.7e5.
    let options = entry(1e-6, 1e-6);
    // NaN first: the later entry with a finite ratio must not take its place.
    let mismatch = check_gradient(sum3, &[f64::NAN, 1.0, 5.0], &ZERO3, options)
        .expect_err("a NaN component passed");
    assert_eq!(mismatch.col, 0, "{mismatch:?}");
    // NaN last: it takes the place of the earlier entry.
    let mismatch = check_gradient(sum3, &[5.0, 1.0, f64::NAN], &ZERO3, options)
        .expect_err("a NaN component passed");
    assert_eq!(mismatch.col, 2, "{mismatch:?}");
}

#[test]
fn of_equal_ratios_the_first_entry_in_row_major_order_is_reported() {
    // F = (x0 + x1, x0 + x1) at 0: every finite difference is exactly 1. The entries (0, 1) and
    // (1, 0) are both 1.5, with the same error 0.5 and the same allowed 0.1·1.5, so the same
    // ratio. Row-major order reaches (0, 1) first; column-major order would report (1, 0).
    let f = |x: &[f64]| vec![x[0] + x[1], x[0] + x[1]];
    let jacobian = DMatrix::from_row_slice(2, 2, &[1.0, 1.5, 1.5, 1.0]);
    let mismatch = check_jacobian(f, &jacobian, &[0.0, 0.0], entry(0.1, 0.0))
        .expect_err("two wrong entries passed");
    assert_eq!((mismatch.row, mismatch.col), (0, 1), "{mismatch:?}");
}

#[test]
fn with_no_tolerance_entry_reports_the_first_failing_entry() {
    // rtol 0 and atol 0 allow no error at all. Under Entry an allowed error of 0 ranks as
    // infinite, so of the failing components 1.5 and 3 the first is reported; under Global,
    // FS-005's rule, the one with the larger error.
    let gradient = [1.5, 3.0, 1.0];
    let exact = |scale| FdOptions {
        rtol: 0.0,
        atol: 0.0,
        scale,
        ..FdOptions::default()
    };
    let mismatch = check_gradient(sum3, &gradient, &ZERO3, exact(FdScale::Entry))
        .expect_err("two wrong components passed");
    assert_eq!((mismatch.col, mismatch.allowed), (0, 0.0), "{mismatch:?}");
    let mismatch = check_gradient(sum3, &gradient, &ZERO3, exact(FdScale::Global))
        .expect_err("two wrong components passed");
    assert_eq!(mismatch.col, 1, "{mismatch:?}");
}

#[test]
fn no_variables_pass_under_entry() {
    assert_eq!(
        check_gradient(|_: &[f64]| 1.0, &[], &[], entry(1e-6, 0.0)),
        Ok(())
    );
    assert_eq!(
        check_jacobian(
            |_: &[f64]| vec![1.0, 2.0],
            &DMatrix::zeros(2, 0),
            &[],
            entry(1e-6, 0.0)
        ),
        Ok(())
    );
}
