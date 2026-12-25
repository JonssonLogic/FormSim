//! formsim-model's errors: reading the project file (ReadError, with Expected and Choice) and
//! the rules of a project (ProblemKind).

use std::path::Path;

use formsim_model::{
    Choice, Expected, Forming, Hourglass, PrescribedMotion, Problem, ProblemKind, Project,
    ReadError,
};

use super::one_of;
use crate::diagnostic::Diagnostic;
use crate::strings::{Num, api};

/// A project file that could not be read, at `file`.
pub(crate) fn read_error(error: &ReadError, file: &Path) -> Diagnostic {
    use ReadError as R;
    let (format, version) = (Project::FORMAT, Project::VERSION);
    let diagnostic = match error {
        R::Syntax {
            line,
            column,
            message,
        } => Diagnostic::error(
            api::READ_SYNTAX,
            &[("message", message), ("line", line), ("column", column)],
        )
        .at_line(*line, Some(*column)),
        R::UnknownFormat { found: Some(found) } => Diagnostic::error(
            api::READ_UNKNOWN_FORMAT,
            &[("found", found), ("format", &format), ("version", &version)],
        )
        .at_field("/format"),
        R::UnknownFormat { found: None } => Diagnostic::error(
            api::READ_MISSING_FORMAT,
            &[("format", &format), ("version", &version)],
        )
        .at_field(""),
        R::UnsupportedVersion { found: Some(found) } => Diagnostic::error(
            api::READ_UNSUPPORTED_VERSION,
            &[("found", found), ("version", &version)],
        )
        .at_field("/version"),
        R::UnsupportedVersion { found: None } => {
            Diagnostic::error(api::READ_MISSING_VERSION, &[("version", &version)]).at_field("")
        }
        R::UnknownField { path } => {
            Diagnostic::error(api::READ_UNKNOWN_FIELD, &[("version", &version)]).at_field(path)
        }
        R::FieldOfAnotherKind {
            path,
            choice,
            kind,
            field,
            kinds,
        } => Diagnostic::error(
            api::READ_FIELD_OF_ANOTHER_KIND,
            &[
                ("kind", kind),
                ("choice", &choice_name(*choice)),
                ("field", field),
                ("kinds", &one_of(kinds)),
            ],
        )
        .at_field(path),
        R::DuplicateField { path } => {
            Diagnostic::error(api::READ_DUPLICATE_FIELD, &[]).at_field(path)
        }
        R::MissingField { path } => Diagnostic::error(api::READ_MISSING_FIELD, &[]).at_field(path),
        R::WrongType {
            path,
            expected,
            found,
        } => {
            let place = if path.is_empty() {
                api::PLACE_DOCUMENT
            } else {
                api::PLACE_VALUE
            };
            Diagnostic::error(
                api::READ_WRONG_TYPE,
                &[
                    ("place", &place.render(&[])),
                    ("found", found),
                    ("expected", &expected_text(expected)),
                ],
            )
            .at_field(path)
        }
    };
    diagnostic.in_file(file)
}

/// What a value must be, in words.
fn expected_text(expected: &Expected) -> String {
    match expected {
        Expected::Object => api::EXPECTED_OBJECT.render(&[]),
        Expected::Array => api::EXPECTED_ARRAY.render(&[]),
        Expected::Number => api::EXPECTED_NUMBER.render(&[]),
        Expected::Count => api::EXPECTED_COUNT.render(&[]),
        Expected::String => api::EXPECTED_STRING.render(&[]),
        Expected::Bool => api::EXPECTED_BOOL.render(&[]),
        Expected::Numbers(count) => api::EXPECTED_NUMBERS.render(&[("count", count)]),
        Expected::OneOf(names) => one_of(names),
        Expected::NumberOr(names) => api::EXPECTED_NUMBER_OR.render(&[("names", &one_of(names))]),
    }
}

/// The name of the choice that a `type` field makes.
fn choice_name(choice: Choice) -> String {
    match choice {
        Choice::Shape => api::CHOICE_SHAPE,
        Choice::YieldFunction => api::CHOICE_YIELD_FUNCTION,
        Choice::Hardening => api::CHOICE_HARDENING,
        Choice::Geometry => api::CHOICE_GEOMETRY,
        Choice::Motion => api::CHOICE_MOTION,
    }
    .render(&[])
}

