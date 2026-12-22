//! Reading `formsim-project.json`: the format and the version first, then the rest, with the
//! JSON path of every error (ADR-0009).

use std::collections::BTreeSet;
use std::fmt;

use crate::json::{self, Json, Number, Pointer};
use crate::project::{
    Blank, BlankShape, Boundary, Clamp, Forming, Hardening, Hourglass, LengthUnit, Material,
    Motion, PrescribedMotion, Project, Role, Tool, ToolGeometry, YieldFunction,
};

/// Why a project file could not be read. Each message names the place, the cause and the fix.
///
/// Paths are JSON pointers (RFC 6901), such as `/tools/1/motion/stroke`; the empty path is
/// the whole document.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ReadError {
    /// The text is not JSON, or holds a number too large for f64.
    #[error(
        "the project file is not valid JSON: {message} at line {line}, column {column}. Fix: \
         correct the JSON at that place; an editor that checks JSON shows the error"
    )]
    Syntax {
        /// The line of the error, from 1.
        line: usize,
        /// The column of the error, from 1.
        column: usize,
        /// The parser's description of the error.
        message: String,
    },

    /// The `format` field is missing or is not `"formsim-project"`.
    #[error("{}", unknown_format(.found))]
    UnknownFormat {
        /// The value found, as JSON text, or `None` when the field is missing.
        found: Option<String>,
    },

    /// The `version` field is missing or is not a version this crate reads.
    #[error("{}", unsupported_version(.found))]
    UnsupportedVersion {
        /// The value found, as JSON text, or `None` when the field is missing.
        found: Option<String>,
    },

    /// A field that this version of the format does not have.
    #[error(
        "{path}: formsim-project version 0 has no such field. Fix: remove it, or correct its \
         name if it is misspelt"
    )]
    UnknownField {
        /// The field's path.
        path: String,
    },

    /// A field that appears more than once in the same object.
    #[error("{path}: the field appears more than once in its object. Fix: keep one of them")]
    DuplicateField {
        /// The path of the field's second appearance.
        path: String,
    },

    /// A required field is missing.
    #[error("{path}: this field is required, but it is missing. Fix: add it")]
    MissingField {
        /// The missing field's path.
        path: String,
    },

    /// A value of the wrong JSON type, or a name that is not one of the allowed ones.
    #[error("{}: expected {expected}, found {found}. Fix: give {expected} there", place(.path))]
    WrongType {
        /// The value's path.
        path: String,
        /// What the format allows there.
        expected: Expected,
        /// The value found, as JSON text, shortened if it is long.
        found: String,
    },
}

/// What the format expects where [`ReadError::WrongType`] found something else.
///
/// A list rather than English text, so that FS-111 can put each in its string table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expected {
    /// A JSON object.
    Object,
    /// A JSON array.
    Array,
    /// A number.
    Number,
    /// A whole number from 0 to 4294967295, written without a decimal point.
    Count,
    /// A string.
    String,
    /// `true` or `false`.
    Bool,
    /// An array of exactly this many numbers.
    Numbers(usize),
    /// One of these strings.
    OneOf(&'static [&'static str]),
}

impl fmt::Display for Expected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expected::Object => f.write_str("an object"),
            Expected::Array => f.write_str("an array"),
            Expected::Number => f.write_str("a number"),
            Expected::Count => f.write_str("a whole number from 0 to 4294967295"),
            Expected::String => f.write_str("a string"),
            Expected::Bool => f.write_str("true or false"),
            Expected::Numbers(n) => write!(f, "an array of {n} numbers"),
            Expected::OneOf(names) => {
                for (i, name) in names.iter().enumerate() {
                    let separator = match i {
                        0 => "",
                        _ if i + 1 == names.len() => " or ",
                        _ => ", ",
                    };
                    write!(f, "{separator}\"{name}\"")?;
                }
                Ok(())
            }
        }
    }
}

/// The path, or "the project file" for the whole document.
fn place(path: &str) -> &str {
    if path.is_empty() {
        "the project file"
    } else {
        path
    }
}

fn unknown_format(found: &Option<String>) -> String {
    let cause = match found {
        Some(found) => format!("the file's format is {found}"),
        None => "the file has no \"format\" field".to_owned(),
    };
    format!(
        "{cause}, so it is not a FormSim project file (\"format\": \"{}\", version {}). Fix: \
         open a formsim-project.json file; in a file written by hand, set \"format\" to \"{}\"",
        Project::FORMAT,
        Project::VERSION,
        Project::FORMAT
    )
}

