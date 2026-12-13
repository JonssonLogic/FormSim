//! Acceptance tests of `formsim_core::math` (FS-005, criteria 1 to 4; ADR-0005).
//!
//! Voigt order (11, 22, 12): a stress carries the tensor shear σ12, a strain the engineering
//! shear γ12 = 2·ε12. A rotation by θ gives the components in the frame whose axis 1 lies at
//! +θ, counterclockwise about the shell normal.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use formsim_core::math::{Mat2, Strain2, Stress2};
use formsim_core::testing::SplitMix64;

/// Criteria 1 and 3: 1e-15 absolute for results of order 1, a few units in the last place.
const ATOL_EXACT: f64 = 1e-15;

/// Criterion 1 for the round trip, and the tolerance of this file's other comparisons of
/// computed states: 1e-14 relative to the largest component of the input state. Each formula
/// rounds a handful of times (about 1e-16 each), while a sign or factor error changes a result
/// by the order of the state itself.
const RTOL: f64 = 1e-14;

fn stress(s11: f64, s22: f64, s12: f64) -> Stress2 {
    Stress2 { s11, s22, s12 }
}

fn strain(e11: f64, e22: f64, g12: f64) -> Strain2 {
    Strain2 { e11, e22, g12 }
}

fn stress_parts(s: Stress2) -> [f64; 3] {
    [s.s11, s.s22, s.s12]
}

fn strain_parts(e: Strain2) -> [f64; 3] {
    [e.e11, e.e22, e.g12]
}

fn largest(parts: [f64; 3]) -> f64 {
    parts.iter().fold(0.0_f64, |m, p| m.max(p.abs()))
}

/// Asserts |actual_i − expected_i| <= tolerance for every component.
fn assert_close(actual: [f64; 3], expected: [f64; 3], tolerance: f64, what: &str) {
    for i in 0..3 {
        assert!(
            (actual[i] - expected[i]).abs() <= tolerance,
            "{what}: component {i}: got {actual:?}, expected {expected:?}, tolerance {tolerance:e}"
        );
    }
}

/// Components of the tensor `t` in the frame whose axis 1 lies at `theta` counterclockwise:
/// Rᵀ·t·R, where the columns of R are the new axes (cos θ, sin θ) and (−sin θ, cos θ).
fn rotate_tensor(t: &Mat2, theta: f64) -> Mat2 {
    let (s, c) = theta.sin_cos();
    let r = Mat2::new(c, -s, s, c);
    r.transpose() * t * r
}

fn random_stress(rng: &mut SplitMix64) -> Stress2 {
    stress(
        rng.uniform(-500.0, 500.0),
        rng.uniform(-500.0, 500.0),
        rng.uniform(-300.0, 300.0),
    )
}

fn random_strain(rng: &mut SplitMix64) -> Strain2 {
    strain(
        rng.uniform(-0.5, 0.5),
        rng.uniform(-0.5, 0.5),
        rng.uniform(-0.6, 0.6),
    )
}

fn random_angle(rng: &mut SplitMix64) -> f64 {
    rng.uniform(-2.0 * PI, 2.0 * PI)
}

// ---------------------------------------------------------------------------------------------
// Rotation (criterion 1)

#[test]
fn stress_rotated_by_45_degrees() {
    // ADR-0005, computed by the orchestrator. Uniaxial stress seen at +45° has s12 = −0.5.
    assert_close(
        stress_parts(stress(1.0, 0.0, 0.0).rotated(FRAC_PI_4)),
        [0.5, 0.5, -0.5],
        ATOL_EXACT,
        "Stress2 (1, 0, 0) at 45°",
    );
    assert_close(
        stress_parts(stress(0.0, 0.0, 1.0).rotated(FRAC_PI_4)),
        [1.0, -1.0, 0.0],
        ATOL_EXACT,
        "Stress2 (0, 0, 1) at 45°",
    );
}

