//! Validation: every rule of ADR-0009, one problem per invalid value, document order, the
//! messages, and roles that come only from the role field.

mod common;

use std::collections::BTreeSet;

use common::{edited, example, prescribed};
use formsim_model::{
    BlankShape, Hardening, Motion, PrescribedMotion, Problem, ProblemKind, Project, Role,
};
use serde_json::json;

use ProblemKind as K;

const NAN: f64 = f64::NAN;
const INF: f64 = f64::INFINITY;

/// Equal kinds, where NaN equals NaN.
fn same_kind(a: &ProblemKind, b: &ProblemKind) -> bool {
    match (a, b) {
        (K::NotFinite { value: x }, K::NotFinite { value: y }) => {
            x.to_bits() == y.to_bits() || (x.is_nan() && y.is_nan())
        }
        _ => a == b,
    }
}

/// Checks that `project` has exactly the problems `expected`, in this order.
fn assert_problems(project: &Project, expected: &[(&str, ProblemKind)]) {
    let problems = project.validate();
    let matches = problems.len() == expected.len()
        && problems
            .iter()
            .zip(expected)
            .all(|(p, (path, kind))| p.path == *path && same_kind(&p.kind, kind));
    assert!(
        matches,
        "expected\n{expected:#?}\nfound\n{:#?}",
        problems
            .iter()
            .map(|p| (p.path.as_str(), &p.kind))
            .collect::<Vec<_>>()
    );
}

/// The kind a value gives that breaks a rule `kind`: NotFinite when it is not finite.
fn broken(value: f64, kind: impl Fn(f64) -> ProblemKind) -> ProblemKind {
    if value.is_finite() {
        kind(value)
    } else {
        K::NotFinite { value }
    }
}

/// Values that break a "greater than 0" rule: 0, -0, negative, and not finite.
const NOT_POSITIVE: [f64; 6] = [0.0, -0.0, -1.0, NAN, INF, -INF];

fn rectangle() -> BlankShape {
    BlankShape::Rectangle {
        corner: [-60.0, -40.0],
        width: 120.0,
        height: 80.0,
    }
}

fn table(points: &[(f64, f64)]) -> Hardening {
    Hardening::Table {
        points: points.to_vec(),
    }
}

#[test]
fn example_has_no_problems() {
    assert_problems(&example(), &[]);
}

// --- Blank and material (FS-101 AC #6) ---

/// Verifies FS-101 AC #6: t0, h, width, height and radius that are 0, negative or not finite
/// give one problem each, with the field's path.
#[test]
fn blank_values_that_are_not_positive_give_one_problem_each() {
    for value in NOT_POSITIVE {
        let mut project = example();
        project.blank.thickness = value;
        let kind = broken(value, |thickness| K::ThicknessNotPositive { thickness });
        assert_problems(&project, &[("/blank/thickness", kind)]);

        let mut project = example();
        project.blank.element_size = value;
        let kind = broken(value, |size| K::ElementSizeNotPositive { size });
        assert_problems(&project, &[("/blank/element_size", kind)]);

        let mut project = example();
        project.blank.shape = BlankShape::Circle {
            centre: [0.0, 0.0],
            radius: value,
        };
        let kind = broken(value, |size| K::BlankSizeNotPositive { size });
        assert_problems(&project, &[("/blank/shape/radius", kind)]);

        for field in ["width", "height"] {
            let mut project = example();
            project.blank.shape = rectangle();
            if let BlankShape::Rectangle { width, height, .. } = &mut project.blank.shape {
                *(if field == "width" { width } else { height }) = value;
            }
            let kind = broken(value, |size| K::BlankSizeNotPositive { size });
            assert_problems(&project, &[(&format!("/blank/shape/{field}"), kind)]);
        }
    }
}

#[test]
fn blank_position_only_has_to_be_finite() {
    let mut project = example();
    project.blank.shape = BlankShape::Rectangle {
        corner: [-1e6, 1e6],
        width: 1e-3,
        height: 5e3,
    };
    project.blank.z = -250.0;
    assert_problems(&project, &[]);
    for value in [NAN, INF, -INF] {
        let mut project = example();
        project.blank.z = value;
        assert_problems(&project, &[("/blank/z", K::NotFinite { value })]);
        let mut project = example();
        project.blank.shape = BlankShape::Circle {
            centre: [0.0, value],
            radius: 50.0,
        };
        assert_problems(
            &project,
            &[("/blank/shape/centre/1", K::NotFinite { value })],
        );
        let mut project = example();
        project.blank.shape = BlankShape::Rectangle {
            corner: [value, 0.0],
            width: 1.0,
            height: 1.0,
        };
        assert_problems(
            &project,
            &[("/blank/shape/corner/0", K::NotFinite { value })],
        );
    }
}

/// Verifies FS-101 AC #6: density 0, E 0, and ν of -0.1 and 0.5.
#[test]
fn elastic_constants_out_of_range_give_one_problem_each() {
    for value in [0.0, -7.85e-9, NAN, INF] {
        let mut project = example();
        project.material.density = value;
        let kind = broken(value, |density| K::DensityNotPositive { density });
        assert_problems(&project, &[("/material/density", kind)]);
    }
    for value in [0.0, -207000.0, -INF] {
        let mut project = example();
        project.material.youngs_modulus = value;
        let kind = broken(value, |modulus| K::YoungsModulusNotPositive { modulus });
        assert_problems(&project, &[("/material/youngs_modulus", kind)]);
    }
    for value in [-0.1, 0.5, 0.75, -1e-300, NAN] {
        let mut project = example();
        project.material.poissons_ratio = value;
        let kind = broken(value, |ratio| K::PoissonsRatioOutOfRange { ratio });
        assert_problems(&project, &[("/material/poissons_ratio", kind)]);
    }
}