fn unsupported_version(found: &Option<String>) -> String {
    let cause = match found {
        Some(found) => format!("the project file has version {found}"),
        None => "the project file has no \"version\" field".to_owned(),
    };
    format!(
        "{cause}, but this FormSim reads formsim-project version {}. Fix: open the file with \
         the FormSim that wrote it, or a newer one; in a file written by hand for version {}, \
         set \"version\" to the number {}",
        Project::VERSION,
        Project::VERSION,
        Project::VERSION
    )
}

impl Project {
    /// Reads a project from the text of a `formsim-project.json` file.
    ///
    /// Checks the format and the version first, before anything else in the document, so
    /// that a newer file gives [`ReadError::UnsupportedVersion`] and not an error about a
    /// field that a newer version added. Then reads the rest, rejecting unknown and duplicate
    /// fields at every level, and fills in the defaults of omitted optional fields
    /// (SPEC.md, Defaults); an omitted end time becomes the end of the last motion
    /// ([`Project::end_time`]). It does not validate values: [`Project::validate`] does.
    ///
    /// A UTF-8 byte order mark at the start is ignored.
    ///
    /// # Errors
    ///
    /// The first [`ReadError`] found: syntax, then format and version, then for each object
    /// from the top down, its duplicate fields, the `type` of a choice between kinds, its
    /// unknown fields, and its fields in the order of the format.
    pub fn from_json(text: &str) -> Result<Project, ReadError> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let document = json::parse(text)?;
        let root = Object::new(&document, Pointer::root())?;
        format_and_version(&root)?;
        root.plain(&[
            "format", "version", "blank", "material", "tools", "boundary", "forming",
        ])?;
        let mut project = Project {
            blank: blank(root.object("blank")?)?,
            material: material(root.object("material")?)?,
            tools: root
                .array("tools")?
                .map(|(item, path)| tool(Object::new(item, path)?))
                .collect::<Result<_, _>>()?,
            boundary: boundary(root.object("boundary")?)?,
            forming: forming(root.optional_object("forming")?)?,
        };
        project.forming.end_time = project.end_time();
        Ok(project)
    }
}

/// A value that the file gives by name, such as a tool's role.
pub(crate) trait Named: Copy + PartialEq + 'static {
    /// Every name, in the order of [`Named::ALL`]: what [`Expected::OneOf`] lists.
    const NAMES: &'static [&'static str];
    /// Every value.
    const ALL: &'static [Self];

    /// The value's name in the file.
    fn name(self) -> &'static str;

    /// The value with this name.
    fn from_name(name: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|value| value.name() == name)
    }
}

impl Named for Role {
    const NAMES: &'static [&'static str] = &["die", "punch", "blankholder"];
    const ALL: &'static [Self] = &[Role::Die, Role::Punch, Role::Blankholder];

    fn name(self) -> &'static str {
        match self {
            Role::Die => "die",
            Role::Punch => "punch",
            Role::Blankholder => "blankholder",
        }
    }
}

impl Named for LengthUnit {
    const NAMES: &'static [&'static str] = &["mm", "m", "inch"];
    const ALL: &'static [Self] = &[LengthUnit::Mm, LengthUnit::M, LengthUnit::Inch];

    fn name(self) -> &'static str {
        match self {
            LengthUnit::Mm => "mm",
            LengthUnit::M => "m",
            LengthUnit::Inch => "inch",
        }
    }
}

impl Named for Clamp {
    const NAMES: &'static [&'static str] = &["none", "translations", "all"];
    const ALL: &'static [Self] = &[Clamp::None, Clamp::Translations, Clamp::All];

    fn name(self) -> &'static str {
        match self {
            Clamp::None => "none",
            Clamp::Translations => "translations",
            Clamp::All => "all",
        }
    }
}

// The kinds of each choice between kinds: the values of its `type` field.
const SHAPES: &[&str] = &["rectangle", "circle"];
const YIELD_FUNCTIONS: &[&str] = &["von_mises"];
const HARDENINGS: &[&str] = &["table", "swift"];
const GEOMETRIES: &[&str] = &["stl"];
const MOTIONS: &[&str] = &["fixed", "prescribed"];

