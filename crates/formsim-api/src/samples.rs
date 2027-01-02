//! FS-111's criterion 2: every diagnostic that the lower crates' errors can produce has a
//! message ID in the API section of the string table, and every entry of the section is
//! used.
//!
//! The samples hold every variant of every error enum that the facade maps, and of the enums
//! inside them; the facade's own diagnostics and messages come from the functions that make
//! them. The mappings' matches are exhaustive, so a new variant does not compile until it
//! has an entry, and a new entry fails this test until a sample uses it.

use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use formsim_contact::{ContactError, Penetration};
use formsim_core::error::CoreError;
use formsim_core::id::{ElemId, NodeId, ToolId};
use formsim_core::math::{Strain2, Vec3};
use formsim_element::ElementError;
use formsim_explicit::{Energies, ExplicitError, SetupError, StrokeRule, Warning};
use formsim_geom::{GeomError, VertexId};
use formsim_material::{MaterialError, PointState, TableRule};
use formsim_mesh::{Extremes, MeshError, QualityReport, Size};
use formsim_model::{
    self as model, Choice, Expected, LengthUnit, Problem, ProblemKind, ReadError, Role,
    ToolGeometry,
};
use formsim_results::{ContentKind, FileEnd, ResultsError};

use crate::diagnostic::Diagnostic;
use crate::run::{Outcome, RunOptions, Summary};
use crate::strings::{self, Entry, api, app, cli};
use crate::{map, project, run};

/// The entries of the API section that no sample can reach, with the reason.
const UNREACHABLE: &[(&str, &str)] = &[(
    "api.results.end_unknown",
    "FileEnd is #[non_exhaustive]: the wildcard arm serves a variant that a later \
     formsim-results may add, and no variant reaches it today",
)];

/// A project that passes every rule, for the facade's own checks.
const PROJECT: &str = r#"{
  "format": "formsim-project",
  "version": 0,
  "blank": {
    "shape": { "type": "rectangle", "corner": [0.0, 0.0], "width": 10.0, "height": 10.0 },
    "z": 0.0,
    "thickness": 1.0,
    "element_size": 5.0
  },
  "material": {
    "density": 7.85e-9,
    "youngs_modulus": 207000.0,
    "poissons_ratio": 0.3,
    "yield_function": { "type": "von_mises" },
    "hardening": { "type": "table", "points": [[0.0, 300.0], [0.2, 480.0]] }
  },
  "tools": [
    {
      "name": "Punch",
      "role": "punch",
      "geometry": { "type": "stl", "file": "punch.stl", "unit": "mm" },
      "flip_normals": false,
      "motion": { "type": "prescribed", "axis": [0.0, 0.0, -1.0], "stroke": 5.0 }
    }
  ],
  "boundary": { "clamp": "all" },
  "forming": {}
}"#;

fn read_errors() -> Vec<ReadError> {
    let path = |path: &str| path.to_owned();
    let mut errors = vec![
        ReadError::Syntax {
            line: 3,
            column: 7,
            message: "expected `,` or `}`".to_owned(),
        },
        ReadError::UnknownFormat {
            found: Some("\"other\"".to_owned()),
        },
        ReadError::UnknownFormat { found: None },
        ReadError::UnsupportedVersion {
            found: Some("1".to_owned()),
        },
        ReadError::UnsupportedVersion { found: None },
        ReadError::UnknownField {
            path: path("/blank/thikness"),
        },
        ReadError::DuplicateField {
            path: path("/blank/z"),
        },
        ReadError::MissingField {
            path: path("/blank/thickness"),
        },
    ];
    for (choice, kinds) in [
        (Choice::Shape, vec!["circle"]),
        (Choice::YieldFunction, vec!["von_mises"]),
        (Choice::Hardening, vec!["swift"]),
        (Choice::Geometry, vec!["stl"]),
        (Choice::Motion, vec!["prescribed", "fixed", "other"]),
    ] {
        errors.push(ReadError::FieldOfAnotherKind {
            path: path("/blank/shape/radius"),
            choice,
            kind: "rectangle",
            field: "radius",
            kinds,
        });
    }
    for expected in [
        Expected::Object,
        Expected::Array,
        Expected::Number,
        Expected::Count,
        Expected::String,
        Expected::Bool,
        Expected::Numbers(3),
        Expected::OneOf(&["mm", "m", "inch"]),
        Expected::NumberOr(&["end_of_last_motion"]),
    ] {
        errors.push(ReadError::WrongType {
            path: path("/blank/z"),
            expected,
            found: "\"zero\"".to_owned(),
        });
    }
    errors.push(ReadError::WrongType {
        path: String::new(),
        expected: Expected::Object,
        found: "[]".to_owned(),
    });
    errors
}

