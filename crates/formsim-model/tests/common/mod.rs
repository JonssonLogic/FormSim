//! Helpers shared by the tests: the example of docs/formats/project.md, its f64 fields, and
//! edits of JSON text.

#![allow(dead_code)]

use formsim_model::{
    Blank, BlankShape, Boundary, Clamp, EndTime, Forming, Hardening, Hourglass, LengthUnit,
    Material, Motion, PrescribedMotion, Project, Role, Tool, ToolGeometry, YieldFunction,
};
use serde_json::Value;

/// The format reference, whose first `json` block is the example.
const FORMAT_REFERENCE: &str = include_str!("../../../../docs/formats/project.md");

/// The first `json` block of docs/formats/project.md, with `\n` line ends.
pub fn example_text() -> String {
    let text = FORMAT_REFERENCE.replace("\r\n", "\n");
    let start = text
        .find("```json\n")
        .expect("docs/formats/project.md has a json block")
        + "```json\n".len();
    let length = text[start..]
        .find("```")
        .expect("the json block of docs/formats/project.md ends");
    text[start..start + length].to_owned()
}

/// The example, read.
pub fn example() -> Project {
    Project::from_json(&example_text()).expect("the example reads")
}

/// The example as docs/formats/project.md writes it, field by field: what reading it must
/// give.
pub fn expected_example() -> Project {
    Project {
        blank: Blank {
            shape: BlankShape::Circle {
                centre: [0.0, 0.0],
                radius: 50.0,
            },
            z: 0.0,
            thickness: 1.0,
            element_size: 2.0,
        },
        material: Material {
            density: 7.85e-9,
            youngs_modulus: 207000.0,
            poissons_ratio: 0.28,
            yield_function: YieldFunction::VonMises,
            hardening: Hardening::Table {
                points: vec![(0.0, 300.0), (0.01, 340.0), (0.05, 400.0), (0.2, 480.0)],
            },
        },
        tools: vec![
            Tool {
                name: "Dome punch".to_owned(),
                role: Role::Punch,
                geometry: ToolGeometry::Stl {
                    file: "tools/punch.stl".to_owned(),
                    unit: LengthUnit::Mm,
                },
                flip_normals: false,
                motion: Motion::Prescribed(PrescribedMotion {
                    axis: [0.0, 0.0, 1.0],
                    stroke: 20.0,
                    speed: 2000.0,
                    ramp_time: 0.001,
                }),
            },
            Tool {
                name: "Die ring".to_owned(),
                role: Role::Die,
                geometry: ToolGeometry::Stl {
                    file: "tools/die.stl".to_owned(),
                    unit: LengthUnit::Mm,
                },
                flip_normals: true,
                motion: Motion::Fixed,
            },
            Tool {
                name: "Blankholder".to_owned(),
                role: Role::Blankholder,
                geometry: ToolGeometry::Stl {
                    file: "tools/blankholder.stl".to_owned(),
                    unit: LengthUnit::M,
                },
                flip_normals: false,
                motion: Motion::Prescribed(PrescribedMotion {
                    axis: [0.0, 0.0, -1.0],
                    stroke: 2.0,
                    speed: 1000.0,
                    ramp_time: 0.0005,
                }),
            },
        ],
        boundary: Boundary { clamp: Clamp::All },
        forming: Forming {
            end_time: EndTime::At(0.012),
            time_step_factor: 0.8,
            thickness_integration_points: 5,
            hourglass: Hourglass {
                membrane: 0.05,
                bending: 0.04,
                transverse: 0.03,
            },
            output_states: 24,
        },
    }
}

/// The example's text as a serde_json value, to edit.
pub fn example_value() -> Value {
    serde_json::from_str(&example_text()).expect("the example is JSON")
}

/// The example with `edit` applied to its JSON value, as text.
///
/// serde_json's `Value` sorts the members of each object, so `format` and `version` come
/// after `blank` in the text: tests that check that they are read first get that for free.
pub fn edited(edit: impl FnOnce(&mut Value)) -> String {
    let mut value = example_value();
    edit(&mut value);
    serde_json::to_string_pretty(&value).expect("a value writes")
}

/// The object at `pointer` in `value`.
pub fn object_at<'a>(
    value: &'a mut Value,
    pointer: &str,
) -> &'a mut serde_json::Map<String, Value> {
    value
        .pointer_mut(pointer)
        .unwrap_or_else(|| panic!("the example has {pointer}"))
        .as_object_mut()
        .unwrap_or_else(|| panic!("{pointer} is an object"))
}

/// The prescribed motion of tool `index` of `project`.
pub fn prescribed(project: &mut Project, index: usize) -> &mut PrescribedMotion {
    match &mut project.tools[index].motion {
        Motion::Prescribed(motion) => motion,
        Motion::Fixed => panic!("tool {index} is fixed"),
    }
}

/// The example with the other kind of each choice that has f64 fields: a rectangle and
/// Swift's law, both valid.
pub fn rectangle_and_swift() -> Project {
    let mut project = example();
    project.blank.shape = BlankShape::Rectangle {
        corner: [-60.0, -40.0],
        width: 120.0,
        height: 80.0,
    };
    project.material.hardening = Hardening::Swift {
        k: 550.0,
        eps0: 0.01,
        n: 0.22,
    };
    project
}

/// Every f64 field of `project`, in document order.
pub fn f64_fields(project: &mut Project) -> Vec<&mut f64> {
    let mut fields: Vec<&mut f64> = Vec::new();
    let Project {
        blank,
        material,
        tools,
        boundary: _,
        forming,
    } = project;
    match &mut blank.shape {
        BlankShape::Rectangle {
            corner,
            width,
            height,
        } => {
            fields.extend(corner.iter_mut());
            fields.push(width);
            fields.push(height);
        }
        BlankShape::Circle { centre, radius } => {
            fields.extend(centre.iter_mut());
            fields.push(radius);
        }
    }
    fields.push(&mut blank.z);
    fields.push(&mut blank.thickness);
    fields.push(&mut blank.element_size);
    fields.push(&mut material.density);
    fields.push(&mut material.youngs_modulus);
    fields.push(&mut material.poissons_ratio);
    match &mut material.hardening {
        Hardening::Table { points } => {
            for (strain, stress) in points.iter_mut() {
                fields.push(strain);
                fields.push(stress);
            }
        }
        Hardening::Swift { k, eps0, n } => {
            fields.push(k);
            fields.push(eps0);
            fields.push(n);
        }
    }
    for tool in tools.iter_mut() {
        if let Motion::Prescribed(motion) = &mut tool.motion {
            fields.extend(motion.axis.iter_mut());
            fields.push(&mut motion.stroke);
            fields.push(&mut motion.speed);
            fields.push(&mut motion.ramp_time);
        }
    }
    if let EndTime::At(end_time) = &mut forming.end_time {
        fields.push(end_time);
    }
    fields.push(&mut forming.time_step_factor);
    fields.push(&mut forming.hourglass.membrane);
    fields.push(&mut forming.hourglass.bending);
    fields.push(&mut forming.hourglass.transverse);
    fields
}