#[test]
fn strain_rotated_by_45_degrees() {
    // ADR-0005, computed by the orchestrator: the strain rotates with γ12/2, so its γ12 is
    // twice the stress's s12 for the same tensor.
    assert_close(
        strain_parts(strain(1.0, 0.0, 0.0).rotated(FRAC_PI_4)),
        [0.5, 0.5, -1.0],
        ATOL_EXACT,
        "Strain2 (1, 0, 0) at 45°",
    );
    assert_close(
        strain_parts(strain(0.0, 0.0, 1.0).rotated(FRAC_PI_4)),
        [0.5, -0.5, 0.0],
        ATOL_EXACT,
        "Strain2 (0, 0, 1) at 45°",
    );
}

#[test]
fn rotating_by_90_degrees_swaps_the_axes() {
    // The new axis 1 is the old axis 2 and the new axis 2 is minus the old axis 1, so
    // (a, b, x) becomes (b, a, −x).
    let s = stress(3.0, -2.0, 1.5);
    assert_close(
        stress_parts(s.rotated(FRAC_PI_2)),
        [-2.0, 3.0, -1.5],
        RTOL * 3.0,
        "Stress2 at 90°",
    );
    let e = strain(0.3, -0.2, 0.15);
    assert_close(
        strain_parts(e.rotated(FRAC_PI_2)),
        [-0.2, 0.3, -0.15],
        RTOL * 0.3,
        "Strain2 at 90°",
    );
}

#[test]
fn rotating_by_zero_changes_nothing() {
    let s = stress(3.0, -2.0, 1.5);
    assert_close(
        stress_parts(s.rotated(0.0)),
        stress_parts(s),
        RTOL * 3.0,
        "Stress2",
    );
    let e = strain(0.3, -0.2, 0.15);
    assert_close(
        strain_parts(e.rotated(0.0)),
        strain_parts(e),
        RTOL * 0.3,
        "Strain2",
    );
}

#[test]
fn rotating_by_theta_then_minus_theta_returns_the_input() {
    let mut rng = SplitMix64::new(1);
    for i in 0..100 {
        let s = random_stress(&mut rng);
        let e = random_strain(&mut rng);
        let theta = random_angle(&mut rng);
        assert_close(
            stress_parts(s.rotated(theta).rotated(-theta)),
            stress_parts(s),
            RTOL * largest(stress_parts(s)),
            &format!("Stress2 case {i}, θ = {theta}"),
        );
        assert_close(
            strain_parts(e.rotated(theta).rotated(-theta)),
            strain_parts(e),
            RTOL * largest(strain_parts(e)),
            &format!("Strain2 case {i}, θ = {theta}"),
        );
    }
}

#[test]
fn rotation_agrees_with_the_tensor_transformation() {
    let mut rng = SplitMix64::new(1);
    for i in 0..100 {
        let s = random_stress(&mut rng);
        let e = random_strain(&mut rng);
        let theta = random_angle(&mut rng);
        assert_close(
            stress_parts(s.rotated(theta)),
            stress_parts(Stress2::from_tensor(&rotate_tensor(&s.to_tensor(), theta))),
            RTOL * largest(stress_parts(s)),
            &format!("Stress2 case {i}, θ = {theta}"),
        );
        assert_close(
            strain_parts(e.rotated(theta)),
            strain_parts(Strain2::from_tensor(&rotate_tensor(&e.to_tensor(), theta))),
            RTOL * largest(strain_parts(e)),
            &format!("Strain2 case {i}, θ = {theta}"),
        );
    }
}

#[test]
fn work_does_not_depend_on_the_frame() {
    // σ·ε with engineering shear is the double contraction σ:ε, an invariant. A strain that
    // rotated with γ12 instead of γ12/2 would break it.
    let mut rng = SplitMix64::new(1);
    for i in 0..100 {
        let s = random_stress(&mut rng);
        let e = random_strain(&mut rng);
        let theta = random_angle(&mut rng);
        let scale = largest(stress_parts(s)) * largest(strain_parts(e));
        let difference = (s.rotated(theta).work(&e.rotated(theta)) - s.work(&e)).abs();
        assert!(difference <= RTOL * scale, "case {i}: {difference:e}");
    }
}