fn problems() -> Vec<Problem> {
    use ProblemKind as K;
    let at = |path: &str, kind| Problem {
        path: path.to_owned(),
        kind,
    };
    vec![
        at("/blank/z", K::NotFinite { value: f64::NAN }),
        at(
            "/blank/thickness",
            K::ThicknessNotPositive { thickness: 0.0 },
        ),
        at(
            "/blank/element_size",
            K::ElementSizeNotPositive { size: -1.0 },
        ),
        at("/blank/shape/width", K::BlankSizeNotPositive { size: 0.0 }),
        at(
            "/blank/shape/height",
            K::BlankSizeNotPositive { size: -2.0 },
        ),
        at("/blank/shape/radius", K::BlankSizeNotPositive { size: 0.0 }),
        // A field that a later formsim-model may give: named by its pointer.
        at("/blank/shape/side", K::BlankSizeNotPositive { size: 0.0 }),
        at("/material/density", K::DensityNotPositive { density: 0.0 }),
        at(
            "/material/youngs_modulus",
            K::YoungsModulusNotPositive { modulus: -1.0 },
        ),
        at(
            "/material/poissons_ratio",
            K::PoissonsRatioOutOfRange { ratio: 0.5 },
        ),
        at(
            "/material/hardening/points",
            K::TooFewTablePoints { count: 1 },
        ),
        at(
            "/material/hardening/points/0/0",
            K::FirstPlasticStrainNotZero { strain: 0.1 },
        ),
        at(
            "/material/hardening/points/1/0",
            K::PlasticStrainNotIncreasing {
                strain: 0.0,
                previous: 0.1,
            },
        ),
        at(
            "/material/hardening/points/1/1",
            K::YieldStressNotPositive { stress: -1.0 },
        ),
        at(
            "/material/hardening/points/2/1",
            K::YieldStressDecreasing {
                stress: 200.0,
                previous: 300.0,
            },
        ),
        at("/material/hardening/k", K::SwiftKNotPositive { k: 0.0 }),
        at(
            "/material/hardening/eps0",
            K::SwiftEps0NotPositive { eps0: 0.0 },
        ),
        at(
            "/material/hardening/n",
            K::SwiftExponentOutOfRange { n: 1.0 },
        ),
        at("/tools", K::NoTools),
        at(
            "/tools/1/name",
            K::DuplicateToolName {
                name: "Punch".to_owned(),
                first: 0,
            },
        ),
        at("/tools/0/motion/axis", K::ZeroAxis),
        at(
            "/tools/0/motion/stroke",
            K::StrokeNotPositive { stroke: 0.0 },
        ),
        at("/tools/0/motion/speed", K::SpeedNotPositive { speed: 0.0 }),
        at(
            "/tools/0/motion/ramp_time",
            K::RampTimeNegative { ramp_time: -0.001 },
        ),
        at(
            "/tools/0/motion/ramp_time",
            K::StrokeShorterThanRamps {
                stroke: 1.0,
                speed: 2000.0,
                ramp_time: 0.001,
            },
        ),
        at(
            "/tools/0/motion",
            K::MotionEndOutOfRange {
                stroke: 1e300,
                speed: 1e-300,
                ramp_time: 0.0,
                end: f64::INFINITY,
            },
        ),
        at("/forming/end_time", K::EndTimeRequired),
        at("/forming/end_time", K::EndTimeNotPositive { end_time: 0.0 }),
        at(
            "/forming/time_step_factor",
            K::TimeStepFactorOutOfRange { factor: 1.5 },
        ),
        at(
            "/forming/thickness_integration_points",
            K::IntegrationPointsOutOfRange { count: 2 },
        ),
        at(
            "/forming/hourglass/membrane",
            K::HourglassCoefficientOutOfRange { value: 0.2 },
        ),
        at(
            "/forming/hourglass/bending",
            K::HourglassCoefficientOutOfRange { value: 0.0 },
        ),
        at(
            "/forming/hourglass/transverse",
            K::HourglassCoefficientOutOfRange { value: -0.1 },
        ),
        at(
            "/forming/hourglass/drilling",
            K::HourglassCoefficientOutOfRange { value: -0.1 },
        ),
        at("/forming/output_states", K::NoOutputStates),
    ]
}

