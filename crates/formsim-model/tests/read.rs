//! Reading: the format and the version first, unknown and duplicate fields at every level,
//! missing fields, wrong types, and the defaults of omitted optional fields.

mod common;

use common::{edited, example, example_text, object_at};
use formsim_model::{
    BlankShape, Choice, Clamp, EndTime, Expected, Forming, Hardening, Hourglass, Motion,
    PrescribedMotion, Project, ReadError,
};
use serde_json::{Value, json};

fn read(text: &str) -> Result<Project, ReadError> {
    Project::from_json(text)
}

/// Adds the fields of a later version that this one does not know: at the top level, in the
/// blank, and a whole new kind of tool motion.
fn add_newer_fields(value: &mut Value) {
    let top = object_at(value, "");
    top.insert("operations".into(), json!([{"type": "springback"}]));
    top.remove("boundary");
    object_at(value, "/blank").insert("rolling_direction".into(), json!([1, 0, 0]));
    object_at(value, "/tools/0/motion").insert("type".into(), json!("force_controlled"));
}

// --- Format and version (FS-101 AC #3) ---

/// Verifies FS-101 AC #3: an unknown format string gives an error that names the value found
/// and the format and version supported, also when the file has unknown fields as well.
#[test]
fn unknown_format_names_the_value_found_and_the_version_supported() {
    for (format, found) in [
        (json!("formsim-projekt"), "\"formsim-projekt\""),
        (json!("FORMSIM-PROJECT"), "\"FORMSIM-PROJECT\""),
        (json!(""), "\"\""),
        (json!(0), "0"),
        (json!(null), "null"),
    ] {
        for newer in [false, true] {
            let text = edited(|value| {
                object_at(value, "").insert("format".into(), format.clone());
                if newer {
                    add_newer_fields(value);
                }
            });
            let error = read(&text).unwrap_err();
            assert_eq!(
                error,
                ReadError::UnknownFormat {
                    found: Some(found.to_owned())
                },
                "format {format}, newer fields {newer}"
            );
            let message = error.to_string();
            assert!(message.contains(&format!("format is {found}")), "{message}");
            assert!(
                message.contains("\"formsim-project\", version 0"),
                "{message}"
            );
        }
    }
}

/// Verifies FS-101 AC #3: a version of 1, -1 or "0" gives an error that names the value found
/// and the version supported, also when the file has unknown fields as well.
#[test]
fn unsupported_version_names_the_value_found_and_the_version_supported() {
    for (version, found) in [
        (json!(1), "1"),
        (json!(-1), "-1"),
        (json!("0"), "\"0\""),
        (json!(0.0), "0.0"),
        (json!(1000000), "1000000"),
        (json!(null), "null"),
        (json!([0]), "[0]"),
    ] {
        for newer in [false, true] {
            let text = edited(|value| {
                object_at(value, "").insert("version".into(), version.clone());
                if newer {
                    add_newer_fields(value);
                }
            });
            let error = read(&text).unwrap_err();
            assert_eq!(
                error,
                ReadError::UnsupportedVersion {
                    found: Some(found.to_owned())
                },
                "version {version}, newer fields {newer}"
            );
            let message = error.to_string();
            assert!(message.contains(&format!("version {found},")), "{message}");
            assert!(
                message.contains("reads formsim-project version 0"),
                "{message}"
            );
        }
    }
}

#[test]
fn format_is_checked_before_version() {
    let text = edited(|value| {
        object_at(value, "").insert("format".into(), json!("other"));
        object_at(value, "").insert("version".into(), json!(7));
    });
    assert_eq!(
        read(&text),
        Err(ReadError::UnknownFormat {
            found: Some("\"other\"".to_owned())
        })
    );
}

#[test]
fn missing_format_or_version_is_reported_as_such() {
    let no_format = edited(|value| {
        object_at(value, "").remove("format");
        add_newer_fields(value);
    });
    assert_eq!(
        read(&no_format),
        Err(ReadError::UnknownFormat { found: None })
    );
    assert!(
        read(&no_format)
            .unwrap_err()
            .to_string()
            .contains("no \"format\" field")
    );

    let no_version = edited(|value| {
        object_at(value, "").remove("version");
        add_newer_fields(value);
    });
    assert_eq!(
        read(&no_version),
        Err(ReadError::UnsupportedVersion { found: None })
    );
    assert!(
        read(&no_version)
            .unwrap_err()
            .to_string()
            .contains("no \"version\" field")
    );

    assert_eq!(read("{}"), Err(ReadError::UnknownFormat { found: None }));
}

#[test]
fn format_and_version_may_not_appear_twice() {
    let twice = |field: &str, first: &str, second: &str| {
        example_text().replacen(
            &format!("\"{field}\": {first},"),
            &format!("\"{field}\": {first},\n  \"{field}\": {second},"),
            1,
        )
    };
    for (field, first, second) in [
        ("format", "\"formsim-project\"", "\"formsim-project\""),
        ("version", "0", "1"),
        ("version", "0", "0"),
    ] {
        assert_eq!(
            read(&twice(field, first, second)),
            Err(ReadError::DuplicateField {
                path: format!("/{field}")
            })
        );
    }
}

