//! What the acceptance tests share: tool surfaces, materials and blanks, runs into temporary
//! results files, and comparisons.

#![allow(dead_code, reason = "each test file uses some of the helpers")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use formsim_core::id::NodeId;
use formsim_core::math::{Vec2, Vec3};
use formsim_element::ShellParams;
use formsim_explicit::{
    Clamp, Control, ExplicitError, Fixed, FormingSetup, Motion, NodeVelocity, Progress, RunSummary,
    Stroke, Tool, run,
};
use formsim_geom::{TriMesh, VertexId};
use formsim_material::{Elastic, Hardening, HardeningTable, VonMises};
use formsim_mesh::{QuadMesh, Rectangle};
use formsim_results::{Header, ResultsWriter, WriteSummary};

/// The course steel's Young's modulus, in MPa.
pub const E: f64 = 207_000.0;
/// Its Poisson's ratio.
pub const NU: f64 = 0.28;
/// Its density, in t/mm³.
pub const DENSITY: f64 = 7.85e-9;

/// The von Mises material with the steel's elastic constants and a flat table at 10⁶ MPa,
/// which no point reaches (the task's pitfalls): elastic in practice.
pub fn elastic_material() -> VonMises {
    table_material(vec![(0.0, 1e6), (1.0, 1e6)])
}

/// The von Mises material with the steel's elastic constants and the hardening table `points`
/// (ε̄p, σy in MPa).
pub fn table_material(points: Vec<(f64, f64)>) -> VonMises {
    VonMises {
        elastic: Elastic::new(E, NU).expect("valid elastic constants"),
        hardening: Hardening::Table(HardeningTable::new(points).expect("a valid table")),
    }
}

/// The steel with the BH250 curve of formsim-material's test data: 251 points (ε̄p, σy in
/// MPa) from ε̄p = 0 to 0.5.
pub fn bh250_material() -> VonMises {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../formsim-material/tests/data/bh250.csv");
    let text =
        fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let points: Vec<(f64, f64)> = text
        .lines()
        .filter(|line| !line.starts_with('#') && !line.starts_with("eps_p"))
        .map(|line| {
            let (eps_p, sigma_y) = line.split_once(',').expect("two columns");
            (
                eps_p.parse().expect("ε̄p is a number"),
                sigma_y.parse().expect("σy is a number"),
            )
        })
        .collect();
    assert_eq!(points.len(), 251, "the BH250 curve has 251 points");
    table_material(points)
}

/// NIP points through the thickness and SPEC.md's hourglass coefficients, 0.05 each.
pub fn shell(nip: usize) -> ShellParams {
    ShellParams::new(nip, 0.05, 0.05, 0.05).expect("valid shell parameters")
}

/// The rectangle [x0, x0 + width] × [y0, y0 + height] at z = 0, meshed with the element size
/// h by formsim-mesh.
pub fn rectangle(x0: f64, y0: f64, width: f64, height: f64, h: f64) -> QuadMesh {
    Rectangle {
        corner: Vec2::new(x0, y0),
        width,
        height,
    }
    .mesh(0.0, h)
    .expect("a valid rectangle")
}

/// A setup of `mesh` with t0 = 1 mm, the steel's density, `material`, NIP `nip`, no clamps,
/// no tools, the end time `end_time`, the factor 0.9, no output times and the blank at rest.
pub fn setup(mesh: QuadMesh, material: VonMises, nip: usize, end_time: f64) -> FormingSetup {
    FormingSetup {
        mesh,
        thickness: 1.0,
        density: DENSITY,
        material,
        shell: shell(nip),
        clamps: Vec::new(),
        tools: Vec::new(),
        end_time,
        time_step_factor: 0.9,
        output_times: Vec::new(),
        initial_velocities: None,
    }
}

/// Clamps of `fixed` for each of `nodes`.
pub fn clamps(nodes: &[NodeId], fixed: Fixed) -> Vec<Clamp> {
    nodes.iter().map(|&node| Clamp { node, fixed }).collect()
}

/// The end time of the pressed plate, in s: the punch's stroke, 1 mm at 1000 mm/s with ramps
/// of 0.2 ms, ends there.
pub const PRESSED_END: f64 = 1.2e-3;