fn edges(n: u32) -> Vec<(VertexId, VertexId)> {
    (0..n)
        .map(|i| (VertexId::new(i), VertexId::new(i + 1)))
        .collect()
}

fn geom_errors() -> Vec<GeomError> {
    let vertices = |n: u32| (0..n).map(VertexId::new).collect::<Vec<_>>();
    vec![
        GeomError::Parse {
            line: 12,
            message: "expected \"vertex\"".to_owned(),
        },
        GeomError::NotFinite { triangle: 4 },
        GeomError::IndexOutOfRange { triangle: 5 },
        GeomError::ZeroArea { triangle: 6 },
        GeomError::Empty,
        GeomError::NonManifoldEdges { edges: edges(7) },
        GeomError::InconsistentEdges { edges: edges(1) },
        GeomError::FoldedSurface {
            edges: edges(2),
            vertices: vertices(7),
        },
        GeomError::FoldedSurface {
            edges: edges(2),
            vertices: Vec::new(),
        },
        GeomError::FoldedSurface {
            edges: Vec::new(),
            vertices: vertices(1),
        },
    ]
}

fn mesh_errors() -> Vec<MeshError> {
    let mut errors: Vec<MeshError> = [Size::Width, Size::Height, Size::Radius, Size::ElementSize]
        .into_iter()
        .map(|size| MeshError::InvalidSize { size, value: 0.0 })
        .collect();
    errors.push(MeshError::TooManyNodes { nodes: 1 << 33 });
    errors.push(MeshError::OutOfMemory {
        nodes: 2_500_100_001,
        bytes: 100_002_400_024,
    });
    errors
}

fn results_errors() -> Vec<ResultsError> {
    use ResultsError as R;
    let path = PathBuf::from("runs/20261225T101530Z/forming.fsres");
    let source = |kind: io::ErrorKind| Arc::new(io::Error::from(kind));
    let mut errors = vec![
        R::AlreadyExists { path: path.clone() },
        R::Create {
            path: path.clone(),
            source: source(io::ErrorKind::PermissionDenied),
        },
        R::Thread {
            source: source(io::ErrorKind::OutOfMemory),
        },
        R::Sync {
            path: path.clone(),
            source: source(io::ErrorKind::TimedOut),
        },
        R::WriterPanicked,
        R::InvalidRecord {
            record: "STATE",
            reason: "it has 3 nodes, but the mesh has 4".to_owned(),
        },
        R::Map {
            path: Some(path.clone()),
            source: source(io::ErrorKind::PermissionDenied),
        },
        R::Map {
            path: None,
            source: source(io::ErrorKind::Other),
        },
        R::Incomplete { len: 10 },
        R::NotFormSim {
            found: b"solid cube\r\n".to_vec(),
        },
        R::UnsupportedVersion {
            found: 1,
            supported: 0,
        },
        R::WrongContent {
            found: ContentKind::BLANK_STATE,
            expected: ContentKind::RESULTS,
        },
        R::WrongContent {
            found: ContentKind(7),
            expected: ContentKind::RESULTS,
        },
    ];
    for kind in [
        io::ErrorKind::StorageFull,
        io::ErrorKind::FileTooLarge,
        io::ErrorKind::PermissionDenied,
        io::ErrorKind::NotFound,
        io::ErrorKind::Other,
    ] {
        errors.push(R::Write {
            path: Some(path.clone()),
            written: 4096,
            source: source(kind),
        });
    }
    errors.push(R::Write {
        path: None,
        written: 0,
        source: source(io::ErrorKind::Other),
    });
    for kind in [
        io::ErrorKind::NotFound,
        io::ErrorKind::PermissionDenied,
        io::ErrorKind::Other,
    ] {
        errors.push(R::Open {
            path: path.clone(),
            source: source(kind),
        });
    }
    errors
}

