//! Acceptance tests of the stroke and the tool motion (FS-106, criterion 1; R-PROC-01):
//! explicit.md, "Tool motion" and "Reference values", and the case tr = 0 that FS-260 added.

use formsim_core::math::Vec3;
use formsim_explicit::{ExplicitError, Motion, Stroke, StrokeRule};

/// |actual − expected| <= rel·|expected|.
fn assert_rel(actual: f64, expected: f64, rel: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= rel * expected.abs(),
        "{what}: {actual:e}, expected {expected:e} within {rel:e} relative"
    );
}

fn stroke(length: f64, speed: f64, ramp: f64) -> Stroke {
    Stroke::new(length, speed, ramp).expect("a valid stroke")
}

/// The rule that `Stroke::new` reports for these values, and the values it reports with it.
fn rule_of(length: f64, speed: f64, ramp: f64) -> StrokeRule {
    match Stroke::new(length, speed, ramp) {
        Err(ExplicitError::InvalidStroke {
            length: l,
            speed: v,
            ramp: r,
            rule,
        }) => {
            // The values come back as given, NaN included.
            assert_eq!(
                (l.to_bits(), v.to_bits(), r.to_bits()),
                (length.to_bits(), speed.to_bits(), ramp.to_bits())
            );
            rule
        }
        other => panic!("S = {length}, V = {speed}, tr = {ramp}: {other:?}"),
    }
}

#[test]
fn the_ramped_stroke_matches_the_theory_table() {
    // explicit.md, "Reference values": S = 30 mm, V = 2000 mm/s, tr = 5 ms, so T = 20 ms.
    let (s_len, v, tr) = (30.0, 2000.0, 0.005);
    let t_end = s_len / v + tr;
    let s = stroke(s_len, v, tr);
    assert_eq!(s.end().to_bits(), t_end.to_bits(), "T = S/V + tr");
    let table = [
        ("tr/3", tr / 3.0, 0.288344428112187, 500.0),
        ("tr", tr, 5.0, 2000.0),
        ("T/2", t_end / 2.0, 15.0, 2000.0),
        ("T - tr", t_end - tr, 25.0, 2000.0),
        ("T - tr/3", t_end - tr / 3.0, 29.7116555718878, 500.0),
        ("T + tr", t_end + tr, 30.0, 0.0),
    ];
    for (label, t, position, velocity) in table {
        assert_rel(s.position(t), position, 1e-12, &format!("s({label})"));
        if velocity == 0.0 {
            assert!(
                s.velocity(t).abs() <= 1e-9,
                "s'({label}) = {:e}, expected 0 within 1e-9 mm/s",
                s.velocity(t)
            );
        } else {
            assert_rel(s.velocity(t), velocity, 1e-12, &format!("s'({label})"));
        }
    }
}

#[test]
fn the_pieces_of_the_ramped_stroke_join_exactly() {
    let (s_len, v, tr) = (30.0, 2000.0, 0.005);
    let t_end = s_len / v + tr;
    let s = stroke(s_len, v, tr);
    assert_rel(s.position(tr), v * tr / 2.0, 1e-15, "s(tr) = V tr/2");
    assert_rel(
        s.position(t_end - tr),
        s_len - v * tr / 2.0,
        1e-15,
        "s(T - tr) = S - V tr/2",
    );
    // Either side of each join, the position and the velocity are continuous.
    for join in [tr, t_end - tr] {
        let (before, after) = (join * (1.0 - 1e-12), join * (1.0 + 1e-12));
        assert!((s.position(after) - s.position(before)).abs() <= 1e-9);
        assert!((s.velocity(after) - s.velocity(before)).abs() <= 1e-6);
    }
    // At the start and the end of each ramp the acceleration is zero: the velocity starts
    // and ends as V (1 − cos)/2, flat.
    assert_eq!(s.velocity(0.0), 0.0);
    assert!(s.velocity(1e-9) < 1e-6 * v);
    assert!(s.velocity(t_end - 1e-9) < 1e-6 * v);
}

