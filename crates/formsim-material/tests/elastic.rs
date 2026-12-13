//! Acceptance tests of `Elastic` (FS-104, criterion 4; material.md, "Elasticity").
//!
//! E = 207 000 MPa and ν = 0.28 give E/(1 − ν²) = 224 609.375 MPa and G = 80 859.375 MPa, both
//! binary fractions, so the expected values below are exact; the tolerance of 1e-15 relative
//! leaves room for the few roundings of any order of evaluation.

use formsim_core::math::Strain2;
use formsim_material::{Elastic, MaterialError};

const E: f64 = 207_000.0;
const NU: f64 = 0.28;

fn steel() -> Elastic {
    Elastic::new(E, NU).expect("E 207000 MPa and ν 0.28 are valid")
}

fn assert_rel(actual: f64, expected: f64, rtol: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= rtol * expected.abs(),
        "{what}: {actual:e}, expected {expected:e} within {rtol:e} relative"
    );
}

/// Verifies R-MAT-01.
#[test]
#[ignore = "FS-104"]
fn the_constants_and_the_shear_modulus() {
    let elastic = steel();
    assert_eq!(elastic.youngs_modulus(), E);
    assert_eq!(elastic.poisson_ratio(), NU);
    assert_rel(elastic.shear_modulus(), 80_859.375, 1e-15, "G");
}

/// The shear entry of C is G, because Δγ12 is the engineering shear strain: 2G is the error of
/// treating it as the tensor component.
#[test]
#[ignore = "FS-104"]
fn an_engineering_shear_strain_gives_g_times_gamma() {
    let ds = steel().stress_increment(&Strain2 {
        e11: 0.0,
        e22: 0.0,
        g12: 1e-3,
    });
    assert_eq!(ds.s11, 0.0, "Δσ11");
    assert_eq!(ds.s22, 0.0, "Δσ22");
    assert_rel(ds.s12, 80.859_375, 1e-15, "Δσ12 = G·1e-3");
}

/// C·(1e-3, 0, 0) = (1, ν, 0)·E·1e-3/(1 − ν²) = (224.609375, 62.890625, 0) MPa: plane stress,
/// not the 3-D stiffness λ + 2μ (264.63 MPa), and ν in the right place. The same with the
/// strain in direction 2.
#[test]
#[ignore = "FS-104"]
fn the_plane_stress_stiffness() {
    let ds = steel().stress_increment(&Strain2 {
        e11: 1e-3,
        e22: 0.0,
        g12: 0.0,
    });
    assert_rel(ds.s11, 224.609_375, 1e-15, "Δσ11 from Δε11");
    assert_rel(ds.s22, 62.890_625, 1e-15, "Δσ22 from Δε11");
    assert_eq!(ds.s12, 0.0, "Δσ12 from Δε11");

    let ds = steel().stress_increment(&Strain2 {
        e11: 0.0,
        e22: 1e-3,
        g12: 0.0,
    });
    assert_rel(ds.s11, 62.890_625, 1e-15, "Δσ11 from Δε22");
    assert_rel(ds.s22, 224.609_375, 1e-15, "Δσ22 from Δε22");
    assert_eq!(ds.s12, 0.0, "Δσ12 from Δε22");
}

#[test]
#[ignore = "FS-104"]
fn invalid_constants_are_rejected_with_the_values_given() {
    let invalid = [
        (0.0, NU),
        (-1.0, NU),
        (E, -0.01),
        (E, 0.5),
        (f64::INFINITY, NU),
        (f64::NEG_INFINITY, NU),
        (E, f64::INFINITY),
    ];
    for (e, nu) in invalid {
        assert_eq!(
            Elastic::new(e, nu),
            Err(MaterialError::InvalidElastic { e, nu }),
            "E = {e}, ν = {nu}"
        );
    }
    // NaN is unequal to itself, so the values are compared bit for bit.
    for (e, nu) in [(f64::NAN, NU), (E, f64::NAN)] {
        match Elastic::new(e, nu) {
            Err(MaterialError::InvalidElastic {
                e: got_e,
                nu: got_nu,
            }) => {
                assert_eq!(got_e.to_bits(), e.to_bits(), "E as given");
                assert_eq!(got_nu.to_bits(), nu.to_bits(), "ν as given");
            }
            other => panic!("E = {e}, ν = {nu}: expected InvalidElastic, got {other:?}"),
        }
    }
}

/// The edges of the valid range: ν = 0, ν just below 0.5, and a small positive E.
#[test]
#[ignore = "FS-104"]
fn constants_at_the_edges_are_accepted() {
    for (e, nu) in [(E, 0.0), (E, 0.499_999), (1e-6, NU)] {
        let elastic = Elastic::new(e, nu)
            .unwrap_or_else(|error| panic!("E = {e}, ν = {nu} is valid, got {error}"));
        assert_eq!(elastic.youngs_modulus(), e);
        assert_eq!(elastic.poisson_ratio(), nu);
    }
}
