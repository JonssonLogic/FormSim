//! Projects: the project file and its STL files, the project's diagnostics in document order,
//! and its end time.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use formsim_core::math::Vec2;
use formsim_geom::{LengthUnit as GeomUnit, TriMesh, read_stl};
use formsim_material::Elastic;
use formsim_mesh::{Circle, QuadMesh, Rectangle};
use formsim_model::{self as model, BlankShape, LengthUnit, ToolGeometry};

use crate::diagnostic::Diagnostic;
use crate::map;
use crate::strings::{Num, api};

/// The name of the project file in a project folder (docs/formats/project.md).
const PROJECT_FILE: &str = "formsim-project.json";

/// The density above which a value looks like one in kg/m³, in t/mm³: no metal reaches
/// 1e-6 t/mm³ (1e6 kg/m³), and a density in kg/m³ is of the order of 1000 (FS-101).
const DENSITY_LIMIT: f64 = 1.0e-6;

/// A project: its file, read, and the tools' surfaces from their STL files.
///
/// Opening reads everything the project names, so that [`validate`](Self::validate) can
/// report every problem at once; [`mesh`](Self::mesh) and [`run`](Self::run) refuse a project
/// with an error that concerns them.
#[derive(Clone, Debug)]
pub struct Project {
    /// The project file.
    pub(crate) file: PathBuf,
    /// The project folder: the project file's folder.
    pub(crate) folder: PathBuf,
    /// The project file, read.
    pub(crate) model: model::Project,
    /// Each tool's surface in mm, its normals flipped if the project says so, or why its STL
    /// file could not be read.
    pub(crate) tools: Vec<Result<TriMesh, Diagnostic>>,
}

/// When a run ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EndTime {
    /// At the time the project gives, in s.
    At(f64),
    /// At the end of the last motion: the rule, with the time it gives now, in s. `None` when
    /// no tool moves or a motion breaks a timing rule, which [`Project::validate`] reports.
    EndOfLastMotion(Option<f64>),
}