#[test]
fn elastic_constants_at_the_edges_of_their_ranges_are_valid() {
    for ratio in [0.0, -0.0, 0.499_999_999_999] {
        let mut project = example();
        project.material.poissons_ratio = ratio;
        assert_problems(&project, &[]);
    }
    let mut project = example();
    project.material.density = 5e-324;
    project.material.youngs_modulus = 1e300;
    assert_problems(&project, &[]);
}

/// A table's points, and the path and kind of the one problem they give.
type TableCase = (Vec<(f64, f64)>, String, ProblemKind);

/// Verifies FS-101 AC #6: a table with one point, a first ε̄p of 0.001, a repeated ε̄p, a
/// decreasing σy, and σy 0 give one problem each (material.md#hardening).
#[test]
fn table_rules_give_one_problem_each() {
    let points = "/material/hardening/points";
    let cases: Vec<TableCase> = vec![
        (
            vec![(0.0, 300.0)],
            points.to_owned(),
            K::TooFewTablePoints { count: 1 },
        ),
        (vec![], points.to_owned(), K::TooFewTablePoints { count: 0 }),
        (
            vec![(0.001, 300.0), (0.01, 340.0), (0.05, 400.0), (0.2, 480.0)],
            format!("{points}/0/0"),
            K::FirstPlasticStrainNotZero { strain: 0.001 },
        ),
        (
            vec![(-0.01, 300.0), (0.01, 340.0)],
            format!("{points}/0/0"),
            K::FirstPlasticStrainNotZero { strain: -0.01 },
        ),
        // A first ε̄p that breaks its rule is one problem: the next point is not compared
        // with it, because with the first ε̄p at 0 the table is valid.
        (
            vec![(0.001, 300.0), (0.001, 340.0)],
            format!("{points}/0/0"),
            K::FirstPlasticStrainNotZero { strain: 0.001 },
        ),
        (
            vec![(0.0, 300.0), (0.01, 340.0), (0.01, 400.0), (0.2, 480.0)],
            format!("{points}/2/0"),
            K::PlasticStrainNotIncreasing {
                strain: 0.01,
                previous: 0.01,
            },
        ),
        (
            vec![(0.0, 300.0), (0.05, 340.0), (0.01, 400.0), (0.2, 480.0)],
            format!("{points}/2/0"),
            K::PlasticStrainNotIncreasing {
                strain: 0.01,
                previous: 0.05,
            },
        ),
        (
            vec![(0.0, 300.0), (0.01, 340.0), (0.05, 330.0), (0.2, 480.0)],
            format!("{points}/2/1"),
            K::YieldStressDecreasing {
                stress: 330.0,
                previous: 340.0,
            },
        ),
        (
            vec![(0.0, 0.0), (0.01, 340.0), (0.05, 400.0), (0.2, 480.0)],
            format!("{points}/0/1"),
            K::YieldStressNotPositive { stress: 0.0 },
        ),
        // σy 0 between positive points is one problem, not also a decrease to it.
        (
            vec![(0.0, 300.0), (0.01, 340.0), (0.05, 0.0), (0.2, 480.0)],
            format!("{points}/2/1"),
            K::YieldStressNotPositive { stress: 0.0 },
        ),
        (
            vec![(0.0, 300.0), (0.01, -340.0), (0.05, 400.0), (0.2, 480.0)],
            format!("{points}/1/1"),
            K::YieldStressNotPositive { stress: -340.0 },
        ),
        // A value that is not finite is one problem, and the next point is not compared
        // with it.
        (
            vec![(0.0, 300.0), (NAN, 340.0), (0.05, 400.0), (0.2, 480.0)],
            format!("{points}/1/0"),
            K::NotFinite { value: NAN },
        ),
        (
            vec![(0.0, 300.0), (0.01, INF), (0.05, 400.0), (0.2, 480.0)],
            format!("{points}/1/1"),
            K::NotFinite { value: INF },
        ),
        (
            vec![(INF, 300.0), (0.01, 340.0)],
            format!("{points}/0/0"),
            K::NotFinite { value: INF },
        ),
    ];
    for (table_points, path, kind) in cases {
        let mut project = example();
        project.material.hardening = table(&table_points);
        assert_problems(&project, &[(&path, kind)]);
    }
}

#[test]
fn table_with_a_flat_segment_and_two_points_is_valid() {
    for points in [
        vec![(0.0, 300.0), (0.01, 300.0), (0.05, 400.0)],
        vec![(0.0, 300.0), (5e-324, 300.0)],
        vec![(-0.0, 300.0), (1.0, 300.0)],
    ] {
        let mut project = example();
        project.material.hardening = table(&points);
        assert_problems(&project, &[]);
    }
}

/// Verifies FS-101 AC #6: Swift with K 0, ε0 0, n -0.1 and n 1 (material.md#hardening).
#[test]
fn swift_rules_give_one_problem_each() {
    let path = "/material/hardening";
    let swift_with = |k, eps0, n| Hardening::Swift { k, eps0, n };
    let cases = [
        (
            swift_with(0.0, 0.01, 0.22),
            "k",
            K::SwiftKNotPositive { k: 0.0 },
        ),
        (
            swift_with(-550.0, 0.01, 0.22),
            "k",
            K::SwiftKNotPositive { k: -550.0 },
        ),
        (
            swift_with(550.0, 0.0, 0.22),
            "eps0",
            K::SwiftEps0NotPositive { eps0: 0.0 },
        ),
        (
            swift_with(550.0, -0.01, 0.22),
            "eps0",
            K::SwiftEps0NotPositive { eps0: -0.01 },
        ),
        (
            swift_with(550.0, 0.01, -0.1),
            "n",
            K::SwiftExponentOutOfRange { n: -0.1 },
        ),
        (
            swift_with(550.0, 0.01, 1.0),
            "n",
            K::SwiftExponentOutOfRange { n: 1.0 },
        ),
        (
            swift_with(NAN, 0.01, 0.22),
            "k",
            K::NotFinite { value: NAN },
        ),
        (
            swift_with(550.0, INF, 0.22),
            "eps0",
            K::NotFinite { value: INF },
        ),
        (
            swift_with(550.0, 0.01, -INF),
            "n",
            K::NotFinite { value: -INF },
        ),
    ];
    for (hardening, field, kind) in cases {
        let mut project = example();
        project.material.hardening = hardening;
        assert_problems(&project, &[(&format!("{path}/{field}"), kind)]);
    }
}