fn file_ends() -> Vec<(FileEnd, u64)> {
    vec![
        (FileEnd::Closed, 0),
        (FileEnd::Closed, 12),
        (FileEnd::Cut, 0),
        (
            FileEnd::Damaged {
                offset: 4096,
                cause: "its checksum is 0x1234, but its bytes give 0x5678".to_owned(),
            },
            0,
        ),
    ]
}

fn material_errors() -> Vec<MaterialError> {
    let mut errors = vec![
        MaterialError::InvalidElastic { e: -1.0, nu: 0.3 },
        MaterialError::InvalidSwift {
            k: 0.0,
            eps0: 0.01,
            n: 0.2,
        },
        MaterialError::NotFinite {
            state: PointState::default(),
            d_eps: Strain2::default(),
        },
        MaterialError::NotConverged {
            state: PointState::default(),
            d_eps: Strain2::default(),
        },
    ];
    for rule in [
        TableRule::TooFewPoints,
        TableRule::FirstStrainNotZero,
        TableRule::StrainNotIncreasing,
        TableRule::StressNotPositive,
        TableRule::StressDecreasing,
        TableRule::NotFinite,
    ] {
        errors.push(MaterialError::InvalidTable { index: 1, rule });
    }
    errors
}

fn element_errors() -> Vec<ElementError> {
    let element = ElemId::new(0);
    let mut errors = vec![
        ElementError::InvalidNip { nip: 2 },
        ElementError::InvalidHourglassCoefficient {
            name: "rm",
            value: -1.0,
        },
        ElementError::InvalidHourglassCoefficient {
            name: "rb",
            value: f64::NAN,
        },
        ElementError::InvalidHourglassCoefficient {
            name: "rw",
            value: f64::INFINITY,
        },
        // A name that a later formsim-element may give.
        ElementError::InvalidHourglassCoefficient {
            name: "rd",
            value: -1.0,
        },
        ElementError::Degenerate { element },
        ElementError::InvalidCorner {
            element,
            corner: 2,
            jacobian: -0.5,
        },
    ];
    for error in material_errors() {
        errors.push(ElementError::Material {
            element,
            point: 3,
            error,
        });
    }
    errors
}

fn setup_errors() -> Vec<SetupError> {
    use SetupError as S;
    let (node, element) = (NodeId::new(4), ElemId::new(1));
    vec![
        S::NoElements,
        S::NodeNotFinite { node },
        S::ElementNodeOutOfRange {
            element,
            node: NodeId::new(12),
            nodes: 9,
        },
        S::NodeWithoutElement { node },
        S::ElementDegenerate { element },
        S::ElementInverted {
            element,
            corner: 2,
            jacobian: -1.0,
        },
        S::ElementTimeStep {
            element,
            time_step: 0.0,
        },
        S::Thickness { value: 0.0 },
        S::Density { value: -1.0 },
        S::TimeStepFactor { value: 2.0 },
        S::EndTime { value: 0.0 },
        S::OutputTime {
            index: 3,
            value: 2.0,
            end_time: 1.0,
        },
        S::ClampOutOfRange {
            index: 0,
            node: NodeId::new(12),
            nodes: 9,
        },
        S::ToolAxis {
            tool: 1,
            axis: Vec3::new(0.0, 0.0, 2.0),
        },
        S::FirstTimeStep {
            factor: 1e-320,
            smallest: 1e-7,
            time_step: 0.0,
        },
        S::InitialVelocityCount { found: 3, nodes: 9 },
        S::InitialVelocity { node },
        S::TooLarge(CoreError::IdOverflow {
            kind: "node",
            index: usize::MAX,
        }),
        S::TooLarge(CoreError::NodeOutOfRange {
            slot: 5,
            node: 12,
            n_nodes: 9,
        }),
    ]
}