/// A 10 × 10 mm blank about the origin in 4 × 4 elements, t0 1 mm, NIP 3, the BH250 curve,
/// its boundary clamped in all six degrees of freedom, with three tools that each touch one
/// node, and three output times, in no order:
///
/// 0. the punch: a sphere of radius 4 mm under the centre node, its apex 0.1 mm below the
///    blank's lower surface, pressed 1 mm along +Z at 1000 mm/s with ramps of 0.2 ms;
/// 1. a fixed stop: a flat 2.5 × 2.5 mm square, normal −Z, over the node at (2.5, 2.5),
///    0.005 mm into the blank's upper surface at t = 0 (g = −0.005 mm, above −0.01 t0, so no
///    initial penetration): the node has a contact force from the start;
/// 2. a pad: the same square over the node at (−2.5, −2.5), touching the upper surface
///    (g = 0), pressed 0.1 mm along −Z at 200 mm/s with ramps of 0.2 ms.
///
/// The blank yields under the punch, and its time step changes while the tools touch it.
pub fn pressed_plate() -> FormingSetup {
    let mesh = rectangle(-5.0, -5.0, 10.0, 10.0, 2.5);
    let boundary = mesh.boundary_nodes();
    let mut s = setup(mesh, bh250_material(), 3, PRESSED_END);
    s.clamps = clamps(&boundary, Fixed::All);
    s.tools = vec![
        Tool {
            name: "punch".into(),
            mesh: hemisphere(Vec3::new(0.0, 0.0, -4.6), 4.0, 8, 8, true),
            motion: Motion::prescribed(
                Vec3::z(),
                Stroke::new(1.0, 1000.0, 2e-4).expect("a valid stroke"),
            )
            .expect("a valid axis"),
        },
        Tool {
            name: "stop".into(),
            mesh: plate(1.25, 1.25, 2.5, 2, 0.495, false),
            motion: Motion::Fixed,
        },
        Tool {
            name: "pad".into(),
            mesh: plate(-3.75, -3.75, 2.5, 2, 0.5, false),
            motion: Motion::prescribed(
                Vec3::new(0.0, 0.0, -1.0),
                Stroke::new(0.1, 200.0, 2e-4).expect("a valid stroke"),
            )
            .expect("a valid axis"),
        },
    ];
    s.output_times = vec![0.6e-3, 0.3e-3, 0.9e-3];
    s
}

/// The start option with the nodes translating at `velocities`, in mm/s, and not turning.
pub fn translating(velocities: Vec<Vec3>) -> Option<Vec<NodeVelocity>> {
    Some(
        velocities
            .into_iter()
            .map(NodeVelocity::translation)
            .collect(),
    )
}

/// The folder of this test process's files under Cargo's temporary folder, made at the
/// first call. Its name holds the process ID and the time of the first call: Windows reuses
/// process IDs soon. Folders older than a day are removed.
pub fn temp_dir() -> PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("formsim-explicit");
        remove_old_entries(&root);
        let start = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |time| time.as_nanos());
        let dir = root.join(format!("process-{}-{start}", process::id()));
        fs::create_dir_all(&dir).expect("the temporary folder can be created");
        dir
    })
    .clone()
}

/// Removes the entries of `root` that have not changed for a day; one that is still in use
/// stays until a later run.
fn remove_old_entries(root: &Path) {
    const DAY: std::time::Duration = std::time::Duration::from_secs(24 * 60 * 60);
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

/// A new path for a results file in this process's folder, named after `name`.
pub fn results_path(name: &str) -> PathBuf {
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    let n = COUNT.fetch_add(1, Ordering::Relaxed);
    temp_dir().join(format!("{name}-{n}.fsres"))
}

/// Runs `setup` into a new results file at `path` and finishes the writer afterwards,
/// whatever the outcome, as FS-111 does.
pub fn run_to_file(
    setup: &FormingSetup,
    path: &Path,
    progress: impl FnMut(&Progress) -> Control,
) -> (Result<RunSummary, ExplicitError>, WriteSummary) {
    let mut writer = ResultsWriter::create(path, Header::RESULTS).expect("a new results file");
    let result = run(setup, &mut writer, progress);
    let written = writer.finish().expect("the writer finishes");
    (result, written)
}

/// A progress callback that never cancels.
pub fn go_on(_: &Progress) -> Control {
    Control::Continue
}

/// |actual − expected| <= rel·|expected|.
pub fn assert_rel(actual: f64, expected: f64, rel: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= rel * expected.abs(),
        "{what}: {actual:e}, expected {expected:e} within {rel:e} relative"
    );
}

