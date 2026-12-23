//! A JSON tree that keeps the members of an object in document order, duplicates included,
//! with serde_json as its parser and a printer of FormSim's own layout.
//!
//! serde_json's own `Value` sorts the members of an object and keeps only the last of a
//! duplicated name, so the reader could neither name the first unknown field in document
//! order nor reject a duplicated field.

use std::fmt;

use serde::de::{Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};

use crate::read::ReadError;

/// A JSON value.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Json {
    Null,
    Bool(bool),
    Number(Number),
    String(String),
    Array(Vec<Json>),
    /// The members in document order, duplicated names included.
    Object(Vec<(String, Json)>),
}

/// A JSON number as serde_json parsed it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Number {
    /// An integer without a decimal point or exponent, from 0 to u64::MAX.
    UInt(u64),
    /// A negative integer without a decimal point or exponent, from i64::MIN.
    NegInt(i64),
    /// Any other number: with a decimal point or an exponent, or an integer out of range.
    Float(f64),
}

impl Number {
    /// The number as f64: integers convert to the nearest f64.
    pub(crate) fn to_f64(self) -> f64 {
        match self {
            Number::UInt(n) => n as f64,
            Number::NegInt(n) => n as f64,
            Number::Float(x) => x,
        }
    }
}

impl<'de> Deserialize<'de> for Json {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(JsonVisitor)
    }
}

/// Builds a [`Json`] from what serde_json's parser reports, keeping every object member.
struct JsonVisitor;

impl<'de> Visitor<'de> for JsonVisitor {
    type Value = Json;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a JSON value")
    }

    fn visit_unit<E>(self) -> Result<Json, E> {
        Ok(Json::Null)
    }

    fn visit_bool<E>(self, value: bool) -> Result<Json, E> {
        Ok(Json::Bool(value))
    }

    fn visit_u64<E>(self, value: u64) -> Result<Json, E> {
        Ok(Json::Number(Number::UInt(value)))
    }

    fn visit_i64<E>(self, value: i64) -> Result<Json, E> {
        // serde_json reports a non-negative integer through visit_u64; this keeps one form
        // for each integer whatever the deserializer.
        Ok(Json::Number(match u64::try_from(value) {
            Ok(value) => Number::UInt(value),
            Err(_) => Number::NegInt(value),
        }))
    }

    fn visit_f64<E>(self, value: f64) -> Result<Json, E> {
        Ok(Json::Number(Number::Float(value)))
    }

    fn visit_str<E>(self, value: &str) -> Result<Json, E> {
        Ok(Json::String(value.to_owned()))
    }

    fn visit_string<E>(self, value: String) -> Result<Json, E> {
        Ok(Json::String(value))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Json, A::Error> {
        let mut items = Vec::new();
        while let Some(item) = seq.next_element()? {
            items.push(item);
        }
        Ok(Json::Array(items))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Json, A::Error> {
        let mut members = Vec::new();
        while let Some(member) = map.next_entry::<String, Json>()? {
            members.push(member);
        }
        Ok(Json::Object(members))
    }
}

/// Parses JSON text into a tree.
///
/// # Errors
///
/// [`ReadError::Syntax`] with serde_json's message, and the line and the column in characters
/// of the place at fault.
pub(crate) fn parse(text: &str) -> Result<Json, ReadError> {
    serde_json::from_str(text).map_err(|error| {
        let (line, bytes) = (error.line(), error.column());
        let message = error.to_string();
        // serde_json ends its message with the position, which the error gives separately.
        let message = match message.strip_suffix(&format!(" at line {line} column {bytes}")) {
            Some(cause) => cause.to_owned(),
            None => message,
        };
        let (line, column) = char_place(text, line, bytes, error.is_eof());
        ReadError::Syntax {
            line,
            column,
            message,
        }
    })
}

/// The line and the column, in characters from 1, of serde_json's line (from 1) and column
/// in bytes; `at_end` tells whether the error is that the text ended too early.
///
/// serde_json's column counts the bytes of the line up to the byte at fault, that byte
/// included, so the column is that of the character holding the byte. Right after a line
/// break it is 0, which has two meanings:
///
/// - at the end of a text that ends with a line break: column 1 of the empty last line;
/// - otherwise the line break itself is at fault, such as one inside a string: the line
///   before, one column after its last character.
fn char_place(text: &str, line: usize, bytes: usize, at_end: bool) -> (usize, usize) {
    if bytes == 0 && line > 1 && !at_end {
        let before = text.split('\n').nth(line - 2).unwrap_or("");
        return (line - 1, before.chars().count() + 1);
    }
    let line_text = text.split('\n').nth(line.saturating_sub(1)).unwrap_or("");
    let column = line_text
        .char_indices()
        .take_while(|&(i, _)| i < bytes)
        .count()
        .max(1);
    (line, column)
}

/// The value as FormSim writes it: objects and arrays one member per line, indented by two
/// spaces, except arrays of scalars, which stay on one line; `\n` line ends and a final
/// newline.
pub(crate) fn write(value: &Json) -> String {
    let mut text = String::new();
    write_value(&mut text, value, 0);
    text.push('\n');
    text
}

/// Appends `value`, whose first line starts at the current position and whose later lines
/// are indented by `indent` levels.
fn write_value(text: &mut String, value: &Json, indent: usize) {
    match value {
        Json::Array(items) if items.iter().all(is_scalar) => {
            text.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    text.push_str(", ");
                }
                write_value(text, item, indent);
            }
            text.push(']');
        }
        Json::Array(items) => {
            text.push('[');
            for (i, item) in items.iter().enumerate() {
                text.push_str(if i > 0 { ",\n" } else { "\n" });
                push_indent(text, indent + 1);
                write_value(text, item, indent + 1);
            }
            text.push('\n');
            push_indent(text, indent);
            text.push(']');
        }
        Json::Object(members) if members.is_empty() => text.push_str("{}"),
        Json::Object(members) => {
            text.push('{');
            for (i, (key, member)) in members.iter().enumerate() {
                text.push_str(if i > 0 { ",\n" } else { "\n" });
                push_indent(text, indent + 1);
                push_string(text, key);
                text.push_str(": ");
                write_value(text, member, indent + 1);
            }
            text.push('\n');
            push_indent(text, indent);
            text.push('}');
        }
        scalar => push_scalar(text, scalar),
    }
}

