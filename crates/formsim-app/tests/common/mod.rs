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

/// The nodes of the uneven file's mesh record, the blank before its states, in mm: 3 × 1
/// square elements of 1 mm in the plane z = 0, at y = −3 to −2, so that each inner node has
/// two elements and the elements' extremes are not the nodes' extremes. The states keep their
/// y and set their own x ([`UNEVEN_X`]) and z ([`UNEVEN_Z`]).
///
/// ```text
/// 4 ---- 5 ---- 6 ---- 7
/// |  e0  |  e1  |  e2  |
/// 0 ---- 1 ---- 2 ---- 3
/// ```
pub const UNEVEN_NODES: [[f32; 3]; 8] = [
    [0.0, -3.0, 0.0],
    [1.0, -3.0, 0.0],
    [2.0, -3.0, 0.0],
    [3.0, -3.0, 0.0],
    [0.0, -2.0, 0.0],
    [1.0, -2.0, 0.0],
    [2.0, -2.0, 0.0],
    [3.0, -2.0, 0.0],
];

/// The uneven file's elements e0, e1 and e2, counterclockwise about +z.
pub const UNEVEN_ELEMENTS: [[u32; 4]; 3] = [[0, 1, 5, 4], [1, 2, 6, 5], [2, 3, 7, 6]];

/// The initial thickness t0 of the uneven file's elements, in mm: not 1, so that the thinning
/// (t0 − t)/t0 differs from 1 − t.
pub const UNEVEN_T0: f32 = 2.0;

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

/// The uneven file's times, in s.
pub const UNEVEN_TIMES: [f64; 3] = [0.0, 0.001, 0.002];

/// The x of the uneven file's nodes 0 to 3 and 4 to 7 in each state. In state 1 the middle
/// element e1 is stretched to 3 mm along x, so that its area is 3 mm² while e0's and e2's stay
/// 1 mm²; in states 0 and 2 every node's x is the mesh's.
pub const UNEVEN_X: [[f32; 4]; 3] = [
    [0.0, 1.0, 2.0, 3.0],
    [0.0, 1.0, 4.0, 5.0],
    [0.0, 1.0, 2.0, 3.0],
];

/// The z of the whole uneven blank in each state, in mm: above z = 0, as are the tools, so
/// that no box of the uneven file holds the origin and a box that starts from it is wrong. In
/// y, the blank and the tools lie below 0, so that a box whose maximum starts from 0 is wrong
/// too.
pub const UNEVEN_Z: [f32; 3] = [4.0, 3.75, 3.5];

/// The thicknesses of e0, e1 and e2 in each state of the uneven file, in mm (t0 = 2). The
/// elements' thinning, 100·(t0 − t)/t0, is (−12.5, −12.5, −12.5), (0, 50, −25) and
/// (0, 25, 12.5) %: the whole blank is thicker in state 0, so that its range is below 0 and a
/// range that starts from 0 is wrong, and e2 gets thicker in state 1.
pub const UNEVEN_THICKNESS: [[f32; 3]; 3] = [[2.25, 2.25, 2.25], [2.0, 1.0, 2.5], [2.0, 1.5, 1.75]];

/// The punch's and the die's positions in each state of the uneven file, in mm: the die is
/// lowest in state 1, the middle one. In y the punch's position is −3, so that it spans −3 to
/// −2 as the blank does, and the die's is −3.5, so that it spans −3.5 to −1.5.
pub const UNEVEN_TOOLS: [[[f32; 3]; 2]; 3] = [
    [[0.5, -3.0, 5.0], [0.0, -3.5, 3.0]],
    [[0.5, -3.0, 4.5], [0.0, -3.5, 2.0]],
    [[0.5, -3.0, 4.25], [0.0, -3.5, 2.5]],
];

/// The thinning at each node of the uneven file in %, per state: the area-weighted mean of the
/// elements' thinning at the node (ADR-0005), with the areas of the state.
///
/// - State 0: −12.5 everywhere.
/// - State 1, with the areas (1, 3, 1) mm²: nodes 0 and 4 have only e0, 0; nodes 1 and 5
///   (1·0 + 3·50)/4 = 37.5; nodes 2 and 6 (3·50 + 1·(−25))/4 = 31.25; nodes 3 and 7 only e2,
///   −25. A plain mean would give 25 and 12.5, and the elements' range is (−25, 50), not the
///   nodes' (−25, 37.5).
/// - State 2, with equal areas: 0, (0 + 25)/2 = 12.5, (25 + 12.5)/2 = 18.75 and 12.5. The
///   elements' range is (0, 25), the nodes' (0, 18.75).
pub const UNEVEN_NODAL: [[f32; 8]; 3] = [
    [-12.5; 8],
    [0.0, 37.5, 31.25, -25.0, 0.0, 37.5, 31.25, -25.0],
    [0.0, 12.5, 18.75, 12.5, 0.0, 12.5, 18.75, 12.5],
];