fn tri(a: u32, b: u32, c: u32) -> [VertexId; 3] {
    [VertexId::new(a), VertexId::new(b), VertexId::new(c)]
}

/// The square plate [x0, x0 + size] × [y0, y0 + size] at the height z, made of n × n squares,
/// each split into two triangles. Its normal is +Z when `up`, else −Z. An open surface: its
/// border is an open boundary.
pub fn plate(x0: f64, y0: f64, size: f64, n: u32, z: f64, up: bool) -> TriMesh {
    let mut vertices = Vec::new();
    for j in 0..=n {
        for i in 0..=n {
            vertices.push(Vec3::new(
                x0 + size * (f64::from(i) / f64::from(n)),
                y0 + size * (f64::from(j) / f64::from(n)),
                z,
            ));
        }
    }
    let id = |i: u32, j: u32| j * (n + 1) + i;
    let mut triangles = Vec::new();
    for j in 0..n {
        for i in 0..n {
            let (a, b, c, d) = (id(i, j), id(i + 1, j), id(i + 1, j + 1), id(i, j + 1));
            if up {
                triangles.push(tri(a, b, c));
                triangles.push(tri(a, c, d));
            } else {
                triangles.push(tri(a, c, b));
                triangles.push(tri(a, d, c));
            }
        }
    }
    TriMesh::new(vertices, triangles).expect("a valid plate")
}

/// Half of the sphere of radius `r` about `centre`, an open surface with its normals outward:
/// the half above the centre when `upper`, else the half below. `rings` rings of latitude
/// from the pole to the equator, each of 4·`quarter` vertices.
///
/// Four-fold symmetric about the vertical axis through the centre, exactly: each ring's
/// vertices are one quarter turned by exact quarter turns, (x, y) → (−y, x) about the axis,
/// and every quad between two rings is split along the same diagonal.
pub fn hemisphere(centre: Vec3, r: f64, rings: u32, quarter: u32, upper: bool) -> TriMesh {
    let side = if upper { 1.0 } else { -1.0 };
    let around = 4 * quarter;
    let mut vertices = vec![centre + Vec3::new(0.0, 0.0, side * r)];
    for k in 1..=rings {
        // The angle from the pole.
        let alpha = std::f64::consts::FRAC_PI_2 * (f64::from(k) / f64::from(rings));
        let (rho, z) = (r * alpha.sin(), side * r * alpha.cos());
        let first: Vec<(f64, f64)> = (0..quarter)
            .map(|j| {
                let phi = std::f64::consts::FRAC_PI_2 * (f64::from(j) / f64::from(quarter));
                (rho * phi.cos(), rho * phi.sin())
            })
            .collect();
        let mut turned = first.clone();
        for _ in 0..4 {
            for &(x, y) in &turned {
                vertices.push(centre + Vec3::new(x, y, z));
            }
            turned = turned.iter().map(|&(x, y)| (-y, x)).collect();
        }
    }
    let ring = |k: u32, j: u32| 1 + (k - 1) * around + j % around;
    let mut triangles = Vec::new();
    for j in 0..around {
        let (b, c) = (ring(1, j), ring(1, j + 1));
        triangles.push(if upper { tri(0, b, c) } else { tri(0, c, b) });
    }
    for k in 1..rings {
        for j in 0..around {
            let (a, b) = (ring(k, j), ring(k, j + 1));
            let (c, d) = (ring(k + 1, j + 1), ring(k + 1, j));
            if upper {
                triangles.push(tri(a, d, c));
                triangles.push(tri(a, c, b));
            } else {
                triangles.push(tri(a, b, c));
                triangles.push(tri(a, c, d));
            }
        }
    }
    TriMesh::new(vertices, triangles).expect("a valid hemisphere")
}