impl Project {
    /// Opens the project at `path`: a project folder, which holds `formsim-project.json`, or
    /// a project file. Reads the project file (formsim-project v0, ADR-0009) and the STL file
    /// of each tool, from the project folder, in the unit the project states (R-GEO-03).
    ///
    /// A tool whose STL file is missing or does not parse does not stop the opening: its
    /// diagnostic comes from [`validate`](Self::validate), with the others.
    ///
    /// # Errors
    ///
    /// A diagnostic, in the project file, if the project file does not exist, cannot be read,
    /// is not UTF-8, or is not a formsim-project v0 file.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, Diagnostic> {
        let path = path.as_ref();
        let file = if path.is_dir() {
            path.join(PROJECT_FILE)
        } else {
            path.to_path_buf()
        };
        let folder = file.parent().map(Path::to_path_buf).unwrap_or_default();
        let bytes = fs::read(&file).map_err(|error| project_file_error(&file, &error))?;
        let text = String::from_utf8(bytes).map_err(|_| not_utf8(&file))?;
        let model = model::Project::from_json(&text).map_err(|e| map::read_error(&e, &file))?;
        let tools = model
            .tools
            .iter()
            .enumerate()
            .map(|(index, tool)| read_tool(&folder, index, tool))
            .collect();
        Ok(Self {
            file,
            folder,
            model,
            tools,
        })
    }

    /// The project file.
    pub fn file(&self) -> &Path {
        &self.file
    }

    /// The project folder, which holds the project file and its `runs/` folder.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// Every problem of the project, in document order: the rules of formsim-project v0
    /// (formsim-model's `validate`), the STL files that could not be read, and the facade's
    /// own rules, such as a density that looks like kg/m³ and the rules of the STL paths.
    ///
    /// Errors stop the preview of the fields they concern and every run; a project runs when
    /// it has no errors. Warnings stop nothing, and a run gives them first among its
    /// diagnostics. Version 0 has no rule that gives a warning.
    pub fn validate(&self) -> Vec<Diagnostic> {
        let problems: Vec<Diagnostic> = self.model.validate().iter().map(map::problem).collect();
        let mut extra = Vec::new();
        let density = self.model.material.density;
        // The owner's decision on ADR-0011: an error, not a warning.
        if density.is_finite() && density > DENSITY_LIMIT {
            extra.push(
                Diagnostic::error(
                    api::PROJECT_DENSITY_UNITS,
                    &[("density", &Num(density)), ("limit", &Num(DENSITY_LIMIT))],
                )
                .at_field("/material/density")
                .in_file(&self.file),
            );
        }
        extra.extend(
            self.tools
                .iter()
                .filter_map(|tool| tool.as_ref().err().cloned()),
        );
        merge(problems, extra)
            .into_iter()
            .map(|diagnostic| match diagnostic.location.file {
                Some(_) => diagnostic,
                None => diagnostic.in_file(&self.file),
            })
            .collect()
    }

    /// When the run ends: the project's end time, or the end of the last motion with the time
    /// it gives now.
    pub fn end_time(&self) -> EndTime {
        match self.model.forming.end_time {
            model::EndTime::At(time) => EndTime::At(time),
            model::EndTime::EndOfLastMotion => EndTime::EndOfLastMotion(self.model.end_time()),
        }
    }

    /// The blank's mesh (FS-103).
    pub(crate) fn blank_mesh(&self) -> Result<QuadMesh, Diagnostic> {
        let blank = &self.model.blank;
        let (z0, h) = (blank.z, blank.element_size);
        match &blank.shape {
            BlankShape::Rectangle {
                corner,
                width,
                height,
            } => Rectangle {
                corner: Vec2::new(corner[0], corner[1]),
                width: *width,
                height: *height,
            }
            .mesh(z0, h),
            BlankShape::Circle { centre, radius } => Circle {
                centre: Vec2::new(centre[0], centre[1]),
                radius: *radius,
            }
            .mesh(z0, h),
        }
        .map_err(|error| map::mesh_error(&error).in_file(&self.file))
    }

    /// The blank's elastic law.
    pub(crate) fn elastic(&self) -> Result<Elastic, Diagnostic> {
        let material = &self.model.material;
        Elastic::new(material.youngs_modulus, material.poissons_ratio)
            .map_err(|error| map::material_error(&error).in_file(&self.file))
    }

    /// The errors among the project's diagnostics at `fields` or inside them.
    pub(crate) fn errors_at(&self, fields: &[&str]) -> Vec<Diagnostic> {
        errors_at(self.validate(), fields)
    }
}

/// The errors among `diagnostics` at one of `fields`, JSON pointers, or inside one; warnings
/// stop nothing.
pub(crate) fn errors_at(diagnostics: Vec<Diagnostic>, fields: &[&str]) -> Vec<Diagnostic> {
    diagnostics
        .into_iter()
        .filter(|diagnostic| {
            diagnostic.is_error()
                && diagnostic.location.field.as_deref().is_some_and(|field| {
                    fields.iter().any(|prefix| {
                        field
                            .strip_prefix(prefix)
                            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
                    })
                })
        })
        .collect()
}

/// A project file that is not UTF-8.
pub(crate) fn not_utf8(file: &Path) -> Diagnostic {
    Diagnostic::error(api::PROJECT_NOT_UTF8, &[("file", &file.display())]).in_file(file)
}

/// A project file that could not be read.
pub(crate) fn project_file_error(file: &Path, error: &io::Error) -> Diagnostic {
    let diagnostic = if error.kind() == io::ErrorKind::NotFound {
        Diagnostic::error(api::PROJECT_NOT_FOUND, &[("file", &file.display())])
    } else {
        Diagnostic::error(
            api::PROJECT_UNREADABLE,
            &[("file", &file.display()), ("error", error)],
        )
    };
    diagnostic.in_file(file)
}