fn explicit_errors() -> Vec<ExplicitError> {
    use ExplicitError as E;
    let mut errors: Vec<ExplicitError> = [
        StrokeRule::LengthNotPositive,
        StrokeRule::SpeedNotPositive,
        StrokeRule::RampNegative,
        StrokeRule::ShorterThanRamps,
        StrokeRule::EndOutOfRange,
    ]
    .into_iter()
    .map(|rule| E::InvalidStroke {
        length: 1.0,
        speed: 2000.0,
        ramp: 0.001,
        rule,
    })
    .collect();
    errors.push(E::InvalidAxis {
        axis: Vec3::zeros(),
    });
    errors.extend(setup_errors().into_iter().map(E::Setup));
    let penetration = |node: u32, tool: u32, gap: f64| Penetration {
        node: NodeId::new(node),
        tool: ToolId::new(tool),
        gap,
    };
    errors.push(E::InitialPenetration {
        thickness: 1.0,
        penetrations: (0..7)
            .map(|node| penetration(node, 0, -0.8))
            .chain([penetration(9, 0, -0.1), penetration(3, 1, -0.2)])
            .collect(),
    });
    errors.extend(element_errors().into_iter().map(|error| E::Element {
        step: 812,
        time: 2.3e-3,
        error,
    }));
    errors.push(E::ElementTimeStep {
        step: 9,
        time: 1e-5,
        element: ElemId::new(3),
        time_step: f64::NAN,
    });
    errors.push(E::TimeStepCollapse {
        step: 10,
        time: 1e-5,
        element: ElemId::new(3),
        time_step: 1e-12,
        first: 1e-7,
    });
    errors.push(E::Contact {
        step: 5,
        time: 1e-6,
        error: ContactError::Crossing {
            node: NodeId::new(4),
            tool: ToolId::new(0),
            distance: -0.7,
        },
    });
    errors.push(E::Contact {
        step: 0,
        time: 0.0,
        error: ContactError::NotFinite {
            node: NodeId::new(4),
        },
    });
    errors.push(E::Acceleration {
        step: 3,
        time: 3e-7,
        node: NodeId::new(2),
    });
    errors.extend(results_errors().into_iter().map(E::Results));
    errors
}

/// A mesh's quality report with one invalid element.
fn report() -> QualityReport {
    let extremes = Extremes {
        min: -1.0,
        min_element: ElemId::new(2),
        max: 1.0,
        max_element: ElemId::new(0),
    };
    QualityReport {
        corner_angle_deg: extremes,
        jacobian_ratio: extremes,
        aspect_ratio: extremes,
        size_ratio: extremes,
        warpage_deg: extremes,
        invalid_elements: 1,
    }
}

/// The facade's own diagnostics: the project file, the STL paths and files, a density in
/// kg/m³, the run's threads, folder and mesh check.
fn facade_diagnostics() -> Vec<Diagnostic> {
    let file = Path::new("project/formsim-project.json");
    let mut diagnostics = vec![
        project::project_file_error(file, &io::Error::from(io::ErrorKind::NotFound)),
        project::project_file_error(file, &io::Error::from(io::ErrorKind::PermissionDenied)),
        project::not_utf8(file),
        run::thread_pool_error(4, &"the system cannot start a thread"),
        run::run_folder_error(
            Path::new("project/runs"),
            &io::Error::from(io::ErrorKind::PermissionDenied),
        ),
        run::invalid_elements(&report()),
    ];
    // No path, a backslash, an absolute path, a folder up, a file that does not exist, and a
    // folder.
    let folder = std::env::temp_dir();
    for file in [
        "",
        "tools\\punch.stl",
        "/tools/punch.stl",
        "../punch.stl",
        "formsim-api-no-such-file.stl",
        ".",
    ] {
        let tool = model::Tool {
            name: "Punch".to_owned(),
            role: Role::Punch,
            geometry: ToolGeometry::Stl {
                file: file.to_owned(),
                unit: LengthUnit::Mm,
            },
            flip_normals: false,
            motion: model::Motion::Fixed,
        };
        diagnostics.push(project::read_tool(&folder, 0, &tool).expect_err(file));
    }
    let mut model = model::Project::from_json(PROJECT).expect("the sample project reads");
    model.material.density = 7850.0;
    let project = crate::Project {
        file: PathBuf::from("formsim-project.json"),
        folder: PathBuf::new(),
        model,
        tools: Vec::new(),
    };
    diagnostics.extend(project.validate());
    diagnostics.extend(
        project
            .prepare_run(&RunOptions::with_threads(0))
            .expect_err("a run with 0 threads"),
    );
    diagnostics
}

