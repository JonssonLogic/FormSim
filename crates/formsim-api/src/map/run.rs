//! formsim-explicit's run failures: ExplicitError and SetupError, with the CoreError,
//! ElementError, MaterialError and ContactError they carry, and the run's warnings.

use std::path::Path;

use formsim_contact::{ContactError, Penetration};
use formsim_core::error::CoreError;
use formsim_core::id::ToolId;
use formsim_element::ElementError;
use formsim_explicit::{ExplicitError, SetupError, StrokeRule, Warning};
use formsim_material::{MaterialError, TableRule};
use formsim_model::{Forming, Hourglass};

use super::{components, results_error, shown};
use crate::diagnostic::Diagnostic;
use crate::strings::{Num, api};

/// A failed run, or a setup that a run refuses. `tools` are the tools' names, in the order of
/// the setup's tools, and `results` the results file of the run, once it has one.
pub(crate) fn explicit_error(
    error: &ExplicitError,
    tools: &[String],
    results: Option<&Path>,
) -> Diagnostic {
    use ExplicitError as E;
    let error_at = Diagnostic::error;
    match error {
        E::InvalidStroke {
            length,
            speed,
            ramp,
            rule,
        } => error_at(
            api::RUN_INVALID_STROKE,
            &[
                ("length", &Num(*length)),
                ("speed", &Num(*speed)),
                ("ramp", &Num(*ramp)),
                ("rule", &stroke_rule(*rule)),
            ],
        ),
        E::InvalidAxis { axis } => error_at(api::RUN_INVALID_AXIS, &[("axis", &components(axis))]),
        E::Setup(error) => setup_error(error, tools),
        E::InitialPenetration {
            thickness,
            penetrations,
        } => initial_penetration(*thickness, penetrations, tools),
        E::Element { step, time, error } => element_error(error).in_step(*step, *time),
        E::ElementTimeStep {
            step,
            time,
            element,
            time_step,
        } => error_at(
            api::RUN_ELEMENT_TIME_STEP,
            &[("element", &element.0), ("time_step", &Num(*time_step))],
        )
        .at_element(element.0)
        .in_step(*step, *time),
        E::TimeStepCollapse {
            step,
            time,
            element,
            time_step,
            first,
        } => error_at(
            api::RUN_TIME_STEP_COLLAPSE,
            &[
                ("time_step", &Num(*time_step)),
                ("first", &Num(*first)),
                ("element", &element.0),
            ],
        )
        .at_element(element.0)
        .in_step(*step, *time),
        E::Contact { step, time, error } => contact_error(error, tools).in_step(*step, *time),
        E::Acceleration { step, time, node } => {
            error_at(api::RUN_ACCELERATION, &[("node", &node.0)])
                .at_node(node.0)
                .in_step(*step, *time)
        }
        E::Results(error) => results_error(error, results),
    }
}

/// The rule of a stroke that a motion breaks, in words.
fn stroke_rule(rule: StrokeRule) -> String {
    match rule {
        StrokeRule::LengthNotPositive => api::STROKE_LENGTH_NOT_POSITIVE,
        StrokeRule::SpeedNotPositive => api::STROKE_SPEED_NOT_POSITIVE,
        StrokeRule::RampNegative => api::STROKE_RAMP_NEGATIVE,
        StrokeRule::ShorterThanRamps => api::STROKE_SHORTER_THAN_RAMPS,
        StrokeRule::EndOutOfRange => api::STROKE_END_OUT_OF_RANGE,
    }
    .render(&[])
}

/// The tool's name, or its index if `tools` does not have it.
fn tool_name(tools: &[String], tool: usize) -> String {
    tools.get(tool).cloned().unwrap_or_else(|| tool.to_string())
}

