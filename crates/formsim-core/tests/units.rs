//! Acceptance tests of `formsim_core::units` (FS-005, criterion 6; ADR-0005).

use formsim_core::units::{
    GRAMS_PER_TONNE, MM_PER_M, N_MM_PER_J, density_kg_m3_to_t_mm3, m_to_mm, tonne_to_gram,
};

/// Criterion 6 allows 1e-15 relative: a few units in the last place, so a conversion factor
/// off by any power of ten, or applied the wrong way round, fails.
const RTOL: f64 = 1e-15;

fn assert_rel(actual: f64, expected: f64, what: &str) {
    let error = (actual - expected).abs();
    assert!(
        error <= RTOL * expected.abs(),
        "{what}: got {actual:e}, expected {expected:e} (relative error {:e})",
        error / expected.abs()
    );
}

#[test]
fn constants_follow_adr_0005() {
    // 1 m = 1000 mm; 1 J = 1 N·m = 1000 N·mm; 1 t = 10⁶ g.
    assert_eq!(MM_PER_M, 1000.0);
    assert_eq!(N_MM_PER_J, 1000.0);
    assert_eq!(GRAMS_PER_TONNE, 1.0e6);
}

#[test]
fn one_metre_is_1000_mm() {
    assert_rel(m_to_mm(1.0), 1000.0, "m_to_mm(1.0)");
    assert_rel(m_to_mm(-0.25), -250.0, "m_to_mm(-0.25)");
}

#[test]
fn steel_density_in_tonne_per_mm3() {
    // ADR-0005: steel is 7.85e-9 t/mm³.
    assert_rel(
        density_kg_m3_to_t_mm3(7850.0),
        7.85e-9,
        "density_kg_m3_to_t_mm3(7850.0)",
    );
    // 1 kg/m³ = 1e-3 t / 1e9 mm³ = 1e-12 t/mm³.
    assert_rel(
        density_kg_m3_to_t_mm3(1.0),
        1.0e-12,
        "density_kg_m3_to_t_mm3(1.0)",
    );
}

#[test]
fn tonnes_to_grams() {
    assert_rel(tonne_to_gram(2.5e-6), 2.5, "tonne_to_gram(2.5e-6)");
    assert_rel(tonne_to_gram(1.0), 1.0e6, "tonne_to_gram(1.0)");
}

#[test]
fn zero_converts_to_zero() {
    assert_eq!(m_to_mm(0.0), 0.0);
    assert_eq!(density_kg_m3_to_t_mm3(0.0), 0.0);
    assert_eq!(tonne_to_gram(0.0), 0.0);
}