/// Checks `format`, then `version`, before anything else in the document.
fn format_and_version(root: &Object<'_>) -> Result<(), ReadError> {
    match root.single("format")? {
        Some(Json::String(format)) if format == Project::FORMAT => {}
        found => {
            return Err(ReadError::UnknownFormat {
                found: found.map(json::found),
            });
        }
    }
    match root.single("version")? {
        Some(Json::Number(Number::UInt(version))) if *version == Project::VERSION => Ok(()),
        found => Err(ReadError::UnsupportedVersion {
            found: found.map(json::found),
        }),
    }
}

fn blank(blank: Object<'_>) -> Result<Blank, ReadError> {
    blank.plain(&["shape", "z", "thickness", "element_size"])?;
    Ok(Blank {
        shape: shape(blank.object("shape")?)?,
        z: blank.number("z")?,
        thickness: blank.number("thickness")?,
        element_size: blank.number("element_size")?,
    })
}

fn shape(shape: Object<'_>) -> Result<BlankShape, ReadError> {
    if shape.kind(SHAPES)? == "rectangle" {
        shape.only(&["type", "corner", "width", "height"])?;
        Ok(BlankShape::Rectangle {
            corner: shape.numbers("corner")?,
            width: shape.number("width")?,
            height: shape.number("height")?,
        })
    } else {
        shape.only(&["type", "centre", "radius"])?;
        Ok(BlankShape::Circle {
            centre: shape.numbers("centre")?,
            radius: shape.number("radius")?,
        })
    }
}

fn material(material: Object<'_>) -> Result<Material, ReadError> {
    material.plain(&[
        "density",
        "youngs_modulus",
        "poissons_ratio",
        "yield_function",
        "hardening",
    ])?;
    Ok(Material {
        density: material.number("density")?,
        youngs_modulus: material.number("youngs_modulus")?,
        poissons_ratio: material.number("poissons_ratio")?,
        yield_function: yield_function(material.object("yield_function")?)?,
        hardening: hardening(material.object("hardening")?)?,
    })
}

fn yield_function(yield_function: Object<'_>) -> Result<YieldFunction, ReadError> {
    // Von Mises is the only kind of version 0.
    yield_function.kind(YIELD_FUNCTIONS)?;
    yield_function.only(&["type"])?;
    Ok(YieldFunction::VonMises)
}

fn hardening(hardening: Object<'_>) -> Result<Hardening, ReadError> {
    if hardening.kind(HARDENINGS)? == "table" {
        hardening.only(&["type", "points"])?;
        let points = hardening
            .array("points")?
            .map(|(item, path)| numbers(item, path).map(|[strain, stress]| (strain, stress)))
            .collect::<Result<_, _>>()?;
        Ok(Hardening::Table { points })
    } else {
        hardening.only(&["type", "k", "eps0", "n"])?;
        Ok(Hardening::Swift {
            k: hardening.number("k")?,
            eps0: hardening.number("eps0")?,
            n: hardening.number("n")?,
        })
    }
}

fn tool(tool: Object<'_>) -> Result<Tool, ReadError> {
    tool.plain(&["name", "role", "geometry", "flip_normals", "motion"])?;
    Ok(Tool {
        name: tool.string("name")?,
        role: tool.named("role")?,
        geometry: geometry(tool.object("geometry")?)?,
        flip_normals: tool.boolean("flip_normals")?,
        motion: motion(tool.object("motion")?)?,
    })
}

fn geometry(geometry: Object<'_>) -> Result<ToolGeometry, ReadError> {
    // STL is the only kind of version 0.
    geometry.kind(GEOMETRIES)?;
    geometry.only(&["type", "file", "unit"])?;
    Ok(ToolGeometry::Stl {
        file: geometry.string("file")?,
        unit: geometry.named("unit")?,
    })
}

fn motion(motion: Object<'_>) -> Result<Motion, ReadError> {
    if motion.kind(MOTIONS)? == "fixed" {
        motion.only(&["type"])?;
        Ok(Motion::Fixed)
    } else {
        motion.only(&["type", "axis", "stroke", "speed", "ramp_time"])?;
        Ok(Motion::Prescribed(PrescribedMotion {
            axis: motion.numbers("axis")?,
            stroke: motion.number("stroke")?,
            speed: motion.number_or("speed", PrescribedMotion::DEFAULT_SPEED)?,
            ramp_time: motion.number_or("ramp_time", PrescribedMotion::DEFAULT_RAMP_TIME)?,
        }))
    }
}

fn boundary(boundary: Object<'_>) -> Result<Boundary, ReadError> {
    boundary.plain(&["clamp"])?;
    Ok(Boundary {
        clamp: boundary.named("clamp")?,
    })
}

