//! What formsim-app's tests share: their results files, written with formsim-results' writer,
//! a dev-dependency only (the owner's decision of 2026-12-25), the values those files must
//! give, worked out by hand from the definitions (thinning = (t0 − t)/t0, ADR-0005; the nodal
//! value is the area-weighted mean of the elements at the node), and loading a file through
//! the loader.

#![allow(dead_code, reason = "each test file uses its own part")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use formsim_app::loader::{Loaded, Loader};
use formsim_app::viewer::Viewer;
use formsim_results::ToolMesh as ToolRecord;
use formsim_results::{
    Header, MeshRecord, OperationKind, OperationRecord, ResultsWriter, StateRecord,
};

/// The blank's nodes at t = 0, in mm: 2 × 1 square elements of 1 mm in the plane z = 0.
///
/// ```text
/// 3 ---- 4 ---- 5
/// |  e0  |  e1  |
/// 0 ---- 1 ---- 2
/// ```
pub const NODES: [[f32; 3]; 6] = [
    [0.0, 0.0, 0.0],
    [1.0, 0.0, 0.0],
    [2.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [1.0, 1.0, 0.0],
    [2.0, 1.0, 0.0],
];

/// The elements e0 and e1, counterclockwise about +z.
pub const ELEMENTS: [[u32; 4]; 2] = [[0, 1, 4, 3], [1, 2, 5, 4]];

/// The initial thickness t0 of both elements, in mm.
pub const T0: f32 = 1.0;

/// The punch in its own frame: a square of 1 mm, two triangles.
pub const PUNCH_VERTICES: [[f32; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [1.0, 0.0, 0.0],
    [1.0, 1.0, 0.0],
    [0.0, 1.0, 0.0],
];
/// The punch's triangles.
pub const PUNCH_TRIANGLES: [[u32; 3]; 2] = [[0, 1, 2], [0, 2, 3]];

/// The die in its own frame: one triangle with legs of 2 mm.
pub const DIE_VERTICES: [[f32; 3]; 3] = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]];
/// The die's triangle.
pub const DIE_TRIANGLES: [[u32; 3]; 1] = [[0, 1, 2]];

/// A state of a test file.
#[derive(Clone, Copy, Debug)]
pub struct State {
    /// The time, in s.
    pub time: f64,
    /// The thicknesses of e0 and e1, in mm.
    pub thickness: [f32; 2],
    /// The blank's displacement along z, in mm: a rigid motion, so both elements keep their
    /// area of 1 mm² and the nodal means weigh them equally.
    pub z: f32,
    /// The punch's position, in mm.
    pub punch: [f32; 3],
    /// The die's position, in mm.
    pub die: [f32; 3],
}

/// The good file's three states. Every value is exact in f32 and f64, so the expected values
/// below are exact too.
pub const STATES: [State; 3] = [
    State {
        time: 0.0,
        thickness: [1.0, 1.0],
        z: 0.0,
        punch: [0.5, 0.0, 1.0],
        die: [0.0, -0.5, -1.0],
    },
    State {
        time: 0.001,
        thickness: [0.875, 0.75],
        z: -0.25,
        punch: [0.5, 0.0, 0.75],
        die: [0.0, -0.5, -1.125],
    },
    State {
        time: 0.002,
        thickness: [0.9375, 0.625],
        z: -0.5,
        punch: [0.5, 0.0, 0.5],
        die: [0.0, -0.5, -1.25],
    },
];

/// The thinning at each node in %, per state of [`STATES`]. The elements' thinning,
/// 100·(t0 − t)/t0, is (0, 0), (12.5, 25) and (6.25, 37.5); nodes 0 and 3 have only e0, nodes 2
/// and 5 only e1, and nodes 1 and 4 both, with equal areas, so they take the plain mean:
/// 18.75 and 21.875.
pub const NODAL: [[f32; 6]; 3] = [
    [0.0; 6],
    [12.5, 18.75, 25.0, 12.5, 18.75, 25.0],
    [6.25, 21.875, 37.5, 6.25, 21.875, 37.5],
];

/// The thinning range (min, max) in % of each state of [`STATES`], over its nodes.
pub const RANGES: [(f32, f32); 3] = [(0.0, 0.0), (12.5, 25.0), (6.25, 37.5)];

/// The thinning range over the three states.
pub const GLOBAL_RANGE: (f32, f32) = (0.0, 37.5);

/// The box (min, max) around each state's blank and tools, in mm. In x the die (0 to 2)
/// spans the blank (0 to 2) and the punch (0.5 to 1.5); in y the die spans −0.5 to 1.5; in z
/// the punch is the top and the die the bottom.
pub const STATE_BOUNDS: [([f32; 3], [f32; 3]); 3] = [
    ([0.0, -0.5, -1.0], [2.0, 1.5, 1.0]),
    ([0.0, -0.5, -1.125], [2.0, 1.5, 0.75]),
    ([0.0, -0.5, -1.25], [2.0, 1.5, 0.5]),
];