// ---------------------------------------------------------------------------------------------
// Tensor conversion (criterion 2)

#[test]
fn strain_tensor_shear_is_half_the_engineering_shear() {
    let t = Mat2::new(0.01, 0.3, 0.3, -0.02);
    let e = Strain2::from_tensor(&t);
    assert_eq!(e, strain(0.01, -0.02, 0.6));
    let back = e.to_tensor();
    assert_eq!(back[(0, 1)], 0.3);
    assert_eq!(back[(1, 0)], 0.3);
}

#[test]
fn stress_keeps_the_tensor_shear() {
    let t = Mat2::new(100.0, 0.3, 0.3, -50.0);
    let s = Stress2::from_tensor(&t);
    assert_eq!(s, stress(100.0, -50.0, 0.3));
    let back = s.to_tensor();
    assert_eq!(back[(0, 1)], 0.3);
    assert_eq!(back[(1, 0)], 0.3);
}

#[test]
fn from_tensor_uses_the_mean_of_the_off_diagonal_entries() {
    // t[(0, 1)] = 0.25 and t[(1, 0)] = 0.75: the mean is 0.5, twice the mean 1.0.
    let t = Mat2::new(1.0, 0.25, 0.75, 2.0);
    assert_eq!(Stress2::from_tensor(&t), stress(1.0, 2.0, 0.5));
    assert_eq!(Strain2::from_tensor(&t), strain(1.0, 2.0, 1.0));
}

#[test]
fn tensor_round_trips_are_exact() {
    let mut rng = SplitMix64::new(1);
    for i in 0..100 {
        let (a, b, x) = (
            rng.uniform(-1.0, 1.0),
            rng.uniform(-1.0, 1.0),
            rng.uniform(-1.0, 1.0),
        );
        let t = Mat2::new(a, x, x, b);
        assert_eq!(Stress2::from_tensor(&t).to_tensor(), t, "Stress2 case {i}");
        assert_eq!(Strain2::from_tensor(&t).to_tensor(), t, "Strain2 case {i}");
        let s = stress(a, b, x);
        assert_eq!(Stress2::from_tensor(&s.to_tensor()), s, "Stress2 case {i}");
        let e = strain(a, b, x);
        assert_eq!(Strain2::from_tensor(&e.to_tensor()), e, "Strain2 case {i}");
    }
}

// ---------------------------------------------------------------------------------------------
// Principal values (criterion 3)

#[test]
fn principal_values_of_pure_shear() {
    // ε12 = γ12/2 = 0.1 for the strain; σ12 = 0.2 for the stress.
    let (major, minor) = strain(0.0, 0.0, 0.2).principal();
    assert!((major - 0.1).abs() <= ATOL_EXACT, "Strain2: {major}");
    assert!((minor + 0.1).abs() <= ATOL_EXACT, "Strain2: {minor}");
    let (major, minor) = stress(0.0, 0.0, 0.2).principal();
    assert!((major - 0.2).abs() <= ATOL_EXACT, "Stress2: {major}");
    assert!((minor + 0.2).abs() <= ATOL_EXACT, "Stress2: {minor}");
}

#[test]
fn principal_values_are_ordered_by_value_not_by_component() {
    let cases = [
        (
            stress(-3.0, 2.0, 0.0).principal(),
            (2.0, -3.0),
            "Stress2 (-3, 2, 0)",
        ),
        (
            strain(-0.375, 0.25, 0.0).principal(),
            (0.25, -0.375),
            "Strain2 (-0.375, 0.25, 0)",
        ),
        (
            stress(1.0, 1.0, 0.0).principal(),
            (1.0, 1.0),
            "Stress2 (1, 1, 0)",
        ),
        (
            strain(0.0, 0.0, 0.0).principal(),
            (0.0, 0.0),
            "Strain2 (0, 0, 0)",
        ),
    ];
    for ((major, minor), (expected_major, expected_minor), what) in cases {
        assert!(
            (major - expected_major).abs() <= ATOL_EXACT
                && (minor - expected_minor).abs() <= ATOL_EXACT,
            "{what}: got ({major}, {minor})"
        );
    }
}