#[test]
fn swift_at_the_edges_of_its_ranges_is_valid() {
    for n in [0.0, 0.999_999_999] {
        let mut project = example();
        project.material.hardening = Hardening::Swift {
            k: 550.0,
            eps0: 5e-324,
            n,
        };
        assert_problems(&project, &[]);
    }
}

// --- Tools and settings (FS-101 AC #7) ---

/// Verifies FS-101 AC #7: no tools.
#[test]
fn no_tools_is_one_problem() {
    let mut project = example();
    project.tools.clear();
    assert_problems(&project, &[("/tools", K::NoTools)]);
}

/// Verifies FS-101 AC #7: two tools with the same name; the later one is reported, naming
/// the first.
#[test]
fn duplicate_tool_names_are_reported_at_the_later_tool() {
    let mut project = example();
    project.tools[2].name = "Dome punch".to_owned();
    let duplicate = |first| K::DuplicateToolName {
        name: "Dome punch".to_owned(),
        first,
    };
    assert_problems(&project, &[("/tools/2/name", duplicate(0))]);

    project.tools[1].name = "Dome punch".to_owned();
    assert_problems(
        &project,
        &[
            ("/tools/1/name", duplicate(0)),
            ("/tools/2/name", duplicate(0)),
        ],
    );
}

/// Names are compared exactly: they are never interpreted.
#[test]
fn names_that_differ_in_any_character_are_unique() {
    let mut project = example();
    project.tools[0].name = "punch".to_owned();
    project.tools[1].name = "Punch".to_owned();
    project.tools[2].name = "punch ".to_owned();
    assert_problems(&project, &[]);
    project.tools[0].name = String::new();
    assert_problems(&project, &[]);
}

/// Verifies FS-101 AC #7: a zero axis, S 0, V 0, tr -1e-3 and S < V·tr
/// (explicit.md#tool-motion) give one problem each.
#[test]
fn motion_rules_give_one_problem_each() {
    let motion = |axis: [f64; 3], stroke, speed, ramp_time| PrescribedMotion {
        axis,
        stroke,
        speed,
        ramp_time,
    };
    let up = [0.0, 0.0, 1.0];
    let path = "/tools/0/motion";
    let cases = [
        (motion([0.0; 3], 20.0, 2000.0, 1e-3), "axis", K::ZeroAxis),
        (
            motion([-0.0, 0.0, -0.0], 20.0, 2000.0, 1e-3),
            "axis",
            K::ZeroAxis,
        ),
        (
            motion([0.0, NAN, 1.0], 20.0, 2000.0, 1e-3),
            "axis/1",
            K::NotFinite { value: NAN },
        ),
        (
            motion([0.0, 0.0, -INF], 20.0, 2000.0, 1e-3),
            "axis/2",
            K::NotFinite { value: -INF },
        ),
        (
            motion(up, 0.0, 2000.0, 1e-3),
            "stroke",
            K::StrokeNotPositive { stroke: 0.0 },
        ),
        (
            motion(up, -20.0, 2000.0, 1e-3),
            "stroke",
            K::StrokeNotPositive { stroke: -20.0 },
        ),
        (
            motion(up, INF, 2000.0, 1e-3),
            "stroke",
            K::NotFinite { value: INF },
        ),
        (
            motion(up, 20.0, 0.0, 1e-3),
            "speed",
            K::SpeedNotPositive { speed: 0.0 },
        ),
        (
            motion(up, 20.0, -2000.0, 1e-3),
            "speed",
            K::SpeedNotPositive { speed: -2000.0 },
        ),
        (
            motion(up, 20.0, NAN, 1e-3),
            "speed",
            K::NotFinite { value: NAN },
        ),
        (
            motion(up, 20.0, 2000.0, -1e-3),
            "ramp_time",
            K::RampTimeNegative { ramp_time: -1e-3 },
        ),
        (
            motion(up, 20.0, 2000.0, INF),
            "ramp_time",
            K::NotFinite { value: INF },
        ),
        (
            motion(up, 20.0, 2000.0, 0.011),
            "ramp_time",
            K::StrokeShorterThanRamps {
                stroke: 20.0,
                speed: 2000.0,
                ramp_time: 0.011,
            },
        ),
        (
            motion(up, 1.0, 2000.0, 1e-3),
            "ramp_time",
            K::StrokeShorterThanRamps {
                stroke: 1.0,
                speed: 2000.0,
                ramp_time: 1e-3,
            },
        ),
        // A zero axis and ramps longer than the stroke are two values, so two problems.
    ];
    for (prescribed_motion, field, kind) in cases {
        let mut project = example();
        project.tools[0].motion = Motion::Prescribed(prescribed_motion);
        assert_problems(&project, &[(&format!("{path}/{field}"), kind)]);
    }
}

/// S = V·tr (no constant-speed phase) and tr = 0 (no ramps) are valid
/// (explicit.md#tool-motion), and so is an axis of any length.
#[test]
fn motions_at_the_edges_of_their_rules_are_valid() {
    let cases = [
        ([0.0, 0.0, 1.0], 10.0, 2000.0, 5e-3),
        ([0.0, 0.0, 1.0], 30.0, 2000.0, 0.0),
        ([1e-310, 0.0, 0.0], 20.0, 2000.0, 1e-3),
        ([1e300, -1e300, 1e300], 20.0, 2000.0, 1e-3),
        ([0.0, 3.0, 4.0], 5e-324, 1e300, 0.0),
    ];
    for (axis, stroke, speed, ramp_time) in cases {
        let mut project = example();
        *prescribed(&mut project, 0) = PrescribedMotion {
            axis,
            stroke,
            speed,
            ramp_time,
        };
        project.forming.end_time = Some(1.0);
        assert_problems(&project, &[]);
    }
}