/// The box around the three states.
pub const BOUNDS: ([f32; 3], [f32; 3]) = ([0.0, -0.5, -1.25], [2.0, 1.5, 1.0]);

/// The blank's node positions in `state`.
pub fn nodes_at(state: &State) -> Vec<[f32; 3]> {
    NODES.iter().map(|&[x, y, z]| [x, y, z + state.z]).collect()
}

/// `vertices` moved by `position`.
pub fn moved(vertices: &[[f32; 3]], position: [f32; 3]) -> Vec<[f32; 3]> {
    vertices
        .iter()
        .map(|v| [v[0] + position[0], v[1] + position[1], v[2] + position[2]])
        .collect()
}

/// The record of `state`: zero stresses and strains, one integration point.
pub fn record(state: &State) -> StateRecord {
    StateRecord {
        time: state.time,
        nodes: nodes_at(state),
        thickness: state.thickness.to_vec(),
        stress: vec![[0.0; 3]; 2],
        plastic_strain: vec![0.0; 2],
        transverse_shear: vec![[0.0; 2]; 2],
        tool_positions: vec![state.punch, state.die],
    }
}

/// The records of [`STATES`].
pub fn records() -> Vec<StateRecord> {
    STATES.iter().map(record).collect()
}

/// The punch and the die, in this order.
pub fn tools() -> Vec<ToolRecord> {
    vec![
        ToolRecord {
            name: "Punch".to_owned(),
            vertices: PUNCH_VERTICES.to_vec(),
            triangles: PUNCH_TRIANGLES.to_vec(),
        },
        ToolRecord {
            name: "Die".to_owned(),
            vertices: DIE_VERTICES.to_vec(),
            triangles: DIE_TRIANGLES.to_vec(),
        },
    ]
}

/// How a test file ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// With its END record, as a run that finished closes it.
    Finished,
    /// Without it: the writer is dropped without `finish()`, as a crashed run leaves it.
    Cut,
}

/// The tests' own temporary folder, new for each test process, in Cargo's folder for
/// integration tests; folders that earlier runs left for more than a day are removed.
fn temp_dir() -> PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("formsim-app");
        remove_old_entries(&root);
        let start = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |time| time.as_nanos());
        let dir = root.join(format!("process-{}-{start}", process::id()));
        fs::create_dir_all(&dir).expect("the temporary folder can be made");
        dir
    })
    .clone()
}