#[test]
fn a_stroke_without_ramps_moves_at_constant_speed() {
    // tr = 0 (FS-260): s = V t up to T = S/V = 15 ms, then S; s' = V before T and 0 from T.
    let (s_len, v) = (30.0, 2000.0);
    let t_end = s_len / v;
    let s = stroke(s_len, v, 0.0);
    assert_eq!(s.end().to_bits(), t_end.to_bits(), "T = S/V");
    assert_eq!(s.position(0.0), 0.0);
    assert_rel(s.position(t_end / 2.0), 15.0, 1e-15, "s(T/2)");
    assert_eq!(
        s.velocity(0.0),
        2000.0,
        "s'(0): the velocity jumps to V at the start"
    );
    assert_eq!(s.velocity(t_end / 2.0), 2000.0);
    assert_eq!(s.velocity(t_end + 0.001), 0.0, "s'(T + 1 ms)");
    assert_eq!(
        s.velocity(t_end),
        0.0,
        "s'(T): the velocity drops to 0 at T"
    );
    assert_eq!(s.position(t_end), 30.0, "s(T) = S");
    // The ramp formulas are 0/0 at tr = 0; nothing here is NaN.
    for k in 0..=200 {
        let t = t_end * f64::from(k) / 100.0;
        assert!(
            !s.position(t).is_nan() && !s.velocity(t).is_nan(),
            "t = {t}"
        );
    }
}

#[test]
fn a_stroke_of_two_ramps_only_has_no_constant_speed_phase() {
    // S = V tr: S 10 mm, V 2000 mm/s, tr 5 ms, so T = 10 ms and the ramps meet at tr.
    let (s_len, v, tr) = (10.0, 2000.0, 0.005);
    let t_end = s_len / v + tr;
    let s = stroke(s_len, v, tr);
    assert_rel(s.position(tr), 5.0, 1e-15, "s(tr)");
    assert_rel(s.position(t_end), 10.0, 1e-15, "s(T)");
    // The velocity peaks at V where the ramps meet.
    assert_rel(s.velocity(tr), v, 1e-12, "s'(tr)");
}

#[test]
fn the_stroke_ends_exactly_at_its_length_for_any_ramp() {
    // FS-260's review: in f64, V·(S/V) is not always S. With S = 7 mm and V = 1500 mm/s it is
    // 8.9e-16 mm over, so s = V t at t = T would overshoot.
    let (length, speed) = (std::hint::black_box(7.0), std::hint::black_box(1500.0));
    assert!(
        speed * (length / speed) > length,
        "the case that rounds over"
    );
    for (s_len, v, tr) in [
        (7.0, 1500.0, 0.0),
        (7.0, 1500.0, 0.001),
        (30.0, 2000.0, 0.005),
        (10.0, 2000.0, 0.005),
        (0.1, 3.0, 0.0),
    ] {
        let s = stroke(s_len, v, tr);
        let t_end = s.end();
        for t in [
            t_end,
            t_end * (1.0 + 1e-15),
            t_end + 1.0,
            1e300,
            f64::INFINITY,
        ] {
            assert_eq!(s.position(t), s_len, "s({t}) of S = {s_len}, tr = {tr}");
            assert_eq!(s.velocity(t), 0.0, "s'({t}) of S = {s_len}, tr = {tr}");
        }
    }
}

#[test]
fn the_stroke_rises_from_zero_to_its_length_and_never_overshoots() {
    for (s_len, v, tr) in [
        (30.0, 2000.0, 0.005),
        (7.0, 1500.0, 0.0),
        (7.0, 1500.0, 0.001),
        (10.0, 2000.0, 0.005),
        (20.0, 2000.0, 0.001),
    ] {
        let s = stroke(s_len, v, tr);
        let t_end = s.end();
        let mut previous = 0.0;
        for k in 0..=20_000 {
            let t = 1.1 * t_end * f64::from(k) / 20_000.0;
            let (p, dp) = (s.position(t), s.velocity(t));
            assert!(
                (0.0..=s_len).contains(&p),
                "s({t}) = {p} of S = {s_len}, tr = {tr}"
            );
            assert!(
                p >= previous,
                "s falls at t = {t}: {p} < {previous} (S = {s_len}, tr = {tr})"
            );
            assert!(
                (0.0..=v * (1.0 + 1e-15)).contains(&dp),
                "s'({t}) = {dp} of V = {v}, tr = {tr}"
            );
            previous = p;
        }
    }
}