/// The run's log lines, with `failure` for the failed run's.
fn log_lines(failure: &Diagnostic) -> Vec<String> {
    let summary = Summary {
        steps: 10,
        time: 1e-3,
        first_time_step: 1e-7,
        states: 3,
        energies: Energies::default(),
        balance_error: 0.0,
        largest_balance_error: 0.0,
    };
    let file = Path::new("runs/20261225T101530Z/forming.fsres");
    assert_eq!(run::log_ended(Outcome::Failed, &summary, file), None);
    vec![
        run::log_started(Path::new("runs/20261225T101530Z"), 16, 25, 4, 1e-3),
        run::log_ended(Outcome::Completed, &summary, file).expect("a completed run's line"),
        run::log_ended(Outcome::Cancelled, &summary, file).expect("a cancelled run's line"),
        run::log_failed(failure),
    ]
}

#[test]
fn every_diagnostic_has_an_id_of_the_api_section_and_every_entry_is_used() {
    let _ = strings::take_used();
    let tools = ["Punch".to_owned(), "Die".to_owned()];
    let project_file = Path::new("formsim-project.json");
    let results = Path::new("runs/20261225T101530Z/forming.fsres");

    let mut diagnostics: Vec<Diagnostic> = Vec::new();
    diagnostics.extend(
        read_errors()
            .iter()
            .map(|e| map::read_error(e, project_file)),
    );
    diagnostics.extend(problems().iter().map(map::problem));
    diagnostics.extend(
        geom_errors()
            .iter()
            .map(|e| map::geom_error(e, "tools/punch.stl")),
    );
    diagnostics.extend(mesh_errors().iter().map(map::mesh_error));
    for file in [Some(results), None] {
        diagnostics.extend(results_errors().iter().map(|e| map::results_error(e, file)));
    }
    let notes: Vec<Diagnostic> = file_ends()
        .iter()
        .filter_map(|(end, ignored)| map::file_end(end, *ignored, results))
        .collect();
    assert_eq!(
        notes.len(),
        3,
        "a closed file without ignored bytes has no note"
    );
    diagnostics.extend(notes);
    diagnostics.extend(
        explicit_errors()
            .iter()
            .map(|e| map::explicit_error(e, &tools, Some(results))),
    );
    diagnostics.push(map::run_warning(&Warning::BeyondTable {
        step: 40,
        time: 4e-6,
        element: ElemId::new(2),
    }));
    diagnostics.extend(facade_diagnostics());
    let lines = log_lines(&diagnostics[0]);

    let api_ids: BTreeSet<&str> = api::ENTRIES.iter().map(|entry| entry.id).collect();
    for diagnostic in &diagnostics {
        let entry = api::ENTRIES
            .iter()
            .find(|entry| entry.id == diagnostic.id)
            .unwrap_or_else(|| panic!("{diagnostic:?} has no ID of the API section"));
        assert!(
            entry.fix.is_some(),
            "{} is a diagnostic without a fix",
            entry.id
        );
        assert!(
            !diagnostic.cause.is_empty() && !diagnostic.fix.is_empty(),
            "{diagnostic:?}"
        );
        let shown = diagnostic.to_string();
        assert!(
            shown.contains(&diagnostic.cause) && shown.contains(&diagnostic.fix),
            "{shown}"
        );
    }
    for line in &lines {
        assert!(!line.is_empty());
    }

    let used = strings::take_used();
    let unreachable: BTreeSet<&str> = UNREACHABLE.iter().map(|(id, _)| *id).collect();
    let unused: Vec<&str> = api_ids
        .iter()
        .copied()
        .filter(|id| !used.contains(id) && !unreachable.contains(id))
        .collect();
    assert!(
        unused.is_empty(),
        "entries of the API section that no sample uses: {unused:?}"
    );
    for id in &unreachable {
        assert!(api_ids.contains(id), "{id} is not in the API section");
        assert!(
            !used.contains(id),
            "{id} is reachable: take it out of UNREACHABLE"
        );
    }
    // Every ID that was used is one of the section's.
    assert!(used.is_subset(&api_ids), "{:?}", used.difference(&api_ids));
}

/// Checks an entry's text or fix: a placeholder is `{name}`, with a name of lowercase letters,
/// digits and underscores; `{{` and `}}` are braces; and the text does not end with a full
/// stop, which the diagnostic's display adds.
fn check_template(id: &str, template: &str) {
    assert!(!template.is_empty(), "{id} is empty");
    assert!(!template.ends_with('.'), "{id} ends with a full stop");
    let mut rest = template;
    while let Some(i) = rest.find(['{', '}']) {
        let tail = &rest[i..];
        if tail.starts_with("{{") || tail.starts_with("}}") {
            rest = &tail[2..];
            continue;
        }
        assert!(tail.starts_with('{'), "{id} has a lone }}: {template}");
        let end = tail
            .find('}')
            .unwrap_or_else(|| panic!("{id} has a lone {{: {template}"));
        let name = &tail[1..end];
        assert!(
            !name.is_empty()
                && name
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'),
            "{id} has the placeholder {{{name}}}"
        );
        rest = &tail[end + 1..];
    }
}