fn is_scalar(value: &Json) -> bool {
    !matches!(value, Json::Array(_) | Json::Object(_))
}

fn push_indent(text: &mut String, indent: usize) {
    for _ in 0..indent {
        text.push_str("  ");
    }
}

/// Appends a scalar. A number that is not finite becomes `null`: JSON has no NaN or infinity.
fn push_scalar(text: &mut String, value: &Json) {
    match value {
        Json::Null => text.push_str("null"),
        Json::Bool(value) => text.push_str(if *value { "true" } else { "false" }),
        Json::Number(Number::UInt(n)) => text.push_str(&n.to_string()),
        Json::Number(Number::NegInt(n)) => text.push_str(&n.to_string()),
        // serde_json writes a finite f64 in the shortest form that reads back to the same
        // value, with a decimal point or an exponent, so that it reads back as a float.
        Json::Number(Number::Float(x)) => match serde_json::Number::from_f64(*x) {
            Some(number) => text.push_str(&number.to_string()),
            None => text.push_str("null"),
        },
        Json::String(s) => push_string(text, s),
        // Not called with these; written on one line if it were.
        Json::Array(_) | Json::Object(_) => write_compact(text, value),
    }
}

/// Appends `s` as a JSON string, escaped as serde_json escapes it.
fn push_string(text: &mut String, s: &str) {
    text.push_str(&serde_json::Value::String(s.to_owned()).to_string());
}