/// Removes the entries of `root` that have not changed for a day; one that is still in use
/// stays until a later run.
fn remove_old_entries(root: &Path) {
    const DAY: Duration = Duration::from_secs(24 * 60 * 60);
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let old = entry
            .metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|modified| modified.elapsed().ok())
            .is_some_and(|age| age > DAY);
        if old {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

/// The path of the results file of the test `name`, in a new, empty folder of its own.
pub fn file_path(name: &str) -> PathBuf {
    let folder = temp_dir().join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("the test's folder can be made");
    folder.join("forming.fsres")
}

/// Writes a results file at `path`: one forming operation with `tools`, the blank's mesh
/// ([`NODES`], [`ELEMENTS`], [`T0`], one integration point), and `states`, ending as `end`
/// says. The writer checks the arrays' sizes, not their values, so a value may be NaN or
/// infinite.
pub fn write(path: &Path, tools: Vec<ToolRecord>, states: &[StateRecord], end: End) {
    let mut writer =
        ResultsWriter::create(path, Header::RESULTS).expect("the test file can be created");
    writer
        .write_operation(OperationRecord {
            kind: OperationKind::FORMING,
            tools,
        })
        .expect("the operation fits");
    writer
        .write_mesh(MeshRecord {
            integration_points: 1,
            nodes: NODES.to_vec(),
            elements: ELEMENTS.to_vec(),
            initial_thickness: vec![T0; ELEMENTS.len()],
        })
        .expect("the mesh fits");
    for state in states {
        writer.write_state(state.clone()).expect("the state fits");
    }
    match end {
        End::Finished => {
            writer.finish().expect("the test file is written");
        }
        End::Cut => drop(writer),
    }
}

/// The good file of the test `name`: [`STATES`] with [`tools`], finished.
pub fn good_file(name: &str) -> PathBuf {
    let path = file_path(name);
    write(&path, tools(), &records(), End::Finished);
    path
}

/// The states of the file whose values are not finite in some states (FS-113, criterion 7):
///
/// 0. [`STATES`]\[0\], at t = 0;
/// 1. a NaN thickness of e1, at t = 0.001;
/// 2. an infinite z of node 2, at t = 0.002;
/// 3. a punch at x = −∞, at t = 0.003;
/// 4. a NaN time;
/// 5. [`STATES`]\[1\] at t = 0.005, with the range [`RANGES`]\[1\].
///
/// States 1 to 5 have the values of [`STATES`]\[1\] apart from their own change.
pub fn not_finite_records() -> Vec<StateRecord> {
    let good = record(&STATES[0]);
    let later = record(&STATES[1]);
    let mut nan_thickness = later.clone();
    nan_thickness.time = 0.001;
    nan_thickness.thickness[1] = f32::NAN;
    let mut infinite_node = later.clone();
    infinite_node.time = 0.002;
    infinite_node.nodes[2][2] = f32::INFINITY;
    let mut infinite_tool = later.clone();
    infinite_tool.time = 0.003;
    infinite_tool.tool_positions[0][0] = f32::NEG_INFINITY;
    let mut nan_time = later.clone();
    nan_time.time = f64::NAN;
    let mut last = later;
    last.time = 0.005;
    vec![
        good,
        nan_thickness,
        infinite_node,
        infinite_tool,
        nan_time,
        last,
    ]
}

/// The file of [`not_finite_records`], finished.
pub fn not_finite_file(name: &str) -> PathBuf {
    let path = file_path(name);
    write(&path, tools(), &not_finite_records(), End::Finished);
    path
}

/// A file whose die has a vertex at x = +∞, so that none of its states can be drawn:
/// [`STATES`]\[0\] and \[1\], finished.
pub fn infinite_vertex_file(name: &str) -> PathBuf {
    let path = file_path(name);
    let mut tools = tools();
    tools[1].vertices[1][0] = f32::INFINITY;
    write(&path, tools, &records()[..2], End::Finished);
    path
}

/// The file of a run that crashed while it wrote its third state: [`STATES`] without the END
/// record, and without the last 10 bytes of the third state's record. It opens with the first
/// two states.
pub fn cut_file(name: &str) -> PathBuf {
    let path = file_path(name);
    write(&path, tools(), &records(), End::Cut);
    let length = fs::metadata(&path).expect("the cut file exists").len();
    fs::OpenOptions::new()
        .write(true)
        .open(&path)
        .and_then(|file| file.set_len(length - 10))
        .expect("the cut file can be shortened");
    path
}

/// The good file with format version 7 in its header, the u32 at offset 12, little-endian:
/// a file of a FormSim that this one does not read.
pub fn other_version_file(name: &str) -> PathBuf {
    let path = good_file(name);
    let mut bytes = fs::read(&path).expect("the good file is there");
    bytes[12..16].copy_from_slice(&7_u32.to_le_bytes());
    fs::write(&path, bytes).expect("the file can be changed");
    path
}

/// A file that is not a FormSim file: an ASCII STL file of 26 bytes, given the results file's
/// name, as a user who picks the wrong file gives it.
pub fn text_file(name: &str) -> PathBuf {
    let path = file_path(name);
    fs::write(&path, "solid tool\nendsolid tool\n").expect("the text file can be written");
    path
}

/// A finished file without states: the operation and the mesh only.
pub fn no_states_file(name: &str) -> PathBuf {
    let path = file_path(name);
    write(&path, tools(), &[], End::Finished);
    path
}

/// A finished file whose blank has no nodes and no elements, with the tools and two states
/// at the positions of the first two of [`STATES`]: the solver never writes such a mesh, but
/// the format allows it.
pub fn no_nodes_file(name: &str) -> PathBuf {
    let path = file_path(name);
    let mut writer =
        ResultsWriter::create(&path, Header::RESULTS).expect("the test file can be created");
    writer
        .write_operation(OperationRecord {
            kind: OperationKind::FORMING,
            tools: tools(),
        })
        .expect("the operation fits");
    writer
        .write_mesh(MeshRecord {
            integration_points: 1,
            nodes: Vec::new(),
            elements: Vec::new(),
            initial_thickness: Vec::new(),
        })
        .expect("a mesh without nodes fits");
    for state in &STATES[..2] {
        writer
            .write_state(StateRecord {
                time: state.time,
                nodes: Vec::new(),
                thickness: Vec::new(),
                stress: Vec::new(),
                plastic_strain: Vec::new(),
                transverse_shear: Vec::new(),
                tool_positions: vec![state.punch, state.die],
            })
            .expect("a state without nodes fits");
    }
    writer.finish().expect("the test file is written");
    path
}

/// A finished file with one state, [`STATES`]\[1\].
pub fn one_state_file(name: &str) -> PathBuf {
    let path = file_path(name);
    write(&path, tools(), &[record(&STATES[1])], End::Finished);
    path
}

/// A path in the test's own folder where no file is.
pub fn missing_file(name: &str) -> PathBuf {
    file_path(name)
}

/// Opens the file at `path` through the loader, on its worker thread, polling as the app's
/// frames do, for at most 60 s.
#[track_caller]
pub fn load(path: &Path) -> Loaded {
    let mut loader = Loader::start(path.to_path_buf());
    let start = Instant::now();
    loop {
        if let Some(loaded) = loader.poll() {
            return loaded;
        }
        assert!(
            start.elapsed() < Duration::from_secs(60),
            "{} did not open in 60 s",
            path.display()
        );
        thread::sleep(Duration::from_millis(2));
    }
}

/// The viewer of the file at `path`, which must open.
#[track_caller]
pub fn viewer(path: &Path) -> Viewer {
    load(path).unwrap_or_else(|dialog| panic!("{} does not open: {dialog:?}", path.display()))
}