/// Verifies FS-101 AC #7: no moving tool and no end time; an end time of 0.
#[test]
fn end_time_rules_give_one_problem_each() {
    let mut no_motion = example();
    for tool in &mut no_motion.tools {
        tool.motion = Motion::Fixed;
    }
    assert_problems(&no_motion, &[]);
    no_motion.forming.end_time = None;
    assert_problems(&no_motion, &[("/forming/end_time", K::EndTimeRequired)]);

    let mut no_tools_no_end = example();
    no_tools_no_end.tools.clear();
    no_tools_no_end.forming.end_time = None;
    assert_problems(
        &no_tools_no_end,
        &[
            ("/tools", K::NoTools),
            ("/forming/end_time", K::EndTimeRequired),
        ],
    );

    for value in [0.0, -0.0, -0.012, NAN, -INF, INF] {
        let mut project = example();
        project.forming.end_time = Some(value);
        let kind = broken(value, |end_time| K::EndTimeNotPositive { end_time });
        assert_problems(&project, &[("/forming/end_time", kind)]);
    }
}

/// Without an end time, the end of the last motion is checked like a given end time, and a
/// motion that breaks a rule leaves no second problem at the end time.
#[test]
fn missing_end_time_follows_the_motions() {
    let mut project = example();
    project.forming.end_time = None;
    assert_problems(&project, &[]);
    assert_eq!(project.end_time(), Some(20.0 / 2000.0 + 0.001));

    prescribed(&mut project, 0).speed = 0.0;
    assert_problems(
        &project,
        &[("/tools/0/motion/speed", K::SpeedNotPositive { speed: 0.0 })],
    );
    assert_eq!(project.end_time(), None);

    // The largest values: the end of a valid motion that overflows is not finite.
    let mut huge = example();
    huge.forming.end_time = None;
    *prescribed(&mut huge, 0) = PrescribedMotion {
        axis: [0.0, 0.0, 1.0],
        stroke: 1e300,
        speed: 1e-300,
        ramp_time: 0.0,
    };
    assert_problems(&huge, &[("/forming/end_time", K::NotFinite { value: INF })]);
}

/// Verifies FS-101 AC #8 without an end time: a motion whose stroke, speed or ramp time
/// breaks a rule has no end, so the end time stays `None` and the one problem is at the
/// motion, also after writing the project and reading it back.
#[test]
fn broken_motion_timing_leaves_no_end_time_and_one_problem() {
    let cases = [
        (
            0.0,
            2000.0,
            1e-3,
            "stroke",
            K::StrokeNotPositive { stroke: 0.0 },
        ),
        (
            20.0,
            -2000.0,
            1e-3,
            "speed",
            K::SpeedNotPositive { speed: -2000.0 },
        ),
        (
            20.0,
            2000.0,
            -1e-3,
            "ramp_time",
            K::RampTimeNegative { ramp_time: -1e-3 },
        ),
        // S/V + tr = 0.01 - 0.02 s: used as an end time, it would give a second problem.
        (
            20.0,
            2000.0,
            -0.02,
            "ramp_time",
            K::RampTimeNegative { ramp_time: -0.02 },
        ),
        // S < V·tr: S/V + tr = 0.0015 s would look like a valid end time.
        (
            1.0,
            2000.0,
            1e-3,
            "ramp_time",
            K::StrokeShorterThanRamps {
                stroke: 1.0,
                speed: 2000.0,
                ramp_time: 1e-3,
            },
        ),
    ];
    for (stroke, speed, ramp_time, field, kind) in cases {
        let mut project = example();
        project.forming.end_time = None;
        *prescribed(&mut project, 0) = PrescribedMotion {
            axis: [0.0, 0.0, 1.0],
            stroke,
            speed,
            ramp_time,
        };
        let path = format!("/tools/0/motion/{field}");
        let expected = [(path.as_str(), kind)];
        assert_eq!(project.end_time(), None, "{path}");
        assert_problems(&project, &expected);

        let written = project.to_json();
        assert!(!written.contains("end_time"), "{written}");
        let reread = Project::from_json(&written).expect("the project reads");
        assert_eq!(reread.forming.end_time, None, "{path}");
        assert_eq!(reread.end_time(), None, "{path}");
        assert_problems(&reread, &expected);
    }
}

/// Verifies FS-101 AC #7: time-step factors 0 and 1.01, NIP 2 and 10, a negative hourglass
/// coefficient and 0 output states give one problem each.
#[test]
fn forming_settings_out_of_range_give_one_problem_each() {
    for value in [0.0, -0.9, 1.01, 1.000_000_000_000_000_2, NAN, INF] {
        let mut project = example();
        project.forming.time_step_factor = value;
        let kind = broken(value, |factor| K::TimeStepFactorOutOfRange { factor });
        assert_problems(&project, &[("/forming/time_step_factor", kind)]);
    }
    for count in [0, 2, 10, u32::MAX] {
        let mut project = example();
        project.forming.thickness_integration_points = count;
        assert_problems(
            &project,
            &[(
                "/forming/thickness_integration_points",
                K::IntegrationPointsOutOfRange { count },
            )],
        );
    }
    for field in ["membrane", "bending", "transverse"] {
        // 0.10000000000000002 is the f64 after 0.1.
        for value in [
            -0.01,
            -0.0,
            0.0,
            0.100_000_000_000_000_02,
            0.5,
            5.0,
            NAN,
            -INF,
        ] {
            let mut project = example();
            let hourglass = &mut project.forming.hourglass;
            *(match field {
                "membrane" => &mut hourglass.membrane,
                "bending" => &mut hourglass.bending,
                _ => &mut hourglass.transverse,
            }) = value;
            let kind = broken(value, |value| K::HourglassCoefficientOutOfRange { value });
            assert_problems(&project, &[(&format!("/forming/hourglass/{field}"), kind)]);
        }
    }
    let mut project = example();
    project.forming.output_states = 0;
    assert_problems(&project, &[("/forming/output_states", K::NoOutputStates)]);
}