/// Nodes that start inside a tool: per tool, those behind its surface, then those within
/// half the blank's thickness of it, as formsim-explicit groups them.
fn initial_penetration(
    thickness: f64,
    penetrations: &[Penetration],
    tools: &[String],
) -> Diagnostic {
    let half = 0.5 * thickness;
    let mut ids: Vec<ToolId> = penetrations.iter().map(|p| p.tool).collect();
    ids.sort_unstable();
    ids.dedup();
    let mut groups = Vec::new();
    for tool in ids {
        for behind in [true, false] {
            let group: Vec<&Penetration> = penetrations
                .iter()
                .filter(|p| p.tool == tool && (p.gap < -half) == behind)
                .collect();
            if group.is_empty() {
                continue;
            }
            let lowest = group.iter().map(|p| p.gap).fold(f64::INFINITY, f64::min);
            let nodes: Vec<String> = group.iter().map(|p| p.node.0.to_string()).collect();
            let (entry, limit) = if behind {
                (api::RUN_PENETRATION_BEHIND, -half)
            } else {
                (api::RUN_PENETRATION_NEAR, -0.01 * thickness)
            };
            groups.push(entry.render(&[
                ("tool", &tool_name(tools, tool.index())),
                ("nodes", &shown(&nodes)),
                ("gap", &Num(lowest)),
                ("limit", &Num(limit)),
            ]));
        }
    }
    let diagnostic = Diagnostic::error(
        api::RUN_INITIAL_PENETRATION,
        &[("groups", &groups.join("; "))],
    );
    match penetrations.first() {
        Some(first) => diagnostic.at_node(first.node.0).of_tool(first.tool.index()),
        None => diagnostic,
    }
}

/// A setup that formsim-explicit refuses before the first step.
pub(crate) fn setup_error(error: &SetupError, tools: &[String]) -> Diagnostic {
    use SetupError as S;
    let error_at = Diagnostic::error;
    match error {
        S::NoElements => error_at(api::SETUP_NO_ELEMENTS, &[]),
        S::NodeNotFinite { node } => {
            error_at(api::SETUP_NODE_NOT_FINITE, &[("node", &node.0)]).at_node(node.0)
        }
        S::ElementNodeOutOfRange {
            element,
            node,
            nodes,
        } => error_at(
            api::SETUP_ELEMENT_NODE_OUT_OF_RANGE,
            &[("element", &element.0), ("node", &node.0), ("nodes", nodes)],
        )
        .at_element(element.0),
        S::NodeWithoutElement { node } => {
            error_at(api::SETUP_NODE_WITHOUT_ELEMENT, &[("node", &node.0)]).at_node(node.0)
        }
        S::ElementDegenerate { element } => {
            error_at(api::SETUP_ELEMENT_DEGENERATE, &[("element", &element.0)])
                .at_element(element.0)
        }
        S::ElementInverted {
            element,
            corner,
            jacobian,
        } => error_at(
            api::SETUP_ELEMENT_INVERTED,
            &[
                ("element", &element.0),
                ("corner", corner),
                ("jacobian", &Num(*jacobian)),
            ],
        )
        .at_element(element.0),
        S::ElementTimeStep { element, time_step } => error_at(
            api::SETUP_ELEMENT_TIME_STEP,
            &[("element", &element.0), ("time_step", &Num(*time_step))],
        )
        .at_element(element.0),
        S::Thickness { value } => {
            error_at(api::SETUP_THICKNESS, &[("value", &Num(*value))]).at_field("/blank/thickness")
        }
        S::Density { value } => {
            error_at(api::SETUP_DENSITY, &[("value", &Num(*value))]).at_field("/material/density")
        }
        S::TimeStepFactor { value } => error_at(
            api::SETUP_TIME_STEP_FACTOR,
            &[
                ("value", &Num(*value)),
                ("default", &Num(Forming::DEFAULT_TIME_STEP_FACTOR)),
            ],
        )
        .at_field("/forming/time_step_factor"),
        S::EndTime { value } => {
            error_at(api::SETUP_END_TIME, &[("value", &Num(*value))]).at_field("/forming/end_time")
        }
        S::OutputTime {
            index,
            value,
            end_time,
        } => error_at(
            api::SETUP_OUTPUT_TIME,
            &[
                ("index", index),
                ("value", &Num(*value)),
                ("end_time", &Num(*end_time)),
            ],
        ),
        S::ClampOutOfRange { index, node, nodes } => error_at(
            api::SETUP_CLAMP_OUT_OF_RANGE,
            &[("index", index), ("node", &node.0), ("nodes", nodes)],
        )
        .at_node(node.0),
        S::ToolAxis { tool, axis } => error_at(
            api::SETUP_TOOL_AXIS,
            &[
                ("axis", &components(axis)),
                ("tool", &tool_name(tools, *tool)),
                ("length", &Num(axis.norm())),
            ],
        )
        .of_tool(*tool),
        S::FirstTimeStep {
            factor,
            smallest,
            time_step,
        } => error_at(
            api::SETUP_FIRST_TIME_STEP,
            &[
                ("factor", &Num(*factor)),
                ("smallest", &Num(*smallest)),
                ("time_step", &Num(*time_step)),
                ("default", &Num(Forming::DEFAULT_TIME_STEP_FACTOR)),
            ],
        )
        .at_field("/forming/time_step_factor"),
        S::InitialVelocityCount { found, nodes } => error_at(
            api::SETUP_INITIAL_VELOCITY_COUNT,
            &[("found", found), ("nodes", nodes)],
        ),
        S::InitialVelocity { node } => {
            error_at(api::SETUP_INITIAL_VELOCITY, &[("node", &node.0)]).at_node(node.0)
        }
        S::TooLarge(error) => core_error(error),
    }
}