// --- Unknown fields (FS-101 AC #4) ---

/// The example changed to a rectangle blank and Swift hardening, so that the other kinds of
/// each choice are tested too (the example's second tool is fixed, its others prescribed).
fn other_kinds(value: &mut Value) {
    object_at(value, "/blank").insert(
        "shape".into(),
        json!({"type": "rectangle", "corner": [0.0, 0.0], "width": 100.0, "height": 50.0}),
    );
    object_at(value, "/material").insert(
        "hardening".into(),
        json!({"type": "swift", "k": 550.0, "eps0": 0.01, "n": 0.22}),
    );
}

/// Verifies FS-101 AC #4: an unknown field at every level, in every kind of every choice, is
/// rejected with an error that names its JSON path.
#[test]
fn unknown_field_at_every_level_is_rejected_with_its_path() {
    let levels = [
        "",
        "/blank",
        "/blank/shape",
        "/material",
        "/material/yield_function",
        "/material/hardening",
        "/tools/0",
        "/tools/0/geometry",
        "/tools/0/motion",
        "/tools/1",
        "/tools/1/motion",
        "/tools/2/motion",
        "/boundary",
        "/forming",
        "/forming/hourglass",
    ];
    for kinds in [false, true] {
        for level in levels {
            let text = edited(|value| {
                if kinds {
                    other_kinds(value);
                }
                object_at(value, level).insert("speeed".into(), json!(1));
            });
            assert_eq!(
                read(&text),
                Err(ReadError::UnknownField {
                    path: format!("{level}/speeed")
                }),
                "other kinds {kinds}"
            );
        }
    }
}