/// A problem that `Project::validate` found, at its field.
pub(crate) fn problem(problem: &Problem) -> Diagnostic {
    use ProblemKind as K;
    let path = problem.path.as_str();
    let error = Diagnostic::error;
    let diagnostic = match &problem.kind {
        K::NotFinite { value } => error(api::PROBLEM_NOT_FINITE, &[("value", &Num(*value))]),
        K::ThicknessNotPositive { thickness } => error(
            api::PROBLEM_THICKNESS_NOT_POSITIVE,
            &[("thickness", &Num(*thickness))],
        ),
        K::ElementSizeNotPositive { size } => error(
            api::PROBLEM_ELEMENT_SIZE_NOT_POSITIVE,
            &[("size", &Num(*size))],
        ),
        K::BlankSizeNotPositive { size } => error(
            api::PROBLEM_BLANK_SIZE_NOT_POSITIVE,
            &[("name", &blank_size_name(path)), ("size", &Num(*size))],
        ),
        K::DensityNotPositive { density } => error(
            api::PROBLEM_DENSITY_NOT_POSITIVE,
            &[("density", &Num(*density))],
        ),
        K::YoungsModulusNotPositive { modulus } => error(
            api::PROBLEM_YOUNGS_MODULUS_NOT_POSITIVE,
            &[("modulus", &Num(*modulus))],
        ),
        K::PoissonsRatioOutOfRange { ratio } => error(
            api::PROBLEM_POISSONS_RATIO_OUT_OF_RANGE,
            &[("ratio", &Num(*ratio))],
        ),
        K::TooFewTablePoints { count } => {
            error(api::PROBLEM_TOO_FEW_TABLE_POINTS, &[("count", count)])
        }
        K::FirstPlasticStrainNotZero { strain } => error(
            api::PROBLEM_FIRST_PLASTIC_STRAIN_NOT_ZERO,
            &[("strain", &Num(*strain))],
        ),
        K::PlasticStrainNotIncreasing { strain, previous } => error(
            api::PROBLEM_PLASTIC_STRAIN_NOT_INCREASING,
            &[("strain", &Num(*strain)), ("previous", &Num(*previous))],
        ),
        K::YieldStressNotPositive { stress } => error(
            api::PROBLEM_YIELD_STRESS_NOT_POSITIVE,
            &[("stress", &Num(*stress))],
        ),
        K::YieldStressDecreasing { stress, previous } => error(
            api::PROBLEM_YIELD_STRESS_DECREASING,
            &[("stress", &Num(*stress)), ("previous", &Num(*previous))],
        ),
        K::SwiftKNotPositive { k } => error(api::PROBLEM_SWIFT_K_NOT_POSITIVE, &[("k", &Num(*k))]),
        K::SwiftEps0NotPositive { eps0 } => error(
            api::PROBLEM_SWIFT_EPS0_NOT_POSITIVE,
            &[("eps0", &Num(*eps0))],
        ),
        K::SwiftExponentOutOfRange { n } => {
            error(api::PROBLEM_SWIFT_EXPONENT_OUT_OF_RANGE, &[("n", &Num(*n))])
        }
        K::NoTools => error(api::PROBLEM_NO_TOOLS, &[]),
        K::DuplicateToolName { name, first } => error(
            api::PROBLEM_DUPLICATE_TOOL_NAME,
            &[("name", name), ("first", first)],
        ),
        K::ZeroAxis => error(api::PROBLEM_ZERO_AXIS, &[]),
        K::StrokeNotPositive { stroke } => error(
            api::PROBLEM_STROKE_NOT_POSITIVE,
            &[("stroke", &Num(*stroke))],
        ),
        K::SpeedNotPositive { speed } => error(
            api::PROBLEM_SPEED_NOT_POSITIVE,
            &[
                ("speed", &Num(*speed)),
                ("default", &Num(PrescribedMotion::DEFAULT_SPEED)),
            ],
        ),
        K::RampTimeNegative { ramp_time } => error(
            api::PROBLEM_RAMP_TIME_NEGATIVE,
            &[
                ("ramp_time", &Num(*ramp_time)),
                ("default", &Num(PrescribedMotion::DEFAULT_RAMP_TIME)),
            ],
        ),
        K::StrokeShorterThanRamps {
            stroke,
            speed,
            ramp_time,
        } => error(
            api::PROBLEM_STROKE_SHORTER_THAN_RAMPS,
            &[
                ("stroke", &Num(*stroke)),
                ("speed", &Num(*speed)),
                ("ramp_time", &Num(*ramp_time)),
            ],
        ),
        K::MotionEndOutOfRange {
            stroke,
            speed,
            ramp_time,
            end,
        } => error(
            api::PROBLEM_MOTION_END_OUT_OF_RANGE,
            &[
                ("stroke", &Num(*stroke)),
                ("speed", &Num(*speed)),
                ("ramp_time", &Num(*ramp_time)),
                ("end", &Num(*end)),
            ],
        ),
        K::EndTimeRequired => error(api::PROBLEM_END_TIME_REQUIRED, &[]),
        K::EndTimeNotPositive { end_time } => error(
            api::PROBLEM_END_TIME_NOT_POSITIVE,
            &[("end_time", &Num(*end_time))],
        ),
        K::TimeStepFactorOutOfRange { factor } => error(
            api::PROBLEM_TIME_STEP_FACTOR_OUT_OF_RANGE,
            &[
                ("factor", &Num(*factor)),
                ("default", &Num(Forming::DEFAULT_TIME_STEP_FACTOR)),
            ],
        ),
        K::IntegrationPointsOutOfRange { count } => error(
            api::PROBLEM_INTEGRATION_POINTS_OUT_OF_RANGE,
            &[
                ("count", count),
                ("min", &Forming::MIN_THICKNESS_INTEGRATION_POINTS),
                ("max", &Forming::MAX_THICKNESS_INTEGRATION_POINTS),
                ("default", &Forming::DEFAULT_THICKNESS_INTEGRATION_POINTS),
            ],
        ),
        K::HourglassCoefficientOutOfRange { value } => error(
            api::PROBLEM_HOURGLASS_COEFFICIENT_OUT_OF_RANGE,
            &[
                ("name", &hourglass_name(path)),
                ("value", &Num(*value)),
                ("max", &Num(Hourglass::MAX_COEFFICIENT)),
                ("default", &Num(Hourglass::DEFAULT_COEFFICIENT)),
            ],
        ),
        K::NoOutputStates => error(
            api::PROBLEM_NO_OUTPUT_STATES,
            &[("default", &Forming::DEFAULT_OUTPUT_STATES)],
        ),
    };
    let diagnostic = diagnostic.at_field(path);
    match tool_index(path) {
        Some(tool) => diagnostic.of_tool(tool),
        None => diagnostic,
    }
}