#[test]
fn forming_settings_at_the_edges_of_their_ranges_are_valid() {
    for (factor, nip, coefficient, states) in [
        (1.0, 3, 0.1, 1),
        (5e-324, 9, 5e-324, u32::MAX),
        (0.9, 7, 0.01, 20),
    ] {
        let mut project = example();
        project.forming.time_step_factor = factor;
        project.forming.thickness_integration_points = nip;
        project.forming.hourglass.membrane = coefficient;
        project.forming.hourglass.bending = coefficient;
        project.forming.hourglass.transverse = coefficient;
        project.forming.output_states = states;
        assert_problems(&project, &[]);
    }
}

// --- Every rule together, in document order (FS-101 AC #8) ---

/// A rectangle, a table, broken tools and broken settings: one invalid value per field.
fn project_a() -> (Project, Vec<(&'static str, ProblemKind, &'static str)>) {
    let mut project = example();
    project.blank.shape = BlankShape::Rectangle {
        corner: [NAN, 0.0],
        width: 0.0,
        height: -1.0,
    };
    project.blank.z = INF;
    project.blank.thickness = 0.0;
    project.blank.element_size = -2.0;
    project.material.density = 0.0;
    project.material.youngs_modulus = -207000.0;
    project.material.poissons_ratio = 0.5;
    // The table's problems alternate between the columns, so checking all the strains
    // before all the stresses gives the wrong order.
    project.material.hardening = table(&[(0.001, 300.0), (0.05, 0.0), (0.05, 330.0), (0.2, 320.0)]);
    *prescribed(&mut project, 0) = PrescribedMotion {
        axis: [0.0; 3],
        stroke: 0.0,
        speed: 0.0,
        ramp_time: -1e-3,
    };
    // Tool 2 has motion problems too, so checking a tool's motion before its name gives the
    // wrong order.
    project.tools[2].name = "Dome punch".to_owned();
    *prescribed(&mut project, 2) = PrescribedMotion {
        axis: [0.0, -INF, 0.0],
        stroke: 1.0,
        speed: 2000.0,
        ramp_time: 1e-3,
    };
    project.forming.end_time = Some(0.0);
    project.forming.time_step_factor = 1.01;
    project.forming.thickness_integration_points = 10;
    project.forming.hourglass.membrane = -0.01;
    project.forming.hourglass.bending = 0.2;
    project.forming.hourglass.transverse = NAN;
    project.forming.output_states = 0;
    let expected = vec![
        (
            "/blank/shape/corner/0",
            K::NotFinite { value: NAN },
            "corner",
        ),
        (
            "/blank/shape/width",
            K::BlankSizeNotPositive { size: 0.0 },
            "width",
        ),
        (
            "/blank/shape/height",
            K::BlankSizeNotPositive { size: -1.0 },
            "height",
        ),
        ("/blank/z", K::NotFinite { value: INF }, "plane"),
        (
            "/blank/thickness",
            K::ThicknessNotPositive { thickness: 0.0 },
            "thickness",
        ),
        (
            "/blank/element_size",
            K::ElementSizeNotPositive { size: -2.0 },
            "element size",
        ),
        (
            "/material/density",
            K::DensityNotPositive { density: 0.0 },
            "density",
        ),
        (
            "/material/youngs_modulus",
            K::YoungsModulusNotPositive { modulus: -207000.0 },
            "Young's modulus",
        ),
        (
            "/material/poissons_ratio",
            K::PoissonsRatioOutOfRange { ratio: 0.5 },
            "Poisson's ratio",
        ),
        (
            "/material/hardening/points/0/0",
            K::FirstPlasticStrainNotZero { strain: 0.001 },
            "plastic strain",
        ),
        (
            "/material/hardening/points/1/1",
            K::YieldStressNotPositive { stress: 0.0 },
            "yield stress",
        ),
        (
            "/material/hardening/points/2/0",
            K::PlasticStrainNotIncreasing {
                strain: 0.05,
                previous: 0.05,
            },
            "plastic strain",
        ),
        (
            "/material/hardening/points/3/1",
            K::YieldStressDecreasing {
                stress: 320.0,
                previous: 330.0,
            },
            "yield stress",
        ),
        ("/tools/0/motion/axis", K::ZeroAxis, "axis"),
        (
            "/tools/0/motion/stroke",
            K::StrokeNotPositive { stroke: 0.0 },
            "stroke",
        ),
        (
            "/tools/0/motion/speed",
            K::SpeedNotPositive { speed: 0.0 },
            "speed",
        ),
        (
            "/tools/0/motion/ramp_time",
            K::RampTimeNegative { ramp_time: -1e-3 },
            "ramp time",
        ),
        (
            "/tools/2/name",
            K::DuplicateToolName {
                name: "Dome punch".to_owned(),
                first: 0,
            },
            "name",
        ),
        (
            "/tools/2/motion/axis/1",
            K::NotFinite { value: -INF },
            "axis",
        ),
        (
            "/tools/2/motion/ramp_time",
            K::StrokeShorterThanRamps {
                stroke: 1.0,
                speed: 2000.0,
                ramp_time: 1e-3,
            },
            "ramp",
        ),
        (
            "/forming/end_time",
            K::EndTimeNotPositive { end_time: 0.0 },
            "end time",
        ),
        (
            "/forming/time_step_factor",
            K::TimeStepFactorOutOfRange { factor: 1.01 },
            "time-step factor",
        ),
        (
            "/forming/thickness_integration_points",
            K::IntegrationPointsOutOfRange { count: 10 },
            "integration points",
        ),
        (
            "/forming/hourglass/membrane",
            K::HourglassCoefficientOutOfRange { value: -0.01 },
            "membrane",
        ),
        (
            "/forming/hourglass/bending",
            K::HourglassCoefficientOutOfRange { value: 0.2 },
            "bending",
        ),
        (
            "/forming/hourglass/transverse",
            K::NotFinite { value: NAN },
            "transverse",
        ),
        ("/forming/output_states", K::NoOutputStates, "output states"),
    ];
    (project, expected)
}