fn another_kind(
    path: &str,
    choice: Choice,
    kind: &'static str,
    field: &'static str,
    kinds: &[&'static str],
) -> ReadError {
    ReadError::FieldOfAnotherKind {
        path: path.to_owned(),
        choice,
        kind,
        field,
        kinds: kinds.to_vec(),
    }
}

/// A field that another kind of the same choice has is reported with the choice, the
/// object's kind and the kinds that have the field, not as a field that version 0 does not
/// have.
#[test]
fn field_of_another_kind_names_the_kinds_that_have_it() {
    let cases: Vec<(bool, &str, &str, Value, ReadError)> = vec![
        (
            false,
            "/blank/shape",
            "width",
            json!(100.0),
            another_kind(
                "/blank/shape/width",
                Choice::Shape,
                "circle",
                "width",
                &["rectangle"],
            ),
        ),
        (
            true,
            "/blank/shape",
            "radius",
            json!(50.0),
            another_kind(
                "/blank/shape/radius",
                Choice::Shape,
                "rectangle",
                "radius",
                &["circle"],
            ),
        ),
        (
            false,
            "/material/hardening",
            "k",
            json!(550.0),
            another_kind(
                "/material/hardening/k",
                Choice::Hardening,
                "table",
                "k",
                &["swift"],
            ),
        ),
        (
            true,
            "/material/hardening",
            "points",
            json!([[0.0, 300.0], [0.1, 400.0]]),
            another_kind(
                "/material/hardening/points",
                Choice::Hardening,
                "swift",
                "points",
                &["table"],
            ),
        ),
        (
            false,
            "/tools/1/motion",
            "axis",
            json!([0.0, 0.0, 1.0]),
            another_kind(
                "/tools/1/motion/axis",
                Choice::Motion,
                "fixed",
                "axis",
                &["prescribed"],
            ),
        ),
        (
            false,
            "/tools/1/motion",
            "stroke",
            json!(10.0),
            another_kind(
                "/tools/1/motion/stroke",
                Choice::Motion,
                "fixed",
                "stroke",
                &["prescribed"],
            ),
        ),
        // A prescribed motion changed to fixed: its first field in document order, the axis.
        (
            false,
            "/tools/0/motion",
            "type",
            json!("fixed"),
            another_kind(
                "/tools/0/motion/axis",
                Choice::Motion,
                "fixed",
                "axis",
                &["prescribed"],
            ),
        ),
        // No kind of yield function has r0.
        (
            false,
            "/material/yield_function",
            "r0",
            json!(1.0),
            ReadError::UnknownField {
                path: "/material/yield_function/r0".to_owned(),
            },
        ),
    ];
    for (kinds, level, field, field_value, expected) in cases {
        let text = edited(|value| {
            if kinds {
                other_kinds(value);
            }
            object_at(value, level).insert(field.into(), field_value.clone());
        });
        assert_eq!(read(&text), Err(expected));
    }
    assert_eq!(
        another_kind(
            "/tools/1/motion/axis",
            Choice::Motion,
            "fixed",
            "axis",
            &["prescribed"]
        )
        .to_string(),
        "/tools/1/motion/axis: a \"fixed\" motion has no field \"axis\"; a \"prescribed\" \
         motion has. Fix: remove it, or set \"type\" to \"prescribed\""
    );
}

/// `Choice` names a choice between kinds for FS-111's string table; its `Display` gives the
/// English words that the messages use.
#[test]
fn choices_read_as_english_words() {
    for (choice, words) in [
        (Choice::Shape, "shape"),
        (Choice::YieldFunction, "yield function"),
        (Choice::Hardening, "hardening"),
        (Choice::Geometry, "geometry"),
        (Choice::Motion, "motion"),
    ] {
        assert_eq!(choice.to_string(), words);
    }
}

/// A misspelt field is reported as unknown, not the real field as missing.
#[test]
fn misspelt_field_is_reported_as_unknown_not_as_missing() {
    let text = edited(|value| {
        let blank = object_at(value, "/blank");
        let thickness = blank
            .remove("thickness")
            .expect("the example has a thickness");
        blank.insert("thicknes".into(), thickness);
    });
    assert_eq!(
        read(&text),
        Err(ReadError::UnknownField {
            path: "/blank/thicknes".to_owned()
        })
    );
}

/// The first unknown field in document order is reported, and the path escapes `~` and `/`
/// (RFC 6901).
#[test]
fn first_unknown_field_in_document_order_is_reported_with_an_escaped_path() {
    let text = example_text().replacen(
        "\"z\": 0.0,",
        "\"z\": 0.0,\n    \"zz~/top\": 1,\n    \"aa\": 2,",
        1,
    );
    assert_eq!(
        read(&text),
        Err(ReadError::UnknownField {
            path: "/blank/zz~0~1top".to_owned()
        })
    );
}

/// In a choice between kinds, the first field in document order that the kind does not have
/// decides the error: an unknown field before a field of another kind gives UnknownField,
/// and a field of another kind before an unknown field gives FieldOfAnotherKind. The
/// example's text is edited directly, because `edited` sorts the fields.
#[test]
fn first_field_in_document_order_decides_between_unknown_and_another_kind() {
    let fixed = "\"type\": \"fixed\"";
    assert_eq!(example_text().matches(fixed).count(), 1, "tool 1's motion");
    let fixed_with =
        |fields: &str| example_text().replacen(fixed, &format!("{fixed},\n        {fields}"), 1);
    assert_eq!(
        read(&fixed_with("\"zzz\": 1,\n        \"axis\": [0, 0, 1]")),
        Err(ReadError::UnknownField {
            path: "/tools/1/motion/zzz".to_owned()
        })
    );
    assert_eq!(
        read(&fixed_with("\"axis\": [0, 0, 1],\n        \"zzz\": 1")),
        Err(another_kind(
            "/tools/1/motion/axis",
            Choice::Motion,
            "fixed",
            "axis",
            &["prescribed"]
        ))
    );
}

/// Unknown fields at the top level are found before anything inside the blank.
#[test]
fn unknown_fields_are_found_from_the_top_down() {
    let text = edited(|value| {
        object_at(value, "/blank").insert("inner".into(), json!(1));
        object_at(value, "").insert("outer".into(), json!(1));
    });
    assert_eq!(
        read(&text),
        Err(ReadError::UnknownField {
            path: "/outer".to_owned()
        })
    );
}

// --- Duplicate fields ---

#[test]
fn duplicate_field_is_rejected_with_the_path_of_its_second_appearance() {
    let text = example_text().replacen(
        "\"thickness\": 1.0,",
        "\"thickness\": 1.0,\n    \"thickness\": 2.0,",
        1,
    );
    assert_eq!(
        read(&text),
        Err(ReadError::DuplicateField {
            path: "/blank/thickness".to_owned()
        })
    );
    let in_tool = example_text().replacen(
        "\"role\": \"die\",",
        "\"role\": \"die\",\n      \"role\": \"punch\",",
        1,
    );
    assert_eq!(
        read(&in_tool),
        Err(ReadError::DuplicateField {
            path: "/tools/1/role".to_owned()
        })
    );
}

/// Inside a choice between kinds too, a repeated field is an error, also a repeated `type`,
/// and it is found before the type is read.
#[test]
fn duplicate_field_in_a_choice_between_kinds_is_rejected() {
    let cases = [
        (
            "\"stroke\": 20.0,",
            "\"stroke\": 20.0,\n        \"stroke\": 2.0,",
            "/tools/0/motion/stroke",
        ),
        (
            "\"type\": \"table\",",
            "\"type\": \"table\",\n      \"type\": \"swift\",",
            "/material/hardening/type",
        ),
    ];
    for (once, twice, path) in cases {
        assert_eq!(example_text().matches(once).count(), 1, "{once}");
        let text = example_text().replacen(once, twice, 1);
        assert_eq!(
            read(&text),
            Err(ReadError::DuplicateField {
                path: path.to_owned()
            })
        );
    }
}

// --- Missing fields ---

/// Every required field, removed, gives MissingField with its path.
#[test]
fn missing_required_field_is_reported_with_its_path() {
    let required = [
        ("", "blank"),
        ("", "material"),
        ("", "tools"),
        ("", "boundary"),
        ("/blank", "shape"),
        ("/blank", "z"),
        ("/blank", "thickness"),
        ("/blank", "element_size"),
        ("/blank/shape", "type"),
        ("/blank/shape", "centre"),
        ("/blank/shape", "radius"),
        ("/material", "density"),
        ("/material", "youngs_modulus"),
        ("/material", "poissons_ratio"),
        ("/material", "yield_function"),
        ("/material", "hardening"),
        ("/material/yield_function", "type"),
        ("/material/hardening", "type"),
        ("/material/hardening", "points"),
        ("/tools/0", "name"),
        ("/tools/0", "role"),
        ("/tools/0", "geometry"),
        ("/tools/0", "flip_normals"),
        ("/tools/0", "motion"),
        ("/tools/0/geometry", "type"),
        ("/tools/0/geometry", "file"),
        ("/tools/0/geometry", "unit"),
        ("/tools/0/motion", "type"),
        ("/tools/0/motion", "axis"),
        ("/tools/0/motion", "stroke"),
        ("/tools/2/motion", "stroke"),
        ("/boundary", "clamp"),
    ];
    for (level, field) in required {
        let text = edited(|value| {
            object_at(value, level)
                .remove(field)
                .unwrap_or_else(|| panic!("{level} has {field}"));
        });
        assert_eq!(
            read(&text),
            Err(ReadError::MissingField {
                path: format!("{level}/{field}")
            })
        );
    }
}

/// The STL file's unit has no default (R-GEO-03).
#[test]
fn stl_unit_is_required() {
    let text = edited(|value| {
        object_at(value, "/tools/2/geometry").remove("unit");
    });
    assert_eq!(
        read(&text),
        Err(ReadError::MissingField {
            path: "/tools/2/geometry/unit".to_owned()
        })
    );
}

#[test]
fn missing_fields_of_the_other_kinds_are_reported() {
    for (level, field) in [
        ("/blank/shape", "corner"),
        ("/blank/shape", "width"),
        ("/blank/shape", "height"),
        ("/material/hardening", "k"),
        ("/material/hardening", "eps0"),
        ("/material/hardening", "n"),
    ] {
        let text = edited(|value| {
            other_kinds(value);
            object_at(value, level).remove(field);
        });
        assert_eq!(
            read(&text),
            Err(ReadError::MissingField {
                path: format!("{level}/{field}")
            })
        );
    }
}

// --- Wrong types ---

#[test]
fn wrong_type_names_the_path_what_was_expected_and_what_was_found() {
    const ROLES: &[&str] = &["die", "punch", "blankholder"];
    let cases: Vec<(&str, &str, Value, Expected, &str)> = vec![
        ("", "blank", json!([]), Expected::Object, "[]"),
        ("", "tools", json!({}), Expected::Array, "{}"),
        (
            "/blank",
            "thickness",
            json!("1.0"),
            Expected::Number,
            "\"1.0\"",
        ),
        ("/blank", "z", json!(null), Expected::Number, "null"),
        (
            "/blank/shape",
            "centre",
            json!([0.0]),
            Expected::Numbers(2),
            "[0.0]",
        ),
        (
            "/blank/shape",
            "centre",
            json!([0.0, 0.0, 0.0]),
            Expected::Numbers(2),
            "[0.0, 0.0, 0.0]",
        ),
        (
            "/blank/shape",
            "centre",
            json!(0.0),
            Expected::Numbers(2),
            "0.0",
        ),
        (
            "/material",
            "density",
            json!(true),
            Expected::Number,
            "true",
        ),
        ("/tools/0", "name", json!(7), Expected::String, "7"),
        (
            "/tools/0",
            "role",
            json!("anvil"),
            Expected::OneOf(ROLES),
            "\"anvil\"",
        ),
        (
            "/tools/0",
            "role",
            json!("Punch"),
            Expected::OneOf(ROLES),
            "\"Punch\"",
        ),
        (
            "/tools/0",
            "flip_normals",
            json!("yes"),
            Expected::Bool,
            "\"yes\"",
        ),
        ("/tools/0", "flip_normals", json!(0), Expected::Bool, "0"),
        (
            "/tools/0/geometry",
            "unit",
            json!("cm"),
            Expected::OneOf(&["mm", "m", "inch"]),
            "\"cm\"",
        ),
        (
            "/tools/0/geometry",
            "file",
            json!(null),
            Expected::String,
            "null",
        ),
        (
            "/tools/0/motion",
            "axis",
            json!([0, 0]),
            Expected::Numbers(3),
            "[0, 0]",
        ),
        (
            "/boundary",
            "clamp",
            json!("rim"),
            Expected::OneOf(&["none", "translations", "all"]),
            "\"rim\"",
        ),
        (
            "/forming",
            "thickness_integration_points",
            json!(7.0),
            Expected::Count,
            "7.0",
        ),
        (
            "/forming",
            "thickness_integration_points",
            json!(-7),
            Expected::Count,
            "-7",
        ),
        (
            "/forming",
            "output_states",
            json!(4294967296_u64),
            Expected::Count,
            "4294967296",
        ),
        (
            "/forming",
            "end_time",
            json!("auto"),
            Expected::NumberOr(&["end_of_last_motion"]),
            "\"auto\"",
        ),
        (
            "/forming",
            "end_time",
            json!("End_of_last_motion"),
            Expected::NumberOr(&["end_of_last_motion"]),
            "\"End_of_last_motion\"",
        ),
        (
            "/forming",
            "end_time",
            json!(null),
            Expected::NumberOr(&["end_of_last_motion"]),
            "null",
        ),
        (
            "/forming",
            "hourglass",
            json!(0.05),
            Expected::Object,
            "0.05",
        ),
    ];
    for (level, field, field_value, expected, found) in cases {
        let text = edited(|value| {
            object_at(value, level).insert(field.into(), field_value.clone());
        });
        let error = read(&text).unwrap_err();
        assert_eq!(
            error,
            ReadError::WrongType {
                path: format!("{level}/{field}"),
                expected,
                found: found.to_owned(),
            }
        );
        let message = error.to_string();
        assert!(
            message.starts_with(&format!(
                "{level}/{field}: expected {expected}, found {found}"
            )),
            "{message}"
        );
    }
}

#[test]
fn wrong_type_inside_an_array_names_the_item() {
    let cases: [(&str, &str, Value, &str, Expected); 4] = [
        (
            "/tools/0/motion",
            "axis",
            json!([0, "1", 0]),
            "/tools/0/motion/axis/1",
            Expected::Number,
        ),
        (
            "/material/hardening",
            "points",
            json!([[0, 300], [0.1]]),
            "/material/hardening/points/1",
            Expected::Numbers(2),
        ),
        (
            "/material/hardening",
            "points",
            json!([[0, 300], [0.1, null]]),
            "/material/hardening/points/1/1",
            Expected::Number,
        ),
        ("", "tools", json!([7]), "/tools/0", Expected::Object),
    ];
    for (level, field, field_value, path, expected) in cases {
        let text = edited(|value| {
            object_at(value, level).insert(field.into(), field_value.clone());
        });
        let Err(ReadError::WrongType {
            path: error_path,
            expected: error_expected,
            ..
        }) = read(&text)
        else {
            panic!("{path}: {:?}", read(&text))
        };
        assert_eq!((error_path.as_str(), error_expected), (path, expected));
    }
}

#[test]
fn choice_with_an_unknown_type_is_a_wrong_type() {
    let cases: [(&str, Value, Expected); 5] = [
        (
            "/blank/shape",
            json!("ellipse"),
            Expected::OneOf(&["rectangle", "circle"]),
        ),
        (
            "/material/yield_function",
            json!("hill48"),
            Expected::OneOf(&["von_mises"]),
        ),
        (
            "/material/hardening",
            json!("voce"),
            Expected::OneOf(&["table", "swift"]),
        ),
        ("/tools/0/geometry", json!(3), Expected::OneOf(&["stl"])),
        (
            "/tools/0/motion",
            json!(null),
            Expected::OneOf(&["fixed", "prescribed"]),
        ),
    ];
    for (level, type_value, expected) in cases {
        let text = edited(|value| {
            object_at(value, level).insert("type".into(), type_value.clone());
        });
        let Err(ReadError::WrongType {
            path,
            expected: error_expected,
            ..
        }) = read(&text)
        else {
            panic!("{level}: {:?}", read(&text))
        };
        assert_eq!((path, error_expected), (format!("{level}/type"), expected));
    }
}

#[test]
fn top_level_that_is_not_an_object_is_a_wrong_type() {
    for (text, found) in [
        ("[]", "[]"),
        ("0", "0"),
        ("\"formsim-project\"", "\"formsim-project\""),
    ] {
        let error = read(text).unwrap_err();
        assert_eq!(
            error,
            ReadError::WrongType {
                path: String::new(),
                expected: Expected::Object,
                found: found.to_owned(),
            }
        );
        assert!(
            error
                .to_string()
                .starts_with("the project file: expected an object")
        );
    }
}

#[test]
fn expected_names_read_as_a_list() {
    assert_eq!(
        Expected::OneOf(&["die", "punch", "blankholder"]).to_string(),
        "\"die\", \"punch\" or \"blankholder\""
    );
    assert_eq!(Expected::OneOf(&["stl"]).to_string(), "\"stl\"");
    assert_eq!(
        Expected::OneOf(&["table", "swift"]).to_string(),
        "\"table\" or \"swift\""
    );
    assert_eq!(
        Expected::NumberOr(&["end_of_last_motion"]).to_string(),
        "a number or \"end_of_last_motion\""
    );
}

// --- Syntax ---

#[test]
fn syntax_error_gives_line_and_column() {
    // Line 3 is `  "version": 0`, without its comma; the parser stops at the `"` of
    // `"blank"`, the first character of line 4, after the two spaces: column 3.
    let text = example_text().replacen("\"version\": 0,", "\"version\": 0", 1);
    let error = read(&text).unwrap_err();
    let ReadError::Syntax { line, column, .. } = error else {
        panic!("not a syntax error: {error:?}")
    };
    assert_eq!((line, column), (4, 3));
    assert!(error.to_string().contains("line 4, column 3"));
}

/// The column counts characters, as an editor does, not bytes: å, Å, Ä and Ö take two bytes
/// each in UTF-8. The `x` after the name is the 33rd character of line 33.
#[test]
fn syntax_error_column_counts_characters() {
    let text = example_text().replacen("\"Dome punch\",", "\"Plåthållare ÅÄÖ\" x,", 1);
    let error = read(&text).unwrap_err();
    let ReadError::Syntax { line, column, .. } = error else {
        panic!("not a syntax error: {error:?}")
    };
    assert_eq!((line, column), (33, 33));
}

/// A line break at fault, such as one pasted into a tool's name, is reported at the end of
/// its line, one column after the last character, and not at the start of the next line.
#[test]
fn syntax_error_at_a_line_break_is_at_the_end_of_its_line() {
    let text = example_text().replacen("\"Dome punch\"", "\"Dome\npunch\"", 1);
    let error = read(&text).unwrap_err();
    let ReadError::Syntax { line, column, .. } = error else {
        panic!("not a syntax error: {error:?}")
    };
    // Line 33 is `      "name": "Dome`: 19 characters, then the line break.
    assert_eq!((line, column), (33, 20));
}

/// The end of a text that ends with a line break is on the empty last line, at column 1.
#[test]
fn syntax_error_at_the_end_after_a_line_break_is_at_column_1() {
    let error = read("{\n").unwrap_err();
    let ReadError::Syntax { line, column, .. } = error else {
        panic!("not a syntax error: {error:?}")
    };
    assert_eq!((line, column), (2, 1));
}

/// A count or a version written as 24.0 or 0.0 is a whole number in value, so the message
/// says how to write it.
#[test]
fn whole_numbers_with_a_decimal_point_are_explained() {
    let count = edited(|value| {
        object_at(value, "/forming").insert("output_states".into(), json!(24.0));
    });
    let version = edited(|value| {
        object_at(value, "").insert("version".into(), json!(0.0));
    });
    for text in [count, version] {
        let message = read(&text).unwrap_err().to_string();
        assert!(
            message.contains("written without a decimal point or exponent"),
            "{message}"
        );
    }
}

#[test]
fn empty_text_and_text_after_the_object_are_syntax_errors() {
    for text in [
        String::new(),
        format!("{}x", example_text()),
        "{".to_owned(),
    ] {
        assert!(
            matches!(read(&text), Err(ReadError::Syntax { .. })),
            "{text:?}"
        );
    }
}

#[test]
fn byte_order_mark_is_ignored() {
    let text = format!("\u{feff}{}", example_text());
    assert_eq!(read(&text), Ok(example()));
}

// --- Defaults (FS-101 AC #5) ---

/// Two tools that move, the longer motion first, and a fixed one: every optional field
/// left out.
const MINIMAL: &str = r#"{
  "format": "formsim-project",
  "version": 0,
  "blank": {
    "shape": {"type": "rectangle", "corner": [-50, -25], "width": 100, "height": 50},
    "z": 1.5,
    "thickness": 0.8,
    "element_size": 4
  },
  "material": {
    "density": 7.85e-9,
    "youngs_modulus": 207000,
    "poissons_ratio": 0.28,
    "yield_function": {"type": "von_mises"},
    "hardening": {"type": "swift", "k": 550, "eps0": 0.01, "n": 0.22}
  },
  "tools": [
    {
      "name": "Punch",
      "role": "punch",
      "geometry": {"type": "stl", "file": "punch.stl", "unit": "inch"},
      "flip_normals": false,
      "motion": {"type": "prescribed", "axis": [0, 0, 1], "stroke": 20}
    },
    {
      "name": "Die",
      "role": "die",
      "geometry": {"type": "stl", "file": "die.stl", "unit": "mm"},
      "flip_normals": false,
      "motion": {"type": "fixed"}
    },
    {
      "name": "Blankholder",
      "role": "blankholder",
      "geometry": {"type": "stl", "file": "blankholder.stl", "unit": "mm"},
      "flip_normals": true,
      "motion": {"type": "prescribed", "axis": [0, 0, -2], "stroke": 2}
    }
  ],
  "boundary": {"clamp": "translations"}
}"#;