/// The value as compact JSON text on one line, cut to [`FOUND_CHARS`] characters and `…`, for
/// the `found` part of an error.
pub(crate) fn found(value: &Json) -> String {
    let mut text = String::new();
    write_compact(&mut text, value);
    match text.char_indices().nth(FOUND_CHARS) {
        Some((cut, _)) => {
            text.truncate(cut);
            text.push('…');
            text
        }
        None => text,
    }
}

fn write_compact(text: &mut String, value: &Json) {
    match value {
        Json::Array(items) => {
            text.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    text.push_str(", ");
                }
                write_compact(text, item);
            }
            text.push(']');
        }
        Json::Object(members) => {
            text.push('{');
            for (i, (key, member)) in members.iter().enumerate() {
                if i > 0 {
                    text.push_str(", ");
                }
                push_string(text, key);
                text.push_str(": ");
                write_compact(text, member);
            }
            text.push('}');
        }
        scalar => push_scalar(text, scalar),
    }
}

/// The number of characters of a value that an error quotes before it cuts the value short.
pub(crate) const FOUND_CHARS: usize = 60;

/// A JSON pointer (RFC 6901), such as `/tools/1/motion/stroke`; the empty pointer is the
/// whole document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Pointer(String);

impl Pointer {
    /// The whole document.
    pub(crate) fn root() -> Self {
        Pointer(String::new())
    }

    /// The member `key` of the object here, with `~` and `/` escaped as `~0` and `~1`.
    pub(crate) fn key(&self, key: &str) -> Self {
        let mut path = String::with_capacity(self.0.len() + key.len() + 1);
        path.push_str(&self.0);
        path.push('/');
        for c in key.chars() {
            match c {
                '~' => path.push_str("~0"),
                '/' => path.push_str("~1"),
                c => path.push(c),
            }
        }
        Pointer(path)
    }

    /// The item `index` of the array here.
    pub(crate) fn index(&self, index: usize) -> Self {
        Pointer(format!("{}/{index}", self.0))
    }