/// A circle, Swift hardening, no tools and no end time.
fn project_b() -> (Project, Vec<(&'static str, ProblemKind, &'static str)>) {
    let mut project = example();
    project.blank.shape = BlankShape::Circle {
        centre: [0.0, -INF],
        radius: -50.0,
    };
    project.blank.thickness = NAN;
    project.blank.element_size = 0.0;
    project.material.density = -7.85e-9;
    project.material.youngs_modulus = 0.0;
    project.material.poissons_ratio = -0.1;
    project.material.hardening = Hardening::Swift {
        k: 0.0,
        eps0: -0.01,
        n: 1.0,
    };
    project.tools.clear();
    project.forming.end_time = None;
    project.forming.time_step_factor = 0.0;
    project.forming.thickness_integration_points = 2;
    project.forming.hourglass.membrane = 0.0;
    project.forming.hourglass.transverse = 0.1;
    project.forming.output_states = 1;
    let expected = vec![
        (
            "/blank/shape/centre/1",
            K::NotFinite { value: -INF },
            "centre",
        ),
        (
            "/blank/shape/radius",
            K::BlankSizeNotPositive { size: -50.0 },
            "radius",
        ),
        ("/blank/thickness", K::NotFinite { value: NAN }, "thickness"),
        (
            "/blank/element_size",
            K::ElementSizeNotPositive { size: 0.0 },
            "element size",
        ),
        (
            "/material/density",
            K::DensityNotPositive { density: -7.85e-9 },
            "density",
        ),
        (
            "/material/youngs_modulus",
            K::YoungsModulusNotPositive { modulus: 0.0 },
            "Young's modulus",
        ),
        (
            "/material/poissons_ratio",
            K::PoissonsRatioOutOfRange { ratio: -0.1 },
            "Poisson's ratio",
        ),
        (
            "/material/hardening/k",
            K::SwiftKNotPositive { k: 0.0 },
            "K",
        ),
        (
            "/material/hardening/eps0",
            K::SwiftEps0NotPositive { eps0: -0.01 },
            "ε0",
        ),
        (
            "/material/hardening/n",
            K::SwiftExponentOutOfRange { n: 1.0 },
            "exponent n",
        ),
        ("/tools", K::NoTools, "tools"),
        ("/forming/end_time", K::EndTimeRequired, "end time"),
        (
            "/forming/time_step_factor",
            K::TimeStepFactorOutOfRange { factor: 0.0 },
            "time-step factor",
        ),
        (
            "/forming/thickness_integration_points",
            K::IntegrationPointsOutOfRange { count: 2 },
            "integration points",
        ),
        (
            "/forming/hourglass/membrane",
            K::HourglassCoefficientOutOfRange { value: 0.0 },
            "membrane",
        ),
    ];
    (project, expected)
}

/// A table of one point that breaks the point's rules too.
fn project_c() -> (Project, Vec<(&'static str, ProblemKind, &'static str)>) {
    let mut project = example();
    project.material.hardening = table(&[(0.001, 0.0)]);
    let expected = vec![
        (
            "/material/hardening/points",
            K::TooFewTablePoints { count: 1 },
            "hardening table",
        ),
        (
            "/material/hardening/points/0/0",
            K::FirstPlasticStrainNotZero { strain: 0.001 },
            "plastic strain",
        ),
        (
            "/material/hardening/points/0/1",
            K::YieldStressNotPositive { stress: 0.0 },
            "yield stress",
        ),
    ];
    (project, expected)
}

type Case = (Project, Vec<(&'static str, ProblemKind, &'static str)>);

fn combined() -> [Case; 3] {
    [project_a(), project_b(), project_c()]
}

/// The rule's name and the values it carries, as text. The match is exhaustive, so a new
/// rule does not compile until this test covers it.
fn rule(kind: &ProblemKind) -> (&'static str, Vec<String>) {
    let f = |x: &f64| format!("{x:?}");
    match kind {
        K::NotFinite { value } => ("NotFinite", vec![f(value)]),
        K::ThicknessNotPositive { thickness } => ("ThicknessNotPositive", vec![f(thickness)]),
        K::ElementSizeNotPositive { size } => ("ElementSizeNotPositive", vec![f(size)]),
        K::BlankSizeNotPositive { size } => ("BlankSizeNotPositive", vec![f(size)]),
        K::DensityNotPositive { density } => ("DensityNotPositive", vec![f(density)]),
        K::YoungsModulusNotPositive { modulus } => ("YoungsModulusNotPositive", vec![f(modulus)]),
        K::PoissonsRatioOutOfRange { ratio } => ("PoissonsRatioOutOfRange", vec![f(ratio)]),
        K::TooFewTablePoints { count } => ("TooFewTablePoints", vec![count.to_string()]),
        K::FirstPlasticStrainNotZero { strain } => ("FirstPlasticStrainNotZero", vec![f(strain)]),
        K::PlasticStrainNotIncreasing { strain, previous } => {
            ("PlasticStrainNotIncreasing", vec![f(strain), f(previous)])
        }
        K::YieldStressNotPositive { stress } => ("YieldStressNotPositive", vec![f(stress)]),
        K::YieldStressDecreasing { stress, previous } => {
            ("YieldStressDecreasing", vec![f(stress), f(previous)])
        }
        K::SwiftKNotPositive { k } => ("SwiftKNotPositive", vec![f(k)]),
        K::SwiftEps0NotPositive { eps0 } => ("SwiftEps0NotPositive", vec![f(eps0)]),
        K::SwiftExponentOutOfRange { n } => ("SwiftExponentOutOfRange", vec![f(n)]),
        K::NoTools => ("NoTools", vec![]),
        K::DuplicateToolName { name, first } => (
            "DuplicateToolName",
            vec![format!("\"{name}\""), format!("/tools/{first}")],
        ),
        K::ZeroAxis => ("ZeroAxis", vec![]),
        K::StrokeNotPositive { stroke } => ("StrokeNotPositive", vec![f(stroke)]),
        K::SpeedNotPositive { speed } => ("SpeedNotPositive", vec![f(speed)]),
        K::RampTimeNegative { ramp_time } => ("RampTimeNegative", vec![f(ramp_time)]),
        K::StrokeShorterThanRamps {
            stroke,
            speed,
            ramp_time,
        } => (
            "StrokeShorterThanRamps",
            vec![f(stroke), f(speed), f(ramp_time)],
        ),
        K::EndTimeRequired => ("EndTimeRequired", vec![]),
        K::EndTimeNotPositive { end_time } => ("EndTimeNotPositive", vec![f(end_time)]),
        K::TimeStepFactorOutOfRange { factor } => ("TimeStepFactorOutOfRange", vec![f(factor)]),
        K::IntegrationPointsOutOfRange { count } => {
            ("IntegrationPointsOutOfRange", vec![count.to_string()])
        }
        K::HourglassCoefficientOutOfRange { value } => {
            ("HourglassCoefficientOutOfRange", vec![f(value)])
        }
        K::NoOutputStates => ("NoOutputStates", vec![]),
    }
}

