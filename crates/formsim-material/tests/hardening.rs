//! Acceptance tests of `Hardening` (FS-104, criteria 5 and 6; material.md, "Hardening").

use formsim_material::{Hardening, HardeningTable, MaterialError, Swift, TableRule};

/// The table of material.md, "Reference values": illustrative, not a real material. Its
/// segments have the slopes 40/0.01 = 4000, 60/0.04 = 1500 and 80/0.15 = 1600/3 MPa.
const TABLE: [(f64, f64); 4] = [(0.0, 300.0), (0.01, 340.0), (0.05, 400.0), (0.2, 480.0)];
const SLOPES: [f64; 3] = [4000.0, 1500.0, 1600.0 / 3.0];

fn table() -> Hardening {
    Hardening::Table(HardeningTable::new(TABLE.to_vec()).expect("the reference table is valid"))
}

/// Interpolated values carry a few roundings; a wrong segment is off by far more than 1e-13.
fn assert_rel(actual: f64, expected: f64, rtol: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= rtol * expected.abs(),
        "{what}: {actual:e}, expected {expected:e} within {rtol:e} relative"
    );
}

/// At a point, σy is the point's own value exactly, and the slope is that of the segment that
/// starts there; at the last point, the slope of the last segment.
///
/// Verifies R-MAT-03.
#[test]
#[ignore = "FS-104"]
fn at_a_point_the_value_is_exact_and_the_slope_is_that_of_the_next_segment() {
    let hardening = table();
    for (k, &(eps_p, sigma_y)) in TABLE.iter().enumerate() {
        let point = hardening.at(eps_p);
        assert_eq!(point.stress, sigma_y, "σy at point {k}");
        let slope = SLOPES[k.min(SLOPES.len() - 1)];
        assert_rel(point.slope, slope, 1e-13, &format!("H at point {k}"));
        assert!(!point.beyond_table, "point {k} is not beyond the table");
    }
}

#[test]
#[ignore = "FS-104"]
fn between_points_the_table_is_linear() {
    let hardening = table();
    let cases = [
        // (ε̄p, σy, H): in the first segment, on both sides of the point at 0.01, inside the
        // second segment (σy(0.03) = 370 MPa, material.md case D) and in the last segment.
        (0.005, 320.0, 4000.0),
        (0.009_999_999, 339.999_996, 4000.0),
        (0.010_000_001, 340.000_001_5, 1500.0),
        (0.03, 370.0, 1500.0),
        (0.1, 400.0 + 80.0 / 3.0, 1600.0 / 3.0),
        (0.199_999_999, 480.0 - 1600.0 / 3.0 * 1e-9, 1600.0 / 3.0),
    ];
    for (eps_p, sigma_y, slope) in cases {
        let point = hardening.at(eps_p);
        assert_rel(point.stress, sigma_y, 1e-13, &format!("σy at {eps_p}"));
        assert_rel(point.slope, slope, 1e-13, &format!("H at {eps_p}"));
        assert!(!point.beyond_table, "{eps_p} is not beyond the table");
    }
}

/// Past the last point the last segment continues, and beyond_table says so.
#[test]
#[ignore = "FS-104"]
fn past_the_last_point_the_last_segment_continues() {
    let hardening = table();
    for (eps_p, sigma_y) in [
        (0.200_000_001, 480.0 + 1600.0 / 3.0 * 1e-9),
        (0.25, 480.0 + 80.0 / 3.0),
        (1.0, 480.0 + 1600.0 / 3.0 * 0.8),
    ] {
        let point = hardening.at(eps_p);
        assert_rel(point.stress, sigma_y, 1e-13, &format!("σy at {eps_p}"));
        assert_rel(point.slope, 1600.0 / 3.0, 1e-13, &format!("H at {eps_p}"));
        assert!(point.beyond_table, "{eps_p} is beyond the table");
    }
}

/// Below ε̄p = 0, which no valid state has, the first segment continues, so that `at` never
/// panics: a lookup that subtracts 1 from the index of the first point above ε̄p fails here.
#[test]
#[ignore = "FS-104"]
fn below_zero_the_first_segment_continues() {
    let point = table().at(-0.001);
    assert_rel(point.stress, 296.0, 1e-13, "σy at −0.001");
    assert_rel(point.slope, 4000.0, 1e-13, "H at −0.001");
    assert!(!point.beyond_table, "−0.001 is not beyond the table");
}

