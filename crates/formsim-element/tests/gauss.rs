//! Acceptance tests of the through-thickness rule and the shell parameters (FS-105,
//! criterion 7; shell.md, "Through-thickness integration" and "Reference values").

mod common;

use common::{assert_abs, table_rule};
use formsim_element::{ElementError, ShellParams};

/// Criterion 7: the points and weights for NIP 3 to 9 equal shell.md's table within 1e-15
/// absolute, in ascending order of ζ, and the weights sum to 2 within 1e-15.
#[test]
fn gauss_points_match_abramowitz_and_stegun() {
    for nip in 3..=9 {
        let p = ShellParams::new(nip, 0.05, 0.05, 0.05).expect("a valid NIP");
        assert_eq!(p.nip(), nip);
        let rule = p.rule();
        let (points, weights) = table_rule(nip);
        assert_eq!(rule.points().len(), nip, "NIP {nip}: number of points");
        assert_eq!(rule.weights().len(), nip, "NIP {nip}: number of weights");
        for k in 0..nip {
            assert_abs(
                rule.points()[k],
                points[k],
                1e-15,
                &format!("NIP {nip}: ζ{k}"),
            );
            assert_abs(
                rule.weights()[k],
                weights[k],
                1e-15,
                &format!("NIP {nip}: w{k}"),
            );
        }
        let sum: f64 = rule.weights().iter().sum();
        assert_abs(sum, 2.0, 1e-15, &format!("NIP {nip}: Σ wk"));
    }
}

/// The rule is symmetric exactly, so that the terms ±ζk of a stress symmetric through the
/// thickness cancel pair by pair, and its moment is 0 up to the rounding of the sum; the
/// middle point of an odd rule is exactly 0.
#[test]
fn gauss_rule_is_exactly_symmetric() {
    for nip in 3..=9 {
        let p = ShellParams::new(nip, 0.05, 0.05, 0.05).expect("a valid NIP");
        let (z, w) = (p.rule().points(), p.rule().weights());
        for k in 0..nip {
            assert_eq!(z[k], -z[nip - 1 - k], "NIP {nip}: ζ{k} = −ζ{}", nip - 1 - k);
            assert_eq!(w[k], w[nip - 1 - k], "NIP {nip}: w{k} = w{}", nip - 1 - k);
        }
        if nip % 2 == 1 {
            assert_eq!(z[nip / 2].to_bits(), 0.0_f64.to_bits(), "NIP {nip}: ζ = +0");
        }
        for k in 1..nip {
            assert!(z[k] > z[k - 1], "NIP {nip}: the points ascend");
        }
    }
}

/// Criterion 7: ShellParams::new rejects NIP 2 and 10, and a negative or NaN hourglass
/// coefficient; it accepts 0, which switches a mode's control off.
#[test]
fn shell_params_reject_invalid_values() {
    for nip in [0, 1, 2, 10, 11] {
        assert_eq!(
            ShellParams::new(nip, 0.05, 0.05, 0.05),
            Err(ElementError::InvalidNip { nip }),
            "NIP {nip}"
        );
    }
    let invalid = [-0.01, -1e-300, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    for value in invalid {
        for (name, coefficients) in [
            ("rm", [value, 0.05, 0.05]),
            ("rb", [0.05, value, 0.05]),
            ("rw", [0.05, 0.05, value]),
        ] {
            let result = ShellParams::new(7, coefficients[0], coefficients[1], coefficients[2]);
            match result {
                Err(ElementError::InvalidHourglassCoefficient { name: n, value: v }) => {
                    assert_eq!(n, name, "{name} = {value}: the coefficient named");
                    assert!(
                        v.to_bits() == value.to_bits(),
                        "{name} = {value}: the value as given, not {v}"
                    );
                }
                other => panic!("{name} = {value}: {other:?}"),
            }
        }
    }
    // The first invalid coefficient, in the order rm, rb, rw, is the one reported.
    assert_eq!(
        ShellParams::new(7, 0.05, -1.0, f64::NAN),
        Err(ElementError::InvalidHourglassCoefficient {
            name: "rb",
            value: -1.0
        })
    );
    // NIP is checked before the coefficients.
    assert_eq!(
        ShellParams::new(2, -1.0, 0.05, 0.05),
        Err(ElementError::InvalidNip { nip: 2 })
    );
    let p = ShellParams::new(3, 0.0, 0.0, 0.0).expect("0 is allowed");
    assert_eq!((p.rm(), p.rb(), p.rw()), (0.0, 0.0, 0.0));
    let p = ShellParams::new(9, 0.01, 0.02, 0.03).expect("valid");
    assert_eq!((p.nip(), p.rm(), p.rb(), p.rw()), (9, 0.01, 0.02, 0.03));
}