/// Every rule's name, as `rule` gives it.
const RULES: [&str; 28] = [
    "NotFinite",
    "ThicknessNotPositive",
    "ElementSizeNotPositive",
    "BlankSizeNotPositive",
    "DensityNotPositive",
    "YoungsModulusNotPositive",
    "PoissonsRatioOutOfRange",
    "TooFewTablePoints",
    "FirstPlasticStrainNotZero",
    "PlasticStrainNotIncreasing",
    "YieldStressNotPositive",
    "YieldStressDecreasing",
    "SwiftKNotPositive",
    "SwiftEps0NotPositive",
    "SwiftExponentOutOfRange",
    "NoTools",
    "DuplicateToolName",
    "ZeroAxis",
    "StrokeNotPositive",
    "SpeedNotPositive",
    "RampTimeNegative",
    "StrokeShorterThanRamps",
    "EndTimeRequired",
    "EndTimeNotPositive",
    "TimeStepFactorOutOfRange",
    "IntegrationPointsOutOfRange",
    "HourglassCoefficientOutOfRange",
    "NoOutputStates",
];

/// Verifies FS-101 AC #8: projects holding as many invalid cases as can coexist, together
/// covering every rule, give every problem in document order; the example gives none.
#[test]
fn combined_invalid_projects_give_every_problem_in_document_order() {
    let mut covered = BTreeSet::new();
    for (project, expected) in combined() {
        let expected: Vec<(&str, ProblemKind)> = expected
            .into_iter()
            .map(|(path, kind, _)| (path, kind))
            .collect();
        assert_problems(&project, &expected);
        covered.extend(expected.iter().map(|(_, kind)| rule(kind).0));
    }
    assert_eq!(covered, BTreeSet::from(RULES));
    assert_problems(&example(), &[]);
}

/// Verifies FS-101 AC #9: every problem's Display gives the path, names the field, gives the
/// cause with the values involved, and a fix, in English.
#[test]
fn every_message_names_the_field_and_gives_cause_and_fix() {
    for (project, expected) in combined() {
        for (problem, (_, _, field)) in project.validate().iter().zip(expected) {
            let message = problem.to_string();
            let Some((cause, fix)) = message.split_once(". Fix: ") else {
                panic!("no fix in {message}")
            };
            let cause = cause
                .strip_prefix(&format!("{}: ", problem.path))
                .unwrap_or_else(|| panic!("{message} does not start with its path"));
            assert!(cause.contains(field), "{message} does not name {field}");
            for value in rule(&problem.kind).1 {
                assert!(cause.contains(&value), "{message} does not give {value}");
            }
            assert!(fix.len() > 10, "{message} has no fix");
            assert!(!fix.contains("Fix:"), "{message}");
        }
    }
}

/// The two messages of a shared rule name different fields.
#[test]
fn shared_rules_name_their_own_field() {
    let (project, _) = project_a();
    let messages: Vec<String> = project.validate().iter().map(ToString::to_string).collect();
    let width = messages
        .iter()
        .find(|m| m.starts_with("/blank/shape/width"))
        .unwrap();
    let height = messages
        .iter()
        .find(|m| m.starts_with("/blank/shape/height"))
        .unwrap();
    assert!(
        width.contains("width") && !width.contains("height"),
        "{width}"
    );
    assert!(
        height.contains("height") && !height.contains("width"),
        "{height}"
    );
}

// --- Roles (FS-101 AC #10) ---