fn forming(forming: Option<Object<'_>>) -> Result<Forming, ReadError> {
    let Some(forming) = forming else {
        return Ok(Forming::default());
    };
    forming.plain(&[
        "end_time",
        "time_step_factor",
        "thickness_integration_points",
        "hourglass",
        "output_states",
    ])?;
    Ok(Forming {
        end_time: forming.optional_number("end_time")?,
        time_step_factor: forming
            .number_or("time_step_factor", Forming::DEFAULT_TIME_STEP_FACTOR)?,
        thickness_integration_points: forming.count_or(
            "thickness_integration_points",
            Forming::DEFAULT_THICKNESS_INTEGRATION_POINTS,
        )?,
        hourglass: hourglass(forming.optional_object("hourglass")?)?,
        output_states: forming.count_or("output_states", Forming::DEFAULT_OUTPUT_STATES)?,
    })
}

fn hourglass(hourglass: Option<Object<'_>>) -> Result<Hourglass, ReadError> {
    let Some(hourglass) = hourglass else {
        return Ok(Hourglass::default());
    };
    hourglass.plain(&["membrane", "bending", "transverse"])?;
    Ok(Hourglass {
        membrane: hourglass.number_or("membrane", Hourglass::DEFAULT_COEFFICIENT)?,
        bending: hourglass.number_or("bending", Hourglass::DEFAULT_COEFFICIENT)?,
        transverse: hourglass.number_or("transverse", Hourglass::DEFAULT_COEFFICIENT)?,
    })
}

/// An object of the file, which the reader takes apart field by field.
struct Object<'a> {
    path: Pointer,
    members: &'a [(String, Json)],
}

impl<'a> Object<'a> {
    /// The object `value` at `path`.
    fn new(value: &'a Json, path: Pointer) -> Result<Self, ReadError> {
        match value {
            Json::Object(members) => Ok(Object { path, members }),
            _ => Err(wrong_type(path, Expected::Object, value)),
        }
    }

    /// Checks an object without a `type`: no field twice, and no field but `known`.
    fn plain(&self, known: &[&str]) -> Result<(), ReadError> {
        self.no_duplicates()?;
        self.only(known)
    }