/// An error of the element pass, or of the shell's parameters.
pub(crate) fn element_error(error: &ElementError) -> Diagnostic {
    let error_at = Diagnostic::error;
    match error {
        ElementError::InvalidNip { nip } => error_at(
            api::ELEMENT_INVALID_NIP,
            &[
                ("nip", nip),
                ("min", &Forming::MIN_THICKNESS_INTEGRATION_POINTS),
                ("max", &Forming::MAX_THICKNESS_INTEGRATION_POINTS),
                ("default", &Forming::DEFAULT_THICKNESS_INTEGRATION_POINTS),
            ],
        )
        .at_field("/forming/thickness_integration_points"),
        ElementError::InvalidHourglassCoefficient { name, value } => {
            let diagnostic = error_at(
                api::ELEMENT_INVALID_HOURGLASS,
                &[
                    ("name", name),
                    ("value", &Num(*value)),
                    ("default", &Num(Hourglass::DEFAULT_COEFFICIENT)),
                ],
            );
            // formsim-element names the coefficients as the shell chapter does; a name it may
            // add later gets no field.
            match *name {
                "rm" => diagnostic.at_field("/forming/hourglass/membrane"),
                "rb" => diagnostic.at_field("/forming/hourglass/bending"),
                "rw" => diagnostic.at_field("/forming/hourglass/transverse"),
                _ => diagnostic,
            }
        }
        ElementError::Degenerate { element } => {
            error_at(api::ELEMENT_DEGENERATE, &[("element", &element.0)]).at_element(element.0)
        }
        ElementError::InvalidCorner {
            element,
            corner,
            jacobian,
        } => error_at(
            api::ELEMENT_INVALID_CORNER,
            &[
                ("element", &element.0),
                ("corner", corner),
                ("jacobian", &Num(*jacobian)),
            ],
        )
        .at_element(element.0),
        ElementError::Material {
            element,
            point,
            error,
        } => {
            let mut diagnostic = material_error(error);
            diagnostic.cause = api::ELEMENT_AT_POINT.render(&[
                ("element", &element.0),
                ("point", point),
                ("cause", &diagnostic.cause),
            ]);
            diagnostic.at_element(element.0)
        }
    }
}