/// Verifies R-GEO-05 (FS-101 AC #10): giving the tools reversed names, swapping their STL
/// file names and naming a die "punch" changes no role and no validation result.
#[test]
fn roles_come_only_from_the_role_field() {
    let rename = |value: &mut serde_json::Value| {
        let names: Vec<serde_json::Value> =
            (0..3).map(|i| value["tools"][i]["name"].clone()).collect();
        for (i, name) in names.into_iter().rev().enumerate() {
            value["tools"][i]["name"] = name;
        }
        let punch_file = value["tools"][0]["geometry"]["file"].clone();
        value["tools"][0]["geometry"]["file"] = value["tools"][1]["geometry"]["file"].clone();
        value["tools"][1]["geometry"]["file"] = punch_file;
        value["tools"][1]["name"] = json!("punch");
    };
    let roles = |project: &Project| project.tools.iter().map(|t| t.role).collect::<Vec<_>>();

    let original = example();
    let renamed = Project::from_json(&edited(rename)).expect("the renamed example reads");
    assert_eq!(
        renamed
            .tools
            .iter()
            .map(|t| t.name.as_str())
            .collect::<Vec<_>>(),
        ["Blankholder", "punch", "Dome punch"]
    );
    assert_eq!(roles(&renamed), [Role::Punch, Role::Die, Role::Blankholder]);
    assert_eq!(roles(&renamed), roles(&original));
    assert_eq!(renamed.validate(), original.validate());
    assert_eq!(renamed.to_json().matches("\"role\": \"die\"").count(), 1);

    // The same with an invalid project: the problems stay the same.
    let broken = |value: &mut serde_json::Value| {
        value["tools"][0]["motion"]["stroke"] = json!(0.0);
        value["tools"][1]["motion"] = json!({"type": "prescribed", "axis": [0, 0, 0], "stroke": 5});
        value["material"]["poissons_ratio"] = json!(0.5);
    };
    let invalid = Project::from_json(&edited(broken)).expect("reads");
    let invalid_renamed = Project::from_json(&edited(|value| {
        broken(value);
        rename(value);
    }))
    .expect("reads");
    assert_eq!(roles(&invalid_renamed), roles(&invalid));
    assert!(!invalid.validate().is_empty());
    assert_eq!(invalid_renamed.validate(), invalid.validate());
}

// --- Motions ---

/// The axis is normalised: its length does not matter (ADR-0009).
#[test]
fn unit_axis_normalises_any_non_zero_axis() {
    let unit = |axis: [f64; 3]| {
        PrescribedMotion {
            axis,
            stroke: 1.0,
            speed: 1.0,
            ramp_time: 0.0,
        }
        .unit_axis()
    };
    let exact = [
        ([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]),
        ([0.0, 0.0, 2.0], [0.0, 0.0, 1.0]),
        ([0.0, -5.0, 0.0], [0.0, -1.0, 0.0]),
        ([1e-310, 0.0, 0.0], [1.0, 0.0, 0.0]),
        ([0.0, 0.0, -1e300], [0.0, 0.0, -1.0]),
        ([3.0, 0.0, 4.0], [0.6, 0.0, 0.8]),
        ([3e-320, 0.0, 4e-320], [0.6, 0.0, 0.8]),
        ([3e300, 0.0, -4e300], [0.6, 0.0, -0.8]),
    ];
    for (axis, expected) in exact {
        let got = unit(axis).unwrap_or_else(|| panic!("{axis:?} has a direction"));
        assert_eq!([got.x, got.y, got.z], expected, "{axis:?}");
    }
    let half = std::f64::consts::FRAC_1_SQRT_2;
    for axis in [
        [1e300, 0.0, 1e300],
        [5e-324, 5e-324, 0.0],
        [-7.0, -7.0, 0.0],
    ] {
        let got = unit(axis).expect("has a direction");
        let expected = [
            half.copysign(axis[0]),
            if axis[1] == 0.0 {
                0.0
            } else {
                half.copysign(axis[1])
            },
            if axis[2] == 0.0 {
                0.0
            } else {
                half.copysign(axis[2])
            },
        ];
        for (g, e) in [got.x, got.y, got.z].into_iter().zip(expected) {
            assert!((g - e).abs() <= 2e-16, "{axis:?}: {got:?}");
        }
        assert!((got.norm() - 1.0).abs() <= 2.3e-16, "{axis:?}: {got:?}");
    }
    for axis in [
        [0.0; 3],
        [-0.0, 0.0, -0.0],
        [NAN, 0.0, 1.0],
        [0.0, INF, 0.0],
        [1.0, 0.0, -INF],
    ] {
        assert_eq!(unit(axis), None, "{axis:?}");
    }
}

/// T = S/V + tr (explicit.md#tool-motion): S 30 mm, V 2000 mm/s and tr 5 ms end at 20 ms.
#[test]
fn motion_ends_at_stroke_over_speed_plus_ramp_time() {
    let end = |stroke, speed, ramp_time| {
        PrescribedMotion {
            axis: [0.0, 0.0, 1.0],
            stroke,
            speed,
            ramp_time,
        }
        .end()
    };
    assert!((end(30.0, 2000.0, 5e-3) - 0.020).abs() <= 1e-15 * 0.020);
    assert_eq!(end(30.0, 2000.0, 0.0), 30.0 / 2000.0);
    assert_eq!(end(10.0, 2000.0, 5e-3), 10.0 / 2000.0 + 5e-3);
}

/// The end time given wins; without one, the largest motion end, wherever it is.
#[test]
fn end_time_is_the_given_one_or_the_largest_motion_end() {
    let mut project = example();
    assert_eq!(project.end_time(), Some(0.012));
    project.forming.end_time = None;
    // The punch ends at 20/2000 + 0.001 s, the blankholder at 2/1000 + 0.0005 s.
    assert_eq!(project.end_time(), Some(20.0 / 2000.0 + 0.001));
    *prescribed(&mut project, 2) = PrescribedMotion {
        axis: [0.0, 0.0, -1.0],
        stroke: 50.0,
        speed: 2000.0,
        ramp_time: 0.002,
    };
    assert_eq!(project.end_time(), Some(50.0 / 2000.0 + 0.002));
    for tool in &mut project.tools {
        tool.motion = Motion::Fixed;
    }
    assert_eq!(project.end_time(), None);
}

#[test]
fn problems_are_independent_of_tool_names_in_paths() {
    let (project, _) = project_a();
    for problem in project.validate() {
        assert!(!problem.path.contains("punch"), "{}", problem.path);
        assert!(!problem.path.contains(' '), "{}", problem.path);
    }
}

#[test]
fn problem_lists_are_equal_for_equal_projects() {
    let first: Vec<Problem> = project_b().0.validate();
    let second: Vec<Problem> = project_b().0.validate();
    assert_eq!(first.len(), second.len());
    for (a, b) in first.iter().zip(&second) {
        assert_eq!(a.path, b.path);
        assert!(same_kind(&a.kind, &b.kind));
    }
}