/// The thinning range (min, max) in % of each state of the uneven file, over its nodes.
pub const UNEVEN_RANGES: [(f32, f32); 3] = [(-12.5, -12.5), (-25.0, 37.5), (0.0, 18.75)];

/// The uneven file's thinning range over its three states: both ends from state 1, the middle
/// one, so that a range that keeps the first or the last state's end is wrong.
pub const UNEVEN_GLOBAL_RANGE: (f32, f32) = (-25.0, 37.5);

/// The box (min, max) around each state of the uneven file, in mm. In x the blank spans 0 to 3
/// (5 in state 1), beyond the die (0 to 2) and the punch (0.5 to 1.5); in y the die spans −3.5
/// to −1.5, beyond the blank and the punch (−3 to −2); in z the punch is the top and the die
/// the bottom.
pub const UNEVEN_STATE_BOUNDS: [([f32; 3], [f32; 3]); 3] = [
    ([0.0, -3.5, 3.0], [3.0, -1.5, 5.0]),
    ([0.0, -3.5, 2.0], [5.0, -1.5, 4.5]),
    ([0.0, -3.5, 2.5], [3.0, -1.5, 4.25]),
];

/// The box around the uneven file's three states: the x maximum and the z minimum from state
/// 1, the z maximum from state 0, so that a box that keeps one state's corner is wrong; its y
/// maximum is below 0, and its z minimum above.
pub const UNEVEN_BOUNDS: ([f32; 3], [f32; 3]) = ([0.0, -3.5, 2.0], [5.0, -1.5, 5.0]);

/// The uneven file's node positions in state `k`.
pub fn uneven_nodes_at(k: usize) -> Vec<[f32; 3]> {
    (0..8)
        .map(|n| [UNEVEN_X[k][n % 4], UNEVEN_NODES[n][1], UNEVEN_Z[k]])
        .collect()
}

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

/// The blank's mesh: [`NODES`], [`ELEMENTS`], [`T0`], one integration point.
pub fn mesh() -> MeshRecord {
    MeshRecord {
        integration_points: 1,
        nodes: NODES.to_vec(),
        elements: ELEMENTS.to_vec(),
        initial_thickness: vec![T0; ELEMENTS.len()],
    }
}

/// Writes a results file at `path`: one forming operation with `tools`, the blank's mesh
/// ([`mesh`]), and `states`, ending as `end` says. The writer checks the arrays' sizes, not
/// their values, so a value may be NaN or infinite.
pub fn write(path: &Path, tools: Vec<ToolRecord>, states: &[StateRecord], end: End) {
    write_with_mesh(path, mesh(), tools, states, end);
}