/// The name of the blank's size at `path`: `/blank/shape/width`, `height` or `radius`; for
/// a field it does not know, "the value at" the field.
fn blank_size_name(path: &str) -> String {
    let entry = match path {
        "/blank/shape/width" => api::SIZE_WIDTH,
        "/blank/shape/height" => api::SIZE_HEIGHT,
        "/blank/shape/radius" => api::SIZE_RADIUS,
        other => return api::NAME_AT_FIELD.render(&[("field", &other)]),
    };
    entry.render(&[])
}

/// The name of the hourglass coefficient at `path`: `/forming/hourglass/membrane`, `bending`
/// or `transverse`; for a field it does not know, "the value at" the field.
fn hourglass_name(path: &str) -> String {
    let entry = match path {
        "/forming/hourglass/membrane" => api::HOURGLASS_MEMBRANE,
        "/forming/hourglass/bending" => api::HOURGLASS_BENDING,
        "/forming/hourglass/transverse" => api::HOURGLASS_TRANSVERSE,
        other => return api::NAME_AT_FIELD.render(&[("field", &other)]),
    };
    entry.render(&[])
}

/// The tool's index in a pointer `/tools/{i}/…`.
pub(crate) fn tool_index(path: &str) -> Option<usize> {
    path.strip_prefix("/tools/")?
        .split('/')
        .next()?
        .parse()
        .ok()
}