/// The surface of the tool `index`, from its STL file in `folder`.
pub(crate) fn read_tool(
    folder: &Path,
    index: usize,
    tool: &model::Tool,
) -> Result<TriMesh, Diagnostic> {
    let (file, unit) = match &tool.geometry {
        ToolGeometry::Stl { file, unit } => (file.as_str(), *unit),
    };
    let field = format!("/tools/{index}/geometry/file");
    let at = |diagnostic: Diagnostic| diagnostic.at_field(field.clone()).of_tool(index);
    // A project's files lie in its folder, named from it with / between folders, so that the
    // folder can be moved to another machine and system (ADR-0011).
    let broken = if file.is_empty() {
        Some(api::PROJECT_STL_PATH_EMPTY)
    } else if file.contains('\\') {
        Some(api::PROJECT_STL_PATH_BACKSLASH)
    } else if is_absolute(file) {
        Some(api::PROJECT_STL_PATH_ABSOLUTE)
    } else if file.split('/').any(|part| part == "..") {
        Some(api::PROJECT_STL_PATH_PARENT)
    } else {
        None
    };
    if let Some(rule) = broken {
        return Err(at(Diagnostic::error(rule, &[("file", &file)])));
    }
    let path = folder.join(file);
    let bytes = fs::read(&path).map_err(|error| {
        let diagnostic = if error.kind() == io::ErrorKind::NotFound {
            Diagnostic::error(
                api::STL_NOT_FOUND,
                &[("file", &file), ("folder", &folder.display())],
            )
        } else {
            Diagnostic::error(api::STL_UNREADABLE, &[("file", &file), ("error", &error)])
        };
        at(diagnostic).in_file(&path)
    })?;
    let import = read_stl(&bytes, geom_unit(unit))
        .map_err(|error| at(map::geom_error(&error, file)).in_file(&path))?;
    Ok(if tool.flip_normals {
        import.mesh.flipped()
    } else {
        import.mesh
    })
}

/// Whether a project's path is absolute: it starts at a root, `/`, or a drive, `C:`.
fn is_absolute(file: &str) -> bool {
    let bytes = file.as_bytes();
    file.starts_with('/')
        || (bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':')
}

/// The project's unit of an STL file as formsim-geom's.
fn geom_unit(unit: LengthUnit) -> GeomUnit {
    match unit {
        LengthUnit::Mm => GeomUnit::Millimetre,
        LengthUnit::M => GeomUnit::Metre,
        LengthUnit::Inch => GeomUnit::Inch,
    }
}

/// The diagnostics of `problems`, in their order, which is formsim-model's document order,
/// with those of `extra` put where their fields come in the document.
///
/// formsim-model reports a motion's end after the problems of its fields, and a table's
/// point count before those of its points, so the problems are not sorted by field. Each
/// extra diagnostic goes before the first problem whose field comes after its own.
fn merge(problems: Vec<Diagnostic>, mut extra: Vec<Diagnostic>) -> Vec<Diagnostic> {
    extra.sort_by_key(order_key);
    let mut extra = extra.into_iter().peekable();
    let mut merged = Vec::with_capacity(problems.len() + extra.len());
    for problem in problems {
        let key = order_key(&problem);
        while let Some(next) = extra.next_if(|diagnostic| order_key(diagnostic) < key) {
            merged.push(next);
        }
        merged.push(problem);
    }
    merged.extend(extra);
    merged
}

/// Where a diagnostic's field comes in a project file: per part of its JSON pointer, an
/// array index, or a field's place among its object's fields in the order of
/// docs/formats/project.md.
fn order_key(diagnostic: &Diagnostic) -> Vec<usize> {
    let pointer = diagnostic.location.field.as_deref().unwrap_or_default();
    pointer
        .split('/')
        .skip(1)
        .map(|part| part.parse().unwrap_or_else(|_| field_rank(part)))
        .collect()
}