/// The motions of MINIMAL with SPEC.md's defaults: V = 2000 mm/s and the ADR's tr = 1 ms.
fn minimal_motions() -> [PrescribedMotion; 2] {
    [
        PrescribedMotion {
            axis: [0.0, 0.0, 1.0],
            stroke: 20.0,
            speed: 2000.0,
            ramp_time: 1.0e-3,
        },
        PrescribedMotion {
            axis: [0.0, 0.0, -2.0],
            stroke: 2.0,
            speed: 2000.0,
            ramp_time: 1.0e-3,
        },
    ]
}

/// Verifies FS-101 AC #5: a project that omits every optional field reads with SPEC.md's
/// defaults (time-step factor 0.9, NIP 7, hourglass coefficients 0.05, the tool speed
/// 2000 mm/s), ADR-0009's ramp time (1 ms) and number of output states (20), and the end
/// time at the end of the last motion, the largest S/V + tr, kept as the rule.
#[test]
fn omitted_optional_fields_read_with_their_defaults() {
    let project = read(MINIMAL).expect("the minimal project reads");
    let [punch, blankholder] = minimal_motions();
    assert_eq!(project.tools[0].motion, Motion::Prescribed(punch));
    assert_eq!(project.tools[1].motion, Motion::Fixed);
    assert_eq!(project.tools[2].motion, Motion::Prescribed(blankholder));

    let forming = &project.forming;
    assert_eq!(forming.time_step_factor, 0.9);
    assert_eq!(forming.thickness_integration_points, 7);
    assert_eq!(
        forming.hourglass,
        Hourglass {
            membrane: 0.05,
            bending: 0.05,
            transverse: 0.05
        }
    );
    assert_eq!(forming.output_states, 20);
    // The punch's motion ends last: S/V + tr = 20/2000 + 0.001 s.
    assert_eq!(forming.end_time, EndTime::EndOfLastMotion);
    assert_eq!(project.end_time(), Some(20.0 / 2000.0 + 1.0e-3));

    // The required fields read as given; integers read as numbers.
    assert_eq!(
        project.blank.shape,
        BlankShape::Rectangle {
            corner: [-50.0, -25.0],
            width: 100.0,
            height: 50.0
        }
    );
    assert_eq!(project.blank.element_size, 4.0);
    assert_eq!(
        project.material.hardening,
        Hardening::Swift {
            k: 550.0,
            eps0: 0.01,
            n: 0.22
        }
    );
    assert_eq!(project.boundary.clamp, Clamp::Translations);
}

