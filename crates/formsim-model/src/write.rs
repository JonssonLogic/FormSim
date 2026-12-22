//! Writing `formsim-project.json`: every field, defaults included, in the format's order.

use crate::json::{self, Json, Number};
use crate::project::{
    Blank, BlankShape, Forming, Hardening, Material, Motion, Project, Tool, ToolGeometry,
    YieldFunction,
};
use crate::read::Named;

impl Project {
    /// The text of a `formsim-project.json` file: every field, defaults included, in a fixed
    /// order, with two spaces of indentation, `\n` line ends and a final newline.
    ///
    /// Writing every default means that changing a default later does not change what an
    /// existing file means. The end time written is [`Project::end_time`]; the field is left
    /// out only when that is `None`, and reading the file gives `None` again. Numbers are
    /// written in the shortest form that reads back to the same f64. JSON has no NaN or
    /// infinity: such a number is written as `null`, which [`Project::from_json`] rejects, so
    /// validate a project before writing it.
    pub fn to_json(&self) -> String {
        json::write(&object(vec![
            ("format", string(Project::FORMAT)),
            ("version", Json::Number(Number::UInt(Project::VERSION))),
            ("blank", blank(&self.blank)),
            ("material", material(&self.material)),
            ("tools", Json::Array(self.tools.iter().map(tool).collect())),
            (
                "boundary",
                object(vec![("clamp", string(self.boundary.clamp.name()))]),
            ),
            ("forming", forming(&self.forming, self.end_time())),
        ]))
    }
}

fn blank(blank: &Blank) -> Json {
    let shape = match &blank.shape {
        BlankShape::Rectangle {
            corner,
            width,
            height,
        } => object(vec![
            ("type", string("rectangle")),
            ("corner", numbers(corner)),
            ("width", number(*width)),
            ("height", number(*height)),
        ]),
        BlankShape::Circle { centre, radius } => object(vec![
            ("type", string("circle")),
            ("centre", numbers(centre)),
            ("radius", number(*radius)),
        ]),
    };
    object(vec![
        ("shape", shape),
        ("z", number(blank.z)),
        ("thickness", number(blank.thickness)),
        ("element_size", number(blank.element_size)),
    ])
}

fn material(material: &Material) -> Json {
    let yield_function = match material.yield_function {
        YieldFunction::VonMises => object(vec![("type", string("von_mises"))]),
    };
    let hardening = match &material.hardening {
        Hardening::Table { points } => object(vec![
            ("type", string("table")),
            (
                "points",
                Json::Array(
                    points
                        .iter()
                        .map(|&(strain, stress)| numbers(&[strain, stress]))
                        .collect(),
                ),
            ),
        ]),
        Hardening::Swift { k, eps0, n } => object(vec![
            ("type", string("swift")),
            ("k", number(*k)),
            ("eps0", number(*eps0)),
            ("n", number(*n)),
        ]),
    };
    object(vec![
        ("density", number(material.density)),
        ("youngs_modulus", number(material.youngs_modulus)),
        ("poissons_ratio", number(material.poissons_ratio)),
        ("yield_function", yield_function),
        ("hardening", hardening),
    ])
}

fn tool(tool: &Tool) -> Json {
    let geometry = match &tool.geometry {
        ToolGeometry::Stl { file, unit } => object(vec![
            ("type", string("stl")),
            ("file", string(file)),
            ("unit", string(unit.name())),
        ]),
    };
    let motion = match &tool.motion {
        Motion::Fixed => object(vec![("type", string("fixed"))]),
        Motion::Prescribed(motion) => object(vec![
            ("type", string("prescribed")),
            ("axis", numbers(&motion.axis)),
            ("stroke", number(motion.stroke)),
            ("speed", number(motion.speed)),
            ("ramp_time", number(motion.ramp_time)),
        ]),
    };
    object(vec![
        ("name", string(&tool.name)),
        ("role", string(tool.role.name())),
        ("geometry", geometry),
        ("flip_normals", Json::Bool(tool.flip_normals)),
        ("motion", motion),
    ])
}

/// The settings, with `end_time` as the end time when there is one.
fn forming(forming: &Forming, end_time: Option<f64>) -> Json {
    let hourglass = &forming.hourglass;
    let end_time = end_time.map(|end_time| ("end_time", number(end_time)));
    object(
        end_time
            .into_iter()
            .chain([
                ("time_step_factor", number(forming.time_step_factor)),
                (
                    "thickness_integration_points",
                    count(forming.thickness_integration_points),
                ),
                (
                    "hourglass",
                    object(vec![
                        ("membrane", number(hourglass.membrane)),
                        ("bending", number(hourglass.bending)),
                        ("transverse", number(hourglass.transverse)),
                    ]),
                ),
                ("output_states", count(forming.output_states)),
            ])
            .collect(),
    )
}

fn object(members: Vec<(&str, Json)>) -> Json {
    Json::Object(
        members
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect(),
    )
}

fn string(s: &str) -> Json {
    Json::String(s.to_owned())
}

/// A number, written with a decimal point or an exponent.
fn number(x: f64) -> Json {
    Json::Number(Number::Float(x))
}

fn numbers(xs: &[f64]) -> Json {
    Json::Array(xs.iter().map(|&x| number(x)).collect())
}

/// A count, written as a whole number.
fn count(n: u32) -> Json {
    Json::Number(Number::UInt(u64::from(n)))
}