#[test]
#[ignore = "FS-104"]
fn invalid_tables_name_the_first_point_and_the_rule_it_breaks() {
    use TableRule::*;
    let cases = [
        (vec![], 0, TooFewPoints),
        (vec![(0.0, 300.0)], 1, TooFewPoints),
        (vec![(0.001, 300.0), (0.01, 340.0)], 0, FirstStrainNotZero),
        (
            vec![(0.0, 300.0), (0.01, 340.0), (0.01, 350.0)],
            2,
            StrainNotIncreasing,
        ),
        (
            vec![(0.0, 300.0), (0.05, 340.0), (0.02, 350.0)],
            2,
            StrainNotIncreasing,
        ),
        (vec![(0.0, 0.0), (0.01, 340.0)], 0, StressNotPositive),
        (vec![(0.0, -5.0), (0.01, 340.0)], 0, StressNotPositive),
        (
            vec![(0.0, 300.0), (0.01, 340.0), (0.05, 330.0)],
            2,
            StressDecreasing,
        ),
        (vec![(f64::NAN, 300.0), (0.01, 340.0)], 0, NotFinite),
        (vec![(0.0, 300.0), (f64::NAN, 340.0)], 1, NotFinite),
        (vec![(0.0, 300.0), (0.01, f64::NAN)], 1, NotFinite),
        (vec![(0.0, 300.0), (0.01, f64::INFINITY)], 1, NotFinite),
        // The first point that breaks a rule is named, not the first rule broken anywhere:
        // point 1 lowers σy, point 2 also lowers ε̄p.
        (
            vec![(0.0, 300.0), (0.01, 290.0), (0.005, 280.0)],
            1,
            StressDecreasing,
        ),
        // Within a point the rules go in the order that TableRule's documentation gives: the
        // repeated ε̄p before σy <= 0, and σy <= 0 before a decreasing σy.
        (vec![(0.0, 300.0), (0.0, -1.0)], 1, StrainNotIncreasing),
        (vec![(0.0, 300.0), (0.01, -1.0)], 1, StressNotPositive),
    ];
    for (points, index, rule) in cases {
        assert_eq!(
            HardeningTable::new(points.clone()),
            Err(MaterialError::InvalidTable { index, rule }),
            "{points:?}"
        );
    }
}

#[test]
#[ignore = "FS-104"]
fn a_flat_segment_is_accepted() {
    let points = vec![(0.0, 300.0), (0.01, 300.0), (0.05, 320.0)];
    let table = HardeningTable::new(points.clone()).expect("a flat segment is allowed");
    assert_eq!(table.points(), points.as_slice());
    let point = Hardening::Table(table).at(0.005);
    assert_eq!(point.stress, 300.0);
    assert_eq!(point.slope, 0.0);
}

/// K = 609 MPa, ε0 = 0.0101 and n = 0.167: Swift (1952), computed by the orchestrator to 30
/// digits (FS-104, criterion 6). A slope of nK(ε0 + ε̄p)ⁿ instead of nK(ε0 + ε̄p)ⁿ⁻¹, or a
/// missing ε0, fails.
///
/// Verifies R-MAT-03.
#[test]
#[ignore = "FS-104"]
fn swift_reference_values() {
    let hardening = Hardening::Swift(Swift::new(609.0, 0.0101, 0.167).expect("valid parameters"));
    let cases = [
        (0.0, 282.708_562_321_901, 4_674.488_109_678_957),
        (0.5, 544.246_608_836_897_6, 178.179_148_550_797_7),
    ];
    for (eps_p, sigma_y, slope) in cases {
        let point = hardening.at(eps_p);
        assert_rel(point.stress, sigma_y, 1e-12, &format!("σy at {eps_p}"));
        assert_rel(point.slope, slope, 1e-12, &format!("H at {eps_p}"));
        assert!(!point.beyond_table, "Swift's law has no table to leave");
    }
    assert!(
        !hardening.at(5.0).beyond_table,
        "Swift's law has no table to leave"
    );
}

#[test]
#[ignore = "FS-104"]
fn invalid_swift_parameters_are_rejected_with_the_values_given() {
    let invalid = [
        (0.0, 0.0101, 0.167),
        (-609.0, 0.0101, 0.167),
        (609.0, 0.0, 0.167),
        (609.0, -0.0101, 0.167),
        (609.0, 0.0101, -0.1),
        (609.0, 0.0101, 1.0),
        (f64::INFINITY, 0.0101, 0.167),
        (609.0, f64::INFINITY, 0.167),
    ];
    for (k, eps0, n) in invalid {
        assert_eq!(
            Swift::new(k, eps0, n),
            Err(MaterialError::InvalidSwift { k, eps0, n }),
            "K = {k}, ε0 = {eps0}, n = {n}"
        );
    }
    // NaN is unequal to itself, so the values are compared bit for bit.
    for (k, eps0, n) in [
        (f64::NAN, 0.0101, 0.167),
        (609.0, f64::NAN, 0.167),
        (609.0, 0.0101, f64::NAN),
    ] {
        match Swift::new(k, eps0, n) {
            Err(MaterialError::InvalidSwift {
                k: got_k,
                eps0: got_eps0,
                n: got_n,
            }) => {
                let got = [got_k, got_eps0, got_n].map(f64::to_bits);
                assert_eq!(got, [k, eps0, n].map(f64::to_bits), "the values as given");
            }
            other => panic!("K = {k}, ε0 = {eps0}, n = {n}: expected InvalidSwift, got {other:?}"),
        }
    }
}

/// The edges of the valid range: n = 0 (no hardening) and n just below 1.
#[test]
#[ignore = "FS-104"]
fn swift_parameters_at_the_edges_are_accepted() {
    for n in [0.0, 0.999] {
        assert!(Swift::new(609.0, 0.0101, n).is_ok(), "n = {n} is valid");
    }
    let flat = Hardening::Swift(Swift::new(609.0, 0.0101, 0.0).expect("n = 0 is valid"));
    assert_eq!(flat.at(0.3).stress, 609.0, "n = 0 gives σy = K");
    assert_eq!(flat.at(0.3).slope, 0.0, "n = 0 gives H = 0");
}