    /// Checks a choice between kinds: no field twice, and a `type` that is one of `kinds`,
    /// which it returns. The fields that the kind allows are checked after it, with
    /// [`Object::only`].
    fn kind(&self, kinds: &'static [&'static str]) -> Result<&'static str, ReadError> {
        self.no_duplicates()?;
        let (value, path) = self.field("type")?;
        let kind = match value {
            Json::String(name) => kinds.iter().copied().find(|kind| kind == name),
            _ => None,
        };
        kind.ok_or_else(|| wrong_type(path, Expected::OneOf(kinds), value))
    }

    /// Fails with [`ReadError::DuplicateField`] at the first field that appears a second time.
    fn no_duplicates(&self) -> Result<(), ReadError> {
        let mut seen = BTreeSet::new();
        match self
            .members
            .iter()
            .find(|(key, _)| !seen.insert(key.as_str()))
        {
            Some((key, _)) => Err(ReadError::DuplicateField {
                path: self.path.key(key).into_string(),
            }),
            None => Ok(()),
        }
    }

    /// Fails with [`ReadError::UnknownField`] at the first field, in document order, that is
    /// not one of `known`.
    fn only(&self, known: &[&str]) -> Result<(), ReadError> {
        match self
            .members
            .iter()
            .find(|(key, _)| !known.contains(&key.as_str()))
        {
            Some((key, _)) => Err(ReadError::UnknownField {
                path: self.path.key(key).into_string(),
            }),
            None => Ok(()),
        }
    }

    /// The value of the field `key`, which may not appear twice, or `None` without it.
    fn single(&self, key: &str) -> Result<Option<&'a Json>, ReadError> {
        let mut values = self
            .members
            .iter()
            .filter(|(k, _)| k == key)
            .map(|(_, value)| value);
        let first = values.next();
        match values.next() {
            Some(_) => Err(ReadError::DuplicateField {
                path: self.path.key(key).into_string(),
            }),
            None => Ok(first),
        }
    }

    /// The value and the path of the optional field `key`.
    fn get(&self, key: &str) -> Option<(&'a Json, Pointer)> {
        self.members
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, value)| (value, self.path.key(key)))
    }

    /// The value and the path of the required field `key`.
    fn field(&self, key: &str) -> Result<(&'a Json, Pointer), ReadError> {
        self.get(key).ok_or_else(|| ReadError::MissingField {
            path: self.path.key(key).into_string(),
        })
    }

    fn object(&self, key: &str) -> Result<Object<'a>, ReadError> {
        let (value, path) = self.field(key)?;
        Object::new(value, path)
    }

    fn optional_object(&self, key: &str) -> Result<Option<Object<'a>>, ReadError> {
        self.get(key)
            .map(|(value, path)| Object::new(value, path))
            .transpose()
    }

    /// The items of the array `key`, each with its path.
    fn array(
        &self,
        key: &str,
    ) -> Result<impl Iterator<Item = (&'a Json, Pointer)> + use<'a>, ReadError> {
        let (value, path) = self.field(key)?;
        match value {
            Json::Array(items) => Ok(items
                .iter()
                .enumerate()
                .map(move |(i, item)| (item, path.index(i)))),
            _ => Err(wrong_type(path, Expected::Array, value)),
        }
    }

    fn number(&self, key: &str) -> Result<f64, ReadError> {
        let (value, path) = self.field(key)?;
        number(value, path)
    }

    fn optional_number(&self, key: &str) -> Result<Option<f64>, ReadError> {
        self.get(key)
            .map(|(value, path)| number(value, path))
            .transpose()
    }

    fn number_or(&self, key: &str, default: f64) -> Result<f64, ReadError> {
        Ok(self.optional_number(key)?.unwrap_or(default))
    }

    fn numbers<const N: usize>(&self, key: &str) -> Result<[f64; N], ReadError> {
        let (value, path) = self.field(key)?;
        numbers(value, path)
    }

    fn count_or(&self, key: &str, default: u32) -> Result<u32, ReadError> {
        let Some((value, path)) = self.get(key) else {
            return Ok(default);
        };
        match value {
            Json::Number(Number::UInt(n)) => u32::try_from(*n).ok(),
            _ => None,
        }
        .ok_or_else(|| wrong_type(path, Expected::Count, value))
    }

    fn string(&self, key: &str) -> Result<String, ReadError> {
        match self.field(key)? {
            (Json::String(s), _) => Ok(s.clone()),
            (value, path) => Err(wrong_type(path, Expected::String, value)),
        }
    }

    fn boolean(&self, key: &str) -> Result<bool, ReadError> {
        match self.field(key)? {
            (Json::Bool(b), _) => Ok(*b),
            (value, path) => Err(wrong_type(path, Expected::Bool, value)),
        }
    }

    fn named<T: Named>(&self, key: &str) -> Result<T, ReadError> {
        let (value, path) = self.field(key)?;
        let named = match value {
            Json::String(name) => T::from_name(name),
            _ => None,
        };
        named.ok_or_else(|| wrong_type(path, Expected::OneOf(T::NAMES), value))
    }
}

fn number(value: &Json, path: Pointer) -> Result<f64, ReadError> {
    match value {
        Json::Number(n) => Ok(n.to_f64()),
        _ => Err(wrong_type(path, Expected::Number, value)),
    }
}

/// An array of exactly `N` numbers.
fn numbers<const N: usize>(value: &Json, path: Pointer) -> Result<[f64; N], ReadError> {
    let items = match value {
        Json::Array(items) if items.len() == N => items,
        _ => return Err(wrong_type(path, Expected::Numbers(N), value)),
    };
    let mut numbers = [0.0; N];
    for (i, (item, x)) in items.iter().zip(&mut numbers).enumerate() {
        *x = number(item, path.index(i))?;
    }
    Ok(numbers)
}

fn wrong_type(path: Pointer, expected: Expected, value: &Json) -> ReadError {
    ReadError::WrongType {
        path: path.into_string(),
        expected,
        found: json::found(value),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names<T: Named>() -> Vec<&'static str> {
        T::ALL.iter().map(|value| value.name()).collect()
    }

    #[test]
    fn names_list_every_value_in_order() {
        assert_eq!(names::<Role>(), Role::NAMES);
        assert_eq!(names::<LengthUnit>(), LengthUnit::NAMES);
        assert_eq!(names::<Clamp>(), Clamp::NAMES);
        assert_eq!(Role::from_name("blankholder"), Some(Role::Blankholder));
        assert_eq!(Role::from_name("Punch"), None);
    }
}
