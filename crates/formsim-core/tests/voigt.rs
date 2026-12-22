//! Acceptance tests of the Voigt vectors of `formsim_core::math` (FS-017, criteria 8 and 9;
//! ADR-0005).
//!
//! Voigt order (11, 22, 12): a stress vector carries the tensor shear σ12 and a strain vector
//! the engineering shear γ12 = 2·ε12, as the two types store them, so that the dot product of
//! the two vectors is the work per unit volume.

use formsim_core::math::{Strain2, Stress2, Vec3};
use formsim_core::testing::SplitMix64;

fn stress_bits(s: Stress2) -> [u64; 3] {
    [s.s11, s.s22, s.s12].map(f64::to_bits)
}

fn strain_bits(e: Strain2) -> [u64; 3] {
    [e.e11, e.e22, e.g12].map(f64::to_bits)
}

fn vector_bits(v: Vec3) -> [u64; 3] {
    [v[0], v[1], v[2]].map(f64::to_bits)
}

/// A random stress, as in FS-005's tests of `math`: normal components up to 500 MPa, shear up
/// to 300 MPa.
fn random_stress(rng: &mut SplitMix64) -> Stress2 {
    Stress2 {
        s11: rng.uniform(-500.0, 500.0),
        s22: rng.uniform(-500.0, 500.0),
        s12: rng.uniform(-300.0, 300.0),
    }
}

/// A random strain, as in FS-005's tests of `math`: normal components up to 0.5, γ12 up to 0.6.
fn random_strain(rng: &mut SplitMix64) -> Strain2 {
    Strain2 {
        e11: rng.uniform(-0.5, 0.5),
        e22: rng.uniform(-0.5, 0.5),
        g12: rng.uniform(-0.6, 0.6),
    }
}

// ---------------------------------------------------------------------------------------------
// The vectors (criterion 8)

#[test]
fn stress_to_voigt_is_s11_s22_s12() {
    let s = Stress2 {
        s11: 1.0,
        s22: 2.0,
        s12: 3.0,
    };
    assert_eq!(s.to_voigt(), Vec3::new(1.0, 2.0, 3.0));
}

#[test]
fn strain_to_voigt_keeps_the_engineering_shear() {
    // γ12 = 3 stays 3; halved to the tensor shear ε12 it would be 1.5.
    let e = Strain2 {
        e11: 1.0,
        e22: 2.0,
        g12: 3.0,
    };
    assert_eq!(e.to_voigt(), Vec3::new(1.0, 2.0, 3.0));
}

#[test]
fn from_voigt_reads_the_same_order_and_shear() {
    // The third component is σ12 or γ12 as it stands: read as the tensor shear ε12, it would
    // give a strain g12 = 6.
    let v = Vec3::new(1.0, 2.0, 3.0);
    assert_eq!(
        Stress2::from_voigt(&v),
        Stress2 {
            s11: 1.0,
            s22: 2.0,
            s12: 3.0
        }
    );
    assert_eq!(
        Strain2::from_voigt(&v),
        Strain2 {
            e11: 1.0,
            e22: 2.0,
            g12: 3.0
        }
    );
}

#[test]
fn round_trips_are_exact_bit_for_bit() {
    // Criterion 8: 100 random states of each type (seed 1).
    let mut rng = SplitMix64::new(1);
    for i in 0..100 {
        let s = random_stress(&mut rng);
        let e = random_strain(&mut rng);
        assert_eq!(
            stress_bits(Stress2::from_voigt(&s.to_voigt())),
            stress_bits(s),
            "Stress2 case {i}: {s:?}"
        );
        assert_eq!(
            strain_bits(Strain2::from_voigt(&e.to_voigt())),
            strain_bits(e),
            "Strain2 case {i}: {e:?}"
        );
    }
}

#[test]
fn round_trips_keep_every_bit_pattern() {
    // The conversions copy, so they keep −0.0, a subnormal, the largest finite value, an
    // infinity and a NaN's payload in every position. A pair that halved and doubled γ12 would
    // lose the smallest subnormal (half of it rounds to 0), and a pair that doubled and halved
    // it would turn f64::MAX into infinity.
    let edges = [
        -0.0,
        f64::from_bits(1),
        f64::MAX,
        f64::NEG_INFINITY,
        f64::from_bits(f64::NAN.to_bits() ^ 1),
    ];
    for edge in edges {
        for position in 0..3 {
            let mut parts = [1.0, 2.0, 3.0];
            parts[position] = edge;
            let [a, b, c] = parts;
            let what = format!("{edge:e} at position {position}");

            let s = Stress2 {
                s11: a,
                s22: b,
                s12: c,
            };
            assert_eq!(
                stress_bits(Stress2::from_voigt(&s.to_voigt())),
                stress_bits(s),
                "Stress2, {what}"
            );
            let e = Strain2 {
                e11: a,
                e22: b,
                g12: c,
            };
            assert_eq!(
                strain_bits(Strain2::from_voigt(&e.to_voigt())),
                strain_bits(e),
                "Strain2, {what}"
            );

            let v = Vec3::new(a, b, c);
            assert_eq!(
                vector_bits(Stress2::from_voigt(&v).to_voigt()),
                vector_bits(v),
                "Stress2 from a vector, {what}"
            );
            assert_eq!(
                vector_bits(Strain2::from_voigt(&v).to_voigt()),
                vector_bits(v),
                "Strain2 from a vector, {what}"
            );
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The work (criterion 9)

#[test]
fn the_dot_product_of_the_vectors_is_the_work() {
    // Stress2::work adds s11·e11 + s22·e22 + s12·g12; the dot product adds the same three
    // products, perhaps in another order. Two orders of summing three products differ by at most
    // about 6.7e-16 of Σ|products| (FS-017), so criterion 9 allows 1e-15 of it. A halved γ12
    // would be off by half the shear product, s12·g12/2, and the components in another order,
    // for example σ22 paired with ε11, by whole products.
    let mut rng = SplitMix64::new(1);
    for i in 0..100 {
        let s = random_stress(&mut rng);
        let e = random_strain(&mut rng);
        let size = (s.s11 * e.e11).abs() + (s.s22 * e.e22).abs() + (s.s12 * e.g12).abs();
        let difference = (s.work(&e) - s.to_voigt().dot(&e.to_voigt())).abs();
        assert!(
            difference <= 1e-15 * size,
            "case {i}: {difference:e} against Σ|products| {size:e}"
        );
    }
}
