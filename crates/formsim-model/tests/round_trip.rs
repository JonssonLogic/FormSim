//! Writing and reading back: the example of docs/formats/project.md, f64 values bit for bit,
//! and every choice between kinds.

mod common;

use common::{
    example, example_text, expected_example, f64_fields, prescribed, rectangle_and_swift,
};
use formsim_core::testing::SplitMix64;
use formsim_model::{
    BlankShape, Clamp, EndTime, Hardening, LengthUnit, Motion, Project, Role, ToolGeometry,
};
use serde_json::{Value, json};

/// Verifies R-API-02: the example, which sets every field, reads to the value its text
/// documents.
#[test]
fn example_reads_to_the_documented_value() {
    assert_eq!(example(), expected_example());
}

/// Verifies R-API-02 (FS-101 AC #1): the example reads, writes and reads back to an equal
/// value, and writing it twice gives identical bytes.
#[test]
fn example_round_trips_to_an_equal_value_and_identical_bytes() {
    let project = example();
    let written = project.to_json();
    let reread = Project::from_json(&written).expect("the written example reads");
    assert_eq!(reread, project);
    assert_eq!(project.to_json(), written, "writing the same value twice");
    assert_eq!(reread.to_json(), written, "writing the value read back");
}

/// The example in the format reference is the form that `to_json` writes, so the reference
/// shows the field order and the layout as they are.
#[test]
fn example_is_written_exactly_as_the_format_reference_shows() {
    assert_eq!(example().to_json(), example_text());
}

#[test]
fn written_text_ends_with_one_newline_and_has_no_carriage_returns() {
    let written = example().to_json();
    assert!(
        written.ends_with("}\n") && !written.ends_with("\n\n"),
        "{written:?}"
    );
    assert!(!written.contains('\r'));
}

fn bits(project: &mut Project) -> Vec<u64> {
    f64_fields(project)
        .into_iter()
        .map(|x| x.to_bits())
        .collect()
}

/// Verifies FS-101 AC #2: 1000 random values (SplitMix64, seed 1) over magnitudes from
/// 1e-300 to 1e300, with random signs, plus 0.1, 7.85e-9 and 5e-324, placed in the example's
/// f64 fields, survive writing and reading bit for bit. So do the edges -0.0, the smallest
/// normal and the largest finite f64. The same values in the fields of the other kinds, a
/// rectangle and Swift's law, survive too.
#[test]
fn f64_values_survive_writing_and_reading_bit_for_bit() {
    let mut rng = SplitMix64::new(1);
    let mut values: Vec<f64> = (0..1000)
        .map(|_| {
            let magnitude = 10f64.powf(rng.uniform(-300.0, 300.0));
            if rng.next_u64() & 1 == 1 {
                -magnitude
            } else {
                magnitude
            }
        })
        .collect();
    values.extend([0.1, 7.85e-9, 5e-324, -0.0, f64::MIN_POSITIVE, f64::MAX]);

    let projects: [(fn() -> Project, usize); 2] = [(example, 34), (rectangle_and_swift, 30)];
    for (project_of, fields) in projects {
        let per_project = f64_fields(&mut project_of()).len();
        assert_eq!(per_project, fields, "the f64 fields");
        let mut placed = 0;
        for chunk in values.chunks(per_project) {
            let mut project = project_of();
            for (field, &value) in f64_fields(&mut project).into_iter().zip(chunk) {
                *field = value;
            }
            let mut reread = Project::from_json(&project.to_json()).expect("the project reads");
            assert_eq!(bits(&mut reread), bits(&mut project));
            placed += chunk.len();
        }
        assert_eq!(placed, 1006);
    }
}

/// Each choice between kinds, and each value of each name, reads back as written.
#[test]
fn every_choice_round_trips() {
    let mut projects = Vec::new();

    let mut rectangle = example();
    rectangle.blank.shape = BlankShape::Rectangle {
        corner: [-10.0, 5.0],
        width: 120.0,
        height: 80.0,
    };
    projects.push(rectangle);

    let mut swift = example();
    swift.material.hardening = Hardening::Swift {
        k: 550.0,
        eps0: 0.01,
        n: 0.22,
    };
    projects.push(swift);

    for clamp in [Clamp::None, Clamp::Translations, Clamp::All] {
        let mut project = example();
        project.boundary.clamp = clamp;
        projects.push(project);
    }

    for unit in [LengthUnit::Mm, LengthUnit::M, LengthUnit::Inch] {
        for role in [Role::Die, Role::Punch, Role::Blankholder] {
            for flip_normals in [false, true] {
                let mut project = example();
                let tool = &mut project.tools[1];
                tool.role = role;
                tool.flip_normals = flip_normals;
                tool.geometry = ToolGeometry::Stl {
                    file: "a folder/ä file \"quoted\".stl".to_owned(),
                    unit,
                };
                projects.push(project);
            }
        }
    }

    let mut all_fixed = example();
    for tool in &mut all_fixed.tools {
        tool.motion = Motion::Fixed;
    }
    projects.push(all_fixed.clone());

    // The end of the last motion, also where no tool moves, which validate() reports.
    for mut project in [example(), all_fixed] {
        project.forming.end_time = EndTime::EndOfLastMotion;
        projects.push(project);
    }

    let mut ramps_off = example();
    prescribed(&mut ramps_off, 0).ramp_time = 0.0;
    projects.push(ramps_off);

    for project in projects {
        let written = project.to_json();
        let reread =
            Project::from_json(&written).unwrap_or_else(|error| panic!("{error}\nin\n{written}"));
        assert_eq!(reread, project, "in\n{written}");
        assert_eq!(reread.to_json(), written);
    }
}

/// The end of the last motion, which a project built in code has (`Forming::default`), is
/// written as the rule, not as a time: the project reads back equal, and its end follows a
/// change of a motion made after saving (ADR-0009).
#[test]
fn end_of_last_motion_is_written_as_the_rule_and_follows_the_motions() {
    let mut project = example();
    project.forming.end_time = EndTime::EndOfLastMotion;
    let written = project.to_json();
    let value: Value = serde_json::from_str(&written).expect("the written text is JSON");
    assert_eq!(
        value.pointer("/forming/end_time"),
        Some(&json!("end_of_last_motion"))
    );
    assert!(
        written.contains("\n    \"end_time\": \"end_of_last_motion\",\n"),
        "{written}"
    );

    let mut reread = Project::from_json(&written).expect("the written project reads");
    assert_eq!(reread, project);
    assert_eq!(reread.to_json(), written);
    // The punch ends last: 20/2000 + 0.001 s. With twice the stroke it ends at
    // 40/2000 + 0.001 s.
    assert_eq!(reread.end_time(), Some(20.0 / 2000.0 + 0.001));
    prescribed(&mut reread, 0).stroke = 40.0;
    assert_eq!(reread.end_time(), Some(40.0 / 2000.0 + 0.001));
    let saved_again = Project::from_json(&reread.to_json()).expect("reads");
    assert_eq!(saved_again.end_time(), Some(40.0 / 2000.0 + 0.001));
}

#[test]
fn names_and_files_keep_every_character() {
    let mut project = example();
    project.tools[0].name = "Stämpel \"1\" \\ ∑\ttab\u{1}".to_owned();
    project.tools[2].name = String::new();
    project.tools[1].geometry = ToolGeometry::Stl {
        file: "../shared tools/die ring.stl".to_owned(),
        unit: LengthUnit::Inch,
    };
    let reread = Project::from_json(&project.to_json()).expect("the project reads");
    assert_eq!(reread, project);
}