/// The defaults are also those of the public constants and of `Forming::default`.
#[test]
fn default_constants_are_specs_defaults() {
    assert_eq!(PrescribedMotion::DEFAULT_SPEED, 2000.0);
    assert_eq!(PrescribedMotion::DEFAULT_RAMP_TIME, 1.0e-3);
    assert_eq!(
        Forming::default(),
        Forming {
            end_time: EndTime::EndOfLastMotion,
            time_step_factor: 0.9,
            thickness_integration_points: 7,
            hourglass: Hourglass {
                membrane: 0.05,
                bending: 0.05,
                transverse: 0.05
            },
            output_states: 20,
        }
    );
}

/// Verifies FS-101 AC #5: to_json writes every default.
#[test]
fn omitted_optional_fields_are_written() {
    let written = read(MINIMAL).expect("the minimal project reads").to_json();
    let value: Value = serde_json::from_str(&written).expect("the written text is JSON");
    let number = |pointer: &str| {
        value
            .pointer(pointer)
            .unwrap_or_else(|| panic!("{pointer} is written in\n{written}"))
            .as_f64()
            .unwrap_or_else(|| panic!("{pointer} is a number"))
    };
    for tool in [0, 2] {
        assert_eq!(number(&format!("/tools/{tool}/motion/speed")), 2000.0);
        assert_eq!(number(&format!("/tools/{tool}/motion/ramp_time")), 1.0e-3);
    }
    assert_eq!(
        value.pointer("/forming/end_time"),
        Some(&json!("end_of_last_motion"))
    );
    assert_eq!(number("/forming/time_step_factor"), 0.9);
    assert_eq!(number("/forming/thickness_integration_points"), 7.0);
    assert_eq!(number("/forming/hourglass/membrane"), 0.05);
    assert_eq!(number("/forming/hourglass/bending"), 0.05);
    assert_eq!(number("/forming/hourglass/transverse"), 0.05);
    assert_eq!(number("/forming/output_states"), 20.0);
    // Counts are written as whole numbers.
    assert!(
        written.contains("\"thickness_integration_points\": 7,"),
        "{written}"
    );
    assert!(written.contains("\"output_states\": 20\n"), "{written}");
}