/// The eigenvalues of `t`, largest first, from nalgebra's symmetric eigensolver.
fn eigenvalues(t: &Mat2) -> (f64, f64) {
    let values = t.symmetric_eigenvalues();
    (values.max(), values.min())
}

#[test]
fn principal_values_are_the_eigenvalues_and_major_is_never_below_minor() {
    let mut rng = SplitMix64::new(1);
    for i in 0..100 {
        let mut s = random_stress(&mut rng);
        let mut e = random_strain(&mut rng);
        // Every other case has the smaller normal component first.
        if (i % 2 == 0) == (s.s11 > s.s22) {
            (s.s11, s.s22) = (s.s22, s.s11);
        }
        if (i % 2 == 0) == (e.e11 > e.e22) {
            (e.e11, e.e22) = (e.e22, e.e11);
        }

        let (major, minor) = s.principal();
        assert!(major >= minor, "Stress2 case {i}: {major} < {minor}");
        let (eig_major, eig_minor) = eigenvalues(&s.to_tensor());
        let tolerance = RTOL * largest(stress_parts(s));
        assert!(
            (major - eig_major).abs() <= tolerance && (minor - eig_minor).abs() <= tolerance,
            "Stress2 case {i}: ({major}, {minor}) against ({eig_major}, {eig_minor})"
        );

        let (major, minor) = e.principal();
        assert!(major >= minor, "Strain2 case {i}: {major} < {minor}");
        let (eig_major, eig_minor) = eigenvalues(&e.to_tensor());
        let tolerance = RTOL * largest(strain_parts(e));
        assert!(
            (major - eig_major).abs() <= tolerance && (minor - eig_minor).abs() <= tolerance,
            "Strain2 case {i}: ({major}, {minor}) against ({eig_major}, {eig_minor})"
        );
    }
}

// ---------------------------------------------------------------------------------------------
// Von Mises and work (criterion 4)

/// Criterion 4: 1e-14 relative.
fn assert_rel(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= RTOL * expected.abs(),
        "{what}: got {actual}, expected {expected}"
    );
}

#[test]
fn von_mises_of_uniaxial_shear_and_equibiaxial_stress() {
    for sigma in [250.0, 1.0, 1e-3] {
        assert_rel(stress(sigma, 0.0, 0.0).von_mises(), sigma, "uniaxial");
        assert_rel(
            stress(0.0, sigma, 0.0).von_mises(),
            sigma,
            "uniaxial along 2",
        );
        assert_rel(
            stress(-sigma, 0.0, 0.0).von_mises(),
            sigma,
            "uniaxial compression",
        );
        assert_rel(
            stress(0.0, 0.0, sigma).von_mises(),
            3.0_f64.sqrt() * sigma,
            "shear",
        );
        assert_rel(stress(sigma, sigma, 0.0).von_mises(), sigma, "equibiaxial");
    }
    assert_eq!(stress(0.0, 0.0, 0.0).von_mises(), 0.0);
}

#[test]
fn von_mises_is_the_same_in_every_frame() {
    let mut rng = SplitMix64::new(1);
    for i in 0..100 {
        let s = random_stress(&mut rng);
        let theta = random_angle(&mut rng);
        let (major, minor) = s.principal();
        let from_principal = (major * major - major * minor + minor * minor).sqrt();
        assert_rel(
            s.von_mises(),
            from_principal,
            &format!("case {i}, principal"),
        );
        assert_rel(
            s.rotated(theta).von_mises(),
            s.von_mises(),
            &format!("case {i}, θ = {theta}"),
        );
    }
}

#[test]
fn work_pairs_stress_with_engineering_strain() {
    // 1·4 + 2·5 + 3·6 = 32, exactly.
    assert_eq!(stress(1.0, 2.0, 3.0).work(&strain(4.0, 5.0, 6.0)), 32.0);
}