#[test]
fn ids_are_unique_and_each_starts_with_its_section() {
    let mut seen = BTreeSet::new();
    let sections: [(&str, &[&Entry]); 3] = [
        ("api.", api::ENTRIES),
        ("cli.", cli::ENTRIES),
        ("app.", app::ENTRIES),
    ];
    for (prefix, entries) in sections {
        for entry in entries {
            assert!(
                entry.id.starts_with(prefix),
                "{} is not in {prefix}",
                entry.id
            );
            assert!(
                entry
                    .id
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "._".contains(c)),
                "{} is not lowercase words joined by dots",
                entry.id
            );
            assert!(seen.insert(entry.id), "{} appears twice", entry.id);
            check_template(entry.id, entry.text);
            if let Some(fix) = entry.fix {
                check_template(entry.id, fix);
            }
        }
    }
}

#[test]
fn names_and_fields_come_from_what_the_lower_crates_name() {
    use ProblemKind as K;
    // formsim-element's names of the hourglass coefficients give their fields; a name it may
    // add later gives none, rather than another coefficient's.
    let field = |name| {
        map::element_error(&ElementError::InvalidHourglassCoefficient { name, value: -1.0 })
            .location
            .field
    };
    assert_eq!(field("rm").as_deref(), Some("/forming/hourglass/membrane"));
    assert_eq!(field("rb").as_deref(), Some("/forming/hourglass/bending"));
    assert_eq!(
        field("rw").as_deref(),
        Some("/forming/hourglass/transverse")
    );
    assert_eq!(field("rd"), None);

    // A size or a coefficient at a field that the facade does not know is named by its
    // pointer, rather than as the radius or the transverse coefficient.
    let cause = |path: &str, kind| {
        map::problem(&Problem {
            path: path.to_owned(),
            kind,
        })
        .cause
    };
    let size = || K::BlankSizeNotPositive { size: 0.0 };
    assert!(cause("/blank/shape/radius", size()).starts_with("the blank's radius R is"));
    assert!(cause("/blank/shape/side", size()).starts_with("the value at /blank/shape/side is"));
    let coefficient = || K::HourglassCoefficientOutOfRange { value: 0.2 };
    assert!(
        cause("/forming/hourglass/transverse", coefficient())
            .starts_with("the transverse hourglass coefficient rw is")
    );
    assert!(
        cause("/forming/hourglass/drilling", coefficient())
            .starts_with("the value at /forming/hourglass/drilling is")
    );

    // A value that is not finite: its field once in the diagnostic's display.
    let not_finite = map::problem(&Problem {
        path: "/blank/z".to_owned(),
        kind: K::NotFinite { value: f64::NAN },
    });
    assert_eq!(
        not_finite.to_string().matches("/blank/z").count(),
        1,
        "{not_finite}"
    );

    // Too few points in a hardening table: formsim-material's index is then the count.
    let few = map::material_error(&MaterialError::InvalidTable {
        index: 1,
        rule: TableRule::TooFewPoints,
    });
    assert_eq!(few.id, "api.material.too_few_table_points");
    assert_eq!(
        few.location.field.as_deref(),
        Some("/material/hardening/points")
    );
    assert!(few.cause.ends_with("but it has 1"), "{few}");
    let point = map::material_error(&MaterialError::InvalidTable {
        index: 1,
        rule: TableRule::StressDecreasing,
    });
    assert_eq!(
        point.location.field.as_deref(),
        Some("/material/hardening/points/1")
    );

    // An STL file's parse error has its line in the location too.
    let parse = map::geom_error(
        &GeomError::Parse {
            line: 7,
            message: "expected \"vertex\"".to_owned(),
        },
        "tools/punch.stl",
    );
    assert_eq!(
        (parse.location.line, parse.location.column),
        (Some(7), None)
    );
}