/// The end time is the end of the motion that ends last, wherever it is in the list.
#[test]
fn default_end_time_is_the_largest_motion_end_in_any_order() {
    // The blankholder's motion made the longest: 30/1000 + 0.004 s.
    let text = MINIMAL.replacen(
        "\"stroke\": 2}",
        "\"stroke\": 30, \"speed\": 1000, \"ramp_time\": 0.004}",
        1,
    );
    let project = read(&text).expect("the project reads");
    assert_eq!(project.forming.end_time, EndTime::EndOfLastMotion);
    assert_eq!(project.end_time(), Some(30.0 / 1000.0 + 0.004));
}

/// The end of the last motion reads the same from the rule written out and from an omitted
/// field, and both write the rule.
#[test]
fn end_of_last_motion_reads_from_the_rule_or_an_omitted_field() {
    let with_rule = MINIMAL.replacen(
        "\"boundary\": {\"clamp\": \"translations\"}",
        "\"boundary\": {\"clamp\": \"translations\"},\n  \"forming\": {\"end_time\": \"end_of_last_motion\"}",
        1,
    );
    let project = read(&with_rule).expect("the project reads");
    assert_eq!(project.forming.end_time, EndTime::EndOfLastMotion);
    assert_eq!(Ok(&project), read(MINIMAL).as_ref());
    assert!(
        project
            .to_json()
            .contains("\"end_time\": \"end_of_last_motion\",")
    );
}