    /// The pointer as text.
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }

    /// The pointer as text, taken out.
    pub(crate) fn into_string(self) -> String {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn int(n: u64) -> Json {
        Json::Number(Number::UInt(n))
    }

    fn float(x: f64) -> Json {
        Json::Number(Number::Float(x))
    }

    fn string(s: &str) -> Json {
        Json::String(s.to_owned())
    }

    fn object(members: Vec<(&str, Json)>) -> Json {
        Json::Object(
            members
                .into_iter()
                .map(|(key, value)| (key.to_owned(), value))
                .collect(),
        )
    }

    #[test]
    fn objects_keep_document_order_and_duplicates() {
        let parsed = parse(r#"{"b": 1, "a": {"y": 2, "x": 3}, "b": 4}"#).unwrap();
        let expected = object(vec![
            ("b", int(1)),
            ("a", object(vec![("y", int(2)), ("x", int(3))])),
            ("b", int(4)),
        ]);
        assert_eq!(parsed, expected);
    }

    #[test]
    fn scalars_parse_to_their_kinds() {
        let parsed = parse(r#"[null, true, false, "sé\n", 7, -7, 7.0, 7e0, -0, 1e-400]"#);
        let expected = Json::Array(vec![
            Json::Null,
            Json::Bool(true),
            Json::Bool(false),
            string("sé\n"),
            int(7),
            Json::Number(Number::NegInt(-7)),
            float(7.0),
            float(7.0),
            float(-0.0),
            float(0.0),
        ]);
        assert_eq!(parsed.unwrap(), expected);
        // -0 keeps its sign: PartialEq alone would accept +0.
        let Json::Array(items) = parse("[-0]").unwrap() else {
            panic!("not an array")
        };
        let Json::Number(Number::Float(zero)) = items[0] else {
            panic!("-0 is not a float: {:?}", items[0])
        };
        assert!(zero == 0.0 && zero.is_sign_negative());
    }

    #[test]
    fn integers_beyond_u64_parse_as_floats() {
        let parsed = parse("[18446744073709551615, 18446744073709551616, -9223372036854775809]");
        let expected = Json::Array(vec![
            int(u64::MAX),
            float(18446744073709551616.0),
            float(-9223372036854775809.0),
        ]);
        assert_eq!(parsed.unwrap(), expected);
    }

    #[test]
    fn numbers_convert_to_f64() {
        assert_eq!(Number::UInt(3).to_f64(), 3.0);
        assert_eq!(Number::NegInt(-3).to_f64(), -3.0);
        assert_eq!(Number::Float(0.25).to_f64(), 0.25);
        // 2^53 + 1 has no f64; it rounds to even, 2^53.
        assert_eq!(
            Number::UInt(9_007_199_254_740_993).to_f64(),
            9_007_199_254_740_992.0
        );
    }

    #[test]
    fn syntax_errors_give_line_column_and_message() {
        // The `x` on line 3, column 3 cannot start a JSON value.
        let error = parse("{\n  \"a\": 1,\n  x\n}").unwrap_err();
        let ReadError::Syntax {
            line,
            column,
            message,
        } = error
        else {
            panic!("not a syntax error: {error:?}")
        };
        assert_eq!((line, column), (3, 3));
        assert!(!message.is_empty());
        assert!(
            !message.contains("line 3"),
            "the position is not repeated in the message: {message}"
        );
    }

    fn line_and_column(text: &str) -> (usize, usize, String) {
        match parse(text) {
            Err(ReadError::Syntax {
                line,
                column,
                message,
            }) => (line, column, message),
            other => panic!("{text:?} gives {other:?}"),
        }
    }

    /// Columns count characters from 1, not bytes: `å` takes two bytes, and the `x` is the
    /// 9th character. A line break at fault is at the end of its line, one column after the
    /// last character: line 1 of `{"a": tr` has 8 characters, so its line break is at
    /// column 9. At the end of the text the column is that of the last character, or 1 on an
    /// empty last line.
    #[test]
    fn syntax_error_columns_count_characters_from_1() {
        for (text, place) in [
            ("{\"å\": 1 x}", (1, 9)),
            ("{\n\"ÅÄÖ\": 1,\n\"ö\" x}", (3, 5)),
            // A line break inside a string, such as one pasted into a name.
            ("{\"a\": \"x\ny\"}", (1, 9)),
            ("{\"å\": \"x\ny\"}", (1, 9)),
            // A line break where a literal goes on: `tr` is not `true`.
            ("{\"a\": tr\nue}", (1, 9)),
            ("{\"abc\": 1,\n\"d\": tru\n}", (2, 9)),
            // The line break at fault is the last character of the text.
            ("{\"a\": tr\n", (1, 9)),
            ("{", (1, 1)),
            ("{\n", (2, 1)),
            ("{\n\n", (3, 1)),
            ("{\n  ", (2, 2)),
            ("", (1, 1)),
        ] {
            let (line, column, message) = line_and_column(text);
            assert_eq!((line, column), place, "{text:?}");
            assert!(!message.contains(" at line "), "{text:?}: {message}");
        }
    }

    #[test]
    fn numbers_beyond_f64_and_trailing_text_are_syntax_errors() {
        for text in [
            "[1e400]",
            "[-1e400]",
            "{} x",
            "",
            "[1, ]",
            "{\"a\" 1}",
            "NaN",
            "[Infinity]",
        ] {
            assert!(
                matches!(parse(text), Err(ReadError::Syntax { .. })),
                "{text:?} gives {:?}",
                parse(text)
            );
        }
    }

    #[test]
    fn writes_objects_and_nested_arrays_one_member_per_line() {
        let value = object(vec![
            ("name", string("a \"quoted\" name\\")),
            ("empty object", object(vec![])),
            ("empty array", Json::Array(vec![])),
            ("point", Json::Array(vec![float(0.5), int(2), Json::Null])),
            (
                "points",
                Json::Array(vec![
                    Json::Array(vec![float(0.0), float(300.0)]),
                    Json::Array(vec![float(0.01), float(340.0)]),
                ]),
            ),
            (
                "list",
                Json::Array(vec![object(vec![("on", Json::Bool(true))]), int(1)]),
            ),
        ]);
        let expected = concat!(
            "{\n",
            "  \"name\": \"a \\\"quoted\\\" name\\\\\",\n",
            "  \"empty object\": {},\n",
            "  \"empty array\": [],\n",
            "  \"point\": [0.5, 2, null],\n",
            "  \"points\": [\n",
            "    [0.0, 300.0],\n",
            "    [0.01, 340.0]\n",
            "  ],\n",
            "  \"list\": [\n",
            "    {\n",
            "      \"on\": true\n",
            "    },\n",
            "    1\n",
            "  ]\n",
            "}\n",
        );
        assert_eq!(write(&value), expected);
    }

    #[test]
    fn writes_numbers_in_their_shortest_round_trip_form() {
        let value = Json::Array(vec![
            float(0.1),
            float(7.85e-9),
            float(5e-324),
            float(1e300),
            float(2000.0),
            float(-0.0),
            int(u64::MAX),
            Json::Number(Number::NegInt(i64::MIN)),
        ]);
        // The shortest digits that read back to the same f64; serde_json writes the sign of a
        // positive exponent, which JSON allows.
        let expected = "[0.1, 7.85e-9, 5e-324, 1e+300, 2000.0, -0.0, 18446744073709551615, \
                        -9223372036854775808]\n";
        assert_eq!(write(&value), expected);
        assert_eq!(parse(expected).unwrap(), value);
    }

    #[test]
    fn writes_non_finite_numbers_as_null() {
        let value = Json::Array(vec![
            float(f64::NAN),
            float(f64::INFINITY),
            float(f64::NEG_INFINITY),
        ]);
        assert_eq!(write(&value), "[null, null, null]\n");
    }

    #[test]
    fn writes_control_characters_and_unicode_as_json_strings() {
        let value = string("tab\tline\nbell\u{7} é ∑");
        assert_eq!(write(&value), "\"tab\\tline\\nbell\\u0007 é ∑\"\n");
        assert_eq!(parse(&write(&value)).unwrap(), value);
    }

    #[test]
    fn found_quotes_scalars_as_json_text() {
        assert_eq!(found(&Json::Null), "null");
        assert_eq!(found(&Json::Bool(false)), "false");
        assert_eq!(found(&int(1)), "1");
        assert_eq!(found(&Json::Number(Number::NegInt(-1))), "-1");
        assert_eq!(found(&float(0.0)), "0.0");
        assert_eq!(found(&string("0")), "\"0\"");
        assert_eq!(found(&object(vec![("a", int(1))])), "{\"a\": 1}");
        assert_eq!(found(&Json::Array(vec![int(1), int(2)])), "[1, 2]");
    }

    #[test]
    fn pointers_escape_tilde_and_slash() {
        let root = Pointer::root();
        assert_eq!(root.as_str(), "");
        assert_eq!(
            root.key("tools").index(1).key("motion").as_str(),
            "/tools/1/motion"
        );
        // RFC 6901: `~` becomes `~0` before `/` becomes `~1`, so `~1` in a key is `~01`.
        assert_eq!(root.key("a/b~c~1").as_str(), "/a~1b~0c~01");
        assert_eq!(root.key("").as_str(), "/");
    }

    #[test]
    fn found_cuts_long_values_short() {
        let long = string(&"x".repeat(200));
        let text = found(&long);
        assert_eq!(text.chars().count(), FOUND_CHARS + 1);
        assert!(text.starts_with("\"xxx") && text.ends_with('…'), "{text}");
        // Cutting counts characters, not bytes, so a multi-byte character is never split.
        let wide = string(&"é".repeat(200));
        assert_eq!(found(&wide).chars().count(), FOUND_CHARS + 1);
    }
}