/// An error of the material: its parameters, or an update at an integration point.
pub(crate) fn material_error(error: &MaterialError) -> Diagnostic {
    let error_at = Diagnostic::error;
    match error {
        MaterialError::InvalidElastic { e, nu } => error_at(
            api::MATERIAL_INVALID_ELASTIC,
            &[("e", &Num(*e)), ("nu", &Num(*nu))],
        )
        .at_field("/material"),
        MaterialError::InvalidTable { index, rule } => {
            let rule = match rule {
                // `index` is then the number of points given, not a point.
                TableRule::TooFewPoints => {
                    return error_at(api::MATERIAL_TOO_FEW_TABLE_POINTS, &[("count", index)])
                        .at_field("/material/hardening/points");
                }
                TableRule::FirstStrainNotZero => api::TABLE_FIRST_STRAIN_NOT_ZERO,
                TableRule::StrainNotIncreasing => api::TABLE_STRAIN_NOT_INCREASING,
                TableRule::StressNotPositive => api::TABLE_STRESS_NOT_POSITIVE,
                TableRule::StressDecreasing => api::TABLE_STRESS_DECREASING,
                TableRule::NotFinite => api::TABLE_NOT_FINITE,
            };
            error_at(
                api::MATERIAL_INVALID_TABLE,
                &[("index", index), ("rule", &rule.render(&[]))],
            )
            .at_field(format!("/material/hardening/points/{index}"))
        }
        MaterialError::InvalidSwift { k, eps0, n } => error_at(
            api::MATERIAL_INVALID_SWIFT,
            &[("k", &Num(*k)), ("eps0", &Num(*eps0)), ("n", &Num(*n))],
        )
        .at_field("/material/hardening"),
        // The state and the strain increment are for a bug report, not for the user.
        MaterialError::NotFinite { .. } => error_at(api::MATERIAL_NOT_FINITE, &[]),
        MaterialError::NotConverged { .. } => error_at(api::MATERIAL_NOT_CONVERGED, &[]),
    }
}

/// An error of the contact pass.
fn contact_error(error: &ContactError, tools: &[String]) -> Diagnostic {
    match error {
        ContactError::Crossing {
            node,
            tool,
            distance,
        } => Diagnostic::error(
            api::CONTACT_CROSSING,
            &[
                ("node", &node.0),
                ("tool", &tool_name(tools, tool.index())),
                ("distance", &Num(*distance)),
            ],
        )
        .at_node(node.0)
        .of_tool(tool.index()),
        ContactError::NotFinite { node } => {
            Diagnostic::error(api::CONTACT_NOT_FINITE, &[("node", &node.0)]).at_node(node.0)
        }
    }
}

/// A mesh too large for 32-bit IDs, or adjacency that names a node the mesh does not have.
fn core_error(error: &CoreError) -> Diagnostic {
    match error {
        CoreError::IdOverflow { kind, index } => {
            Diagnostic::error(api::CORE_ID_OVERFLOW, &[("kind", kind), ("index", index)])
                .at_field("/blank/element_size")
        }
        CoreError::NodeOutOfRange {
            slot,
            node,
            n_nodes,
        } => Diagnostic::error(
            api::CORE_NODE_OUT_OF_RANGE,
            &[("slot", slot), ("node", node), ("nodes", n_nodes)],
        ),
    }
}

/// A warning of a run that ended without an error.
pub(crate) fn run_warning(warning: &Warning) -> Diagnostic {
    match warning {
        Warning::BeyondTable {
            step,
            time,
            element,
        } => {
            let mut diagnostic = Diagnostic::warning(
                api::RUN_BEYOND_TABLE,
                &[
                    ("step", step),
                    ("time", &Num(*time)),
                    ("element", &element.0),
                ],
            )
            .at_element(element.0)
            .at_field("/material/hardening/points");
            diagnostic.location.step = Some(*step);
            diagnostic.location.time = Some(*time);
            diagnostic
        }
    }
}