/// A script that changes a stroke in a saved file changes the end of the last motion: the
/// file holds the rule, not the time it gave before.
#[test]
fn end_of_last_motion_follows_a_stroke_changed_in_the_file() {
    let saved = read(MINIMAL).expect("the project reads").to_json();
    assert_eq!(saved.matches("\"stroke\": 20.0,").count(), 1, "{saved}");
    let edited_by_a_script = saved.replacen("\"stroke\": 20.0,", "\"stroke\": 40.0,", 1);
    let project = read(&edited_by_a_script).expect("the edited file reads");
    assert_eq!(project.end_time(), Some(40.0 / 2000.0 + 1.0e-3));
}

#[test]
fn empty_forming_and_hourglass_objects_read_with_their_defaults() {
    let with_empty = MINIMAL.replacen(
        "\"boundary\": {\"clamp\": \"translations\"}",
        "\"boundary\": {\"clamp\": \"translations\"},\n  \"forming\": {\"hourglass\": {}}",
        1,
    );
    assert_eq!(read(&with_empty), read(MINIMAL));
    let one_coefficient = MINIMAL.replacen(
        "\"boundary\": {\"clamp\": \"translations\"}",
        "\"boundary\": {\"clamp\": \"translations\"},\n  \"forming\": {\"hourglass\": {\"bending\": 0.02}}",
        1,
    );
    assert_eq!(
        read(&one_coefficient).expect("reads").forming.hourglass,
        Hourglass {
            membrane: 0.05,
            bending: 0.02,
            transverse: 0.05
        }
    );
}