#[test]
fn the_stroke_is_zero_before_the_start() {
    let s = stroke(30.0, 2000.0, 0.005);
    for t in [0.0, -0.0, -1e-9, -1.0, f64::NEG_INFINITY] {
        assert_eq!(s.position(t), 0.0, "s({t})");
        assert_eq!(s.velocity(t), 0.0, "s'({t})");
    }
    // A NaN time is not mistaken for a time before the start or after the end.
    for ramp in [0.0, 0.005] {
        let s = stroke(30.0, 2000.0, ramp);
        assert!(s.position(f64::NAN).is_nan() && s.velocity(f64::NAN).is_nan());
    }
}

#[test]
fn a_stroke_shorter_than_its_ramps_is_rejected() {
    assert_eq!(rule_of(9.99, 2000.0, 0.005), StrokeRule::ShorterThanRamps);
    // S = V tr exactly is allowed.
    assert!(Stroke::new(10.0, 2000.0, 0.005).is_ok());
}

#[test]
fn each_stroke_rule_is_reported_in_order() {
    use StrokeRule::*;
    for bad in [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(rule_of(bad, 2000.0, 0.001), LengthNotPositive, "S = {bad}");
        assert_eq!(rule_of(30.0, bad, 0.001), SpeedNotPositive, "V = {bad}");
        // S is checked before V.
        assert_eq!(rule_of(bad, bad, 0.001), LengthNotPositive);
    }
    for bad in [-1e-300, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(rule_of(30.0, 2000.0, bad), RampNegative, "tr = {bad}");
        // V is checked before tr.
        assert_eq!(rule_of(30.0, 0.0, bad), SpeedNotPositive);
    }
    // tr is checked before S >= V tr: tr = ∞ breaks both rules, since V tr = ∞ > S.
    assert_eq!(rule_of(30.0, 2000.0, f64::INFINITY), RampNegative);
    // T = S/V + tr overflows, or S/V underflows to 0 with tr = 0.
    assert_eq!(rule_of(1e300, 1e-300, 0.0), EndOutOfRange);
    assert_eq!(rule_of(1e-300, 1e300, 0.0), EndOutOfRange);
    // A subnormal S/V is still above 0.
    assert!(Stroke::new(1e-300, 1e10, 0.0).is_ok());
}

#[test]
fn the_stroke_error_names_the_values_and_the_rule() {
    let error = Stroke::new(9.99, 2000.0, 0.005).expect_err("too short");
    assert_eq!(
        error.to_string(),
        "the stroke of S = 9.99 mm at V = 2000 mm/s with ramps of tr = 0.005 s is not valid: \
         the stroke must be at least as long as its two ramps, S >= V·tr; correct the tool's \
         motion"
    );
}

#[test]
fn a_prescribed_motion_normalises_its_axis() {
    let s = stroke(30.0, 2000.0, 0.005);
    let motion = Motion::prescribed(Vec3::new(0.0, 0.0, 2.0), s).expect("a valid axis");
    assert_eq!(motion.axis(), Vec3::new(0.0, 0.0, 1.0));
    let tilted = Motion::prescribed(Vec3::new(3.0, 0.0, -4.0), s).expect("a valid axis");
    assert!((tilted.axis() - Vec3::new(0.6, 0.0, -0.8)).norm() <= 1e-15);
    let t = 0.01;
    assert_eq!(tilted.stroke_at(t), s.position(t));
    assert_eq!(tilted.translation(t), s.position(t) * tilted.axis());
    for bad in [
        Vec3::zeros(),
        Vec3::new(f64::NAN, 0.0, 1.0),
        Vec3::new(0.0, f64::INFINITY, 1.0),
    ] {
        assert!(
            matches!(
                Motion::prescribed(bad, s),
                Err(ExplicitError::InvalidAxis { .. })
            ),
            "{bad:?}"
        );
    }
}

#[test]
fn a_fixed_tool_stays_where_it_is() {
    for t in [0.0, 0.01, 1e9] {
        assert_eq!(Motion::Fixed.stroke_at(t), 0.0);
        assert_eq!(Motion::Fixed.translation(t), Vec3::zeros());
    }
    assert_eq!(Motion::Fixed.axis(), Vec3::zeros());
}