/// Writes a results file at `path` as [`write`] does, with the blank's mesh `mesh`.
pub fn write_with_mesh(
    path: &Path,
    mesh: MeshRecord,
    tools: Vec<ToolRecord>,
    states: &[StateRecord],
    end: End,
) {
    let mut writer =
        ResultsWriter::create(path, Header::RESULTS).expect("the test file can be created");
    writer
        .write_operation(OperationRecord {
            kind: OperationKind::FORMING,
            tools,
        })
        .expect("the operation fits");
    writer.write_mesh(mesh).expect("the mesh fits");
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

/// The uneven file of the test `name`, finished: the blank of [`UNEVEN_NODES`],
/// [`UNEVEN_ELEMENTS`] and [`UNEVEN_T0`], the [`tools`], and three states of
/// [`UNEVEN_TIMES`], [`UNEVEN_X`], [`UNEVEN_Z`], [`UNEVEN_THICKNESS`] and [`UNEVEN_TOOLS`],
/// with zero stresses and strains. Its values are exact in f32 and f64.
pub fn uneven_file(name: &str) -> PathBuf {
    let path = file_path(name);
    let mesh = MeshRecord {
        integration_points: 1,
        nodes: UNEVEN_NODES.to_vec(),
        elements: UNEVEN_ELEMENTS.to_vec(),
        initial_thickness: vec![UNEVEN_T0; UNEVEN_ELEMENTS.len()],
    };
    let states: Vec<StateRecord> = (0..3)
        .map(|k| StateRecord {
            time: UNEVEN_TIMES[k],
            nodes: uneven_nodes_at(k),
            thickness: UNEVEN_THICKNESS[k].to_vec(),
            stress: vec![[0.0; 3]; 3],
            plastic_strain: vec![0.0; 3],
            transverse_shear: vec![[0.0; 2]; 3],
            tool_positions: UNEVEN_TOOLS[k].to_vec(),
        })
        .collect();
    write_with_mesh(&path, mesh, tools(), &states, End::Finished);
    path
}

/// The states of the file whose values are not finite in some states (FS-113, criterion 7).
/// Each kind of value is NaN in one state and infinite in another where both can be written,
/// so that a check for only one of the two is caught:
///
/// 0. [`STATES`]\[0\], at t = 0;
/// 1. a NaN thickness of e1, at t = 0.001;
/// 2. an infinite thickness of e0, at t = 0.002, whose thinning is −∞;
/// 3. an infinite z of node 2, at t = 0.003;
/// 4. a NaN x of node 4, at t = 0.004;
/// 5. a punch at x = −∞, at t = 0.005;
/// 6. a die at y = NaN, at t = 0.006;
/// 7. a NaN time;
/// 8. an infinite time;
/// 9. e1 folded to no area, at t = 0.009: nodes 2 and 5 at x = 1, on nodes 1 and 4. Every
///    value of the file is finite, but nodes 2 and 5, which only e1 names, get a NaN thinning
///    (0/0 in the area-weighted mean);
/// 10. a NaN σ12 of e0, at t = 0.010;
/// 11. a plastic strain of −∞ in e1, at t = 0.011;
/// 12. an infinite transverse shear σ31 of e1, at t = 0.012;
/// 13. a finite thickness of 1e37 mm in e1, at t = 0.013: its thinning (t0 − t)/t0 is
///     −1e37, finite in f32, but in % it is −1e39 at nodes 2 and 5 and −5e38 at nodes 1 and
///     4, beyond f32's largest value, about 3.4e38: −∞. So a check of the thinning for NaN
///     alone is caught, though the thicknesses are finite;
/// 14. an infinite σ11 of e1, at t = 0.014;
/// 15. a NaN plastic strain in e0, at t = 0.015;
/// 16. a NaN transverse shear σ23 of e0, at t = 0.016;
/// 17. [`STATES`]\[1\] at t = 0.017, with the range [`RANGES`]\[1\].
///
/// States 1 to 17 have the values of [`STATES`]\[1\] apart from their own change.
pub fn not_finite_records() -> Vec<StateRecord> {
    let later = record(&STATES[1]);
    let changed = |time: f64, change: fn(&mut StateRecord)| {
        let mut state = later.clone();
        state.time = time;
        change(&mut state);
        state
    };
    vec![
        record(&STATES[0]),
        changed(0.001, |s| s.thickness[1] = f32::NAN),
        changed(0.002, |s| s.thickness[0] = f32::INFINITY),
        changed(0.003, |s| s.nodes[2][2] = f32::INFINITY),
        changed(0.004, |s| s.nodes[4][0] = f32::NAN),
        changed(0.005, |s| s.tool_positions[0][0] = f32::NEG_INFINITY),
        changed(0.006, |s| s.tool_positions[1][1] = f32::NAN),
        changed(f64::NAN, |_| {}),
        changed(f64::INFINITY, |_| {}),
        changed(0.009, |s| {
            s.nodes[2][0] = 1.0;
            s.nodes[5][0] = 1.0;
        }),
        changed(0.010, |s| s.stress[0][2] = f32::NAN),
        changed(0.011, |s| s.plastic_strain[1] = f32::NEG_INFINITY),
        changed(0.012, |s| s.transverse_shear[1][1] = f32::INFINITY),
        changed(0.013, |s| s.thickness[1] = 1e37),
        changed(0.014, |s| s.stress[1][0] = f32::INFINITY),
        changed(0.015, |s| s.plastic_strain[0] = f32::NAN),
        changed(0.016, |s| s.transverse_shear[0][0] = f32::NAN),
        changed(0.017, |_| {}),
    ]
}

/// The file of [`not_finite_records`], finished.
pub fn not_finite_file(name: &str) -> PathBuf {
    let path = file_path(name);
    write(&path, tools(), &not_finite_records(), End::Finished);
    path
}

/// A file whose die is changed by `change`, and whose two states, [`STATES`]\[0\] and \[1\],
/// put the die at x = `die_x`; finished. The tests give the die a vertex that is not finite, a
/// finite vertex whose sum with a finite position is infinite in f32, or no vertices and a
/// position that is not finite, so that none of the file's states can be drawn.
pub fn die_file(name: &str, change: fn(&mut ToolRecord), die_x: f32) -> PathBuf {
    let path = file_path(name);
    let mut tools = tools();
    change(&mut tools[1]);
    let mut states = records();
    states.truncate(2);
    for state in &mut states {
        state.tool_positions[1][0] = die_x;
    }
    write(&path, tools, &states, End::Finished);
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

/// A file that is not a FormSim file: an ASCII STL file of 25 bytes, given the results file's
/// name, as a user who picks the wrong file gives it. Its first bytes are not the results
/// format's magic string, which the reader checks before the header's length
/// (docs/formats/results.md, "The file header"), so it is not a FormSim file
/// (`api.results.not_formsim`) whatever its length.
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