/// With no tool that moves, or a motion that breaks a rule, there is no end of the last
/// motion: `end_time()` is None, and the project keeps the rule, which the written file
/// holds and reads back.
#[test]
fn end_time_is_none_when_no_motion_ends() {
    let all_fixed = MINIMAL
        .replace(
            "{\"type\": \"prescribed\", \"axis\": [0, 0, 1], \"stroke\": 20}",
            "{\"type\": \"fixed\"}",
        )
        .replace(
            "{\"type\": \"prescribed\", \"axis\": [0, 0, -2], \"stroke\": 2}",
            "{\"type\": \"fixed\"}",
        );
    let zero_speed = MINIMAL.replacen("\"stroke\": 2}", "\"stroke\": 2, \"speed\": 0}", 1);
    for text in [all_fixed, zero_speed] {
        let project = read(&text).expect("the project reads");
        assert_eq!(project.forming.end_time, EndTime::EndOfLastMotion);
        assert_eq!(project.end_time(), None);
        let written = project.to_json();
        assert!(
            written.contains("\"end_time\": \"end_of_last_motion\","),
            "{written}"
        );
        assert_eq!(read(&written), Ok(project));
    }
}

/// An end time given in the file is kept, whatever the motions.
#[test]
fn given_end_time_is_kept() {
    let mut project = example();
    assert_eq!(project.end_time(), Some(0.012));
    prescribed_speed(&mut project, 0.0);
    assert_eq!(project.end_time(), Some(0.012));
}

fn prescribed_speed(project: &mut Project, speed: f64) {
    if let Motion::Prescribed(motion) = &mut project.tools[0].motion {
        motion.speed = speed;
    }
}