/// A field's place among the fields of its object, in the order of docs/formats/project.md.
/// The field names are unique across the objects, except `type`, which comes first in each.
fn field_rank(name: &str) -> usize {
    const OBJECTS: &[&[&str]] = &[
        &[
            "format", "version", "blank", "material", "tools", "boundary", "forming",
        ],
        &["shape", "z", "thickness", "element_size"],
        &["type", "corner", "width", "height", "centre", "radius"],
        &[
            "density",
            "youngs_modulus",
            "poissons_ratio",
            "yield_function",
            "hardening",
        ],
        &["type", "points", "k", "eps0", "n"],
        &["name", "role", "geometry", "flip_normals", "motion"],
        &["type", "file", "unit"],
        &["type", "axis", "stroke", "speed", "ramp_time"],
        &["clamp"],
        &[
            "end_time",
            "time_step_factor",
            "thickness_integration_points",
            "hourglass",
            "output_states",
        ],
        &["membrane", "bending", "transverse"],
    ];
    OBJECTS
        .iter()
        .find_map(|fields| fields.iter().position(|field| *field == name))
        .unwrap_or(usize::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(field: &str) -> Diagnostic {
        Diagnostic::error(api::READ_MISSING_FIELD, &[]).at_field(field)
    }

    fn fields(diagnostics: &[Diagnostic]) -> Vec<&str> {
        diagnostics
            .iter()
            .map(|d| d.location.field.as_deref().unwrap_or_default())
            .collect()
    }

    #[test]
    fn extra_diagnostics_go_where_their_fields_come_in_the_document() {
        // formsim-model's order: a motion's end after its axis, at the motion itself.
        let problems = vec![
            at("/blank/thickness"),
            at("/material/youngs_modulus"),
            at("/tools/0/name"),
            at("/tools/0/motion/axis"),
            at("/tools/0/motion"),
            at("/tools/2/motion/stroke"),
            at("/forming/output_states"),
        ];
        let extra = vec![
            at("/tools/2/geometry/file"),
            at("/material/density"),
            at("/tools/0/geometry/file"),
            at("/tools/1/geometry/file"),
        ];
        assert_eq!(
            fields(&merge(problems, extra)),
            [
                "/blank/thickness",
                "/material/density",
                "/material/youngs_modulus",
                "/tools/0/name",
                "/tools/0/geometry/file",
                "/tools/0/motion/axis",
                "/tools/0/motion",
                "/tools/1/geometry/file",
                "/tools/2/geometry/file",
                "/tools/2/motion/stroke",
                "/forming/output_states",
            ]
        );
    }

    #[test]
    fn a_path_is_absolute_from_a_root_or_a_drive() {
        for file in ["/tools/punch.stl", "C:/tools/punch.stl", "c:punch.stl"] {
            assert!(is_absolute(file), "{file}");
        }
        for file in ["tools/punch.stl", "punch.stl", "../shared/punch.stl", ""] {
            assert!(!is_absolute(file), "{file}");
        }
    }

    #[test]
    fn only_errors_at_or_inside_the_fields_stop_what_uses_them() {
        let warning = Diagnostic::warning(
            api::PROJECT_DENSITY_UNITS,
            &[("density", &Num(1.0)), ("limit", &Num(1e-6))],
        )
        .at_field("/material/density");
        let diagnostics = vec![
            warning,
            at("/blank/thickness"),
            at("/blankholder"),
            at("/material/density"),
            at("/tools/0/name"),
        ];
        let fields = ["/blank", "/material/density"];
        // The warning at a field is no error, and "/blankholder" is not inside "/blank".
        assert_eq!(
            errors_at(diagnostics, &fields),
            [at("/blank/thickness"), at("/material/density")]
        );
    }

    #[test]
    fn a_tools_path_lies_in_the_project_folder() {
        let tool = |file: &str| model::Tool {
            name: "Punch".to_owned(),
            role: model::Role::Punch,
            geometry: ToolGeometry::Stl {
                file: file.to_owned(),
                unit: LengthUnit::Mm,
            },
            flip_normals: false,
            motion: model::Motion::Fixed,
        };
        let folder = Path::new("no-such-project-folder");
        for (file, id) in [
            ("", "api.project.stl_path_empty"),
            ("tools\\punch.stl", "api.project.stl_path_backslash"),
            ("/tools/punch.stl", "api.project.stl_path_absolute"),
            ("../punch.stl", "api.project.stl_path_parent"),
            ("tools/../punch.stl", "api.project.stl_path_parent"),
            ("tools/..", "api.project.stl_path_parent"),
            // Dots that are not a folder's name, and the folder itself, are paths inside.
            ("tools/..punch.stl", "api.stl.not_found"),
            ("./tools/punch.stl", "api.stl.not_found"),
        ] {
            let error = read_tool(folder, 0, &tool(file)).expect_err(file);
            assert_eq!(error.id, id, "{file}");
            assert_eq!(
                error.location.field.as_deref(),
                Some("/tools/0/geometry/file")
            );
        }
    }
}
