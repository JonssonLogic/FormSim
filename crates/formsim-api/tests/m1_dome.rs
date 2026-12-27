//! FS-110: the M1 dome stretch, end to end (docs/validation/m1-demo.md).
//!
//! - Criterion 1: both dome projects in `benchmarks/dome/` validate through formsim-api without
//!   diagnostics and mesh as the task says, and their punch STL files are the output of the
//!   script `benchmarks/dome/punch.rs`: the hemisphere that the task describes.
//! - Criterion 2: the coarse dome runs through formsim-api and passes every plausibility check.
//! - Criterion 3: the full dome's results from `formsim run` pass the same checks. The test
//!   reads them when the environment variable `FORMSIM_DOME_RESULTS` names their file
//!   (docs/validation/m1-demo.md).
//!
//! The checks and their limits are FS-110's: plausibility limits for a walking skeleton, not
//! accuracy targets. docs/validation/log.md records both domes' values and how close each comes
//! to its limit.
//!
//! FS-290 changes two checks as ADR-0013 decided: the balance check counts the history rows
//! from the end of the first ramp on, t ≥ tr, as the kinetic and hourglass checks do, and the
//! hourglass check bounds the magnitude |Ehg| over Eint.

mod common;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use formsim_api::{
    Control, EndTime, FileEnd, Outcome, Project, Results, RunOptions, derived,
    nodal_thinning_percent,
};

// The script's `main`, which writes the files, is not called here; the tests call its `stl`.
#[path = "../../../benchmarks/dome/punch.rs"]
#[allow(dead_code)]
mod punch;

/// The dome's stroke S, in mm (FS-110).
const STROKE: f64 = 20.0;

/// The punch's speed V, in mm/s (FS-110).
const SPEED: f64 = 2000.0;

/// The ramp time tr, in s (FS-110).
const RAMP_TIME: f64 = 0.001;

/// The end time T = S/V + tr = 11 ms, the end of the punch's motion
/// (docs/theory/explicit.md#tool-motion), in s.
const END_TIME: f64 = STROKE / SPEED + RAMP_TIME;

/// How close the last history row's stroke must lie to S, in mm: far above the f32 rounding of
/// a stroke of 20 mm, 2e-6 mm, and far below a stroke that differs from the task's.
const STROKE_TOLERANCE: f64 = 1e-3;

/// The output states after the initial one (FS-110).
const OUTPUT_STATES: usize = 20;

/// The number of integration points through the thickness, NIP (FS-110).
const INTEGRATION_POINTS: usize = 7;

/// The blank's radius and its initial thickness t0, in mm (FS-110).
const BLANK_RADIUS: f64 = 50.0;
const THICKNESS: f64 = 1.0;

/// The punch's sphere: its radius, and the height of its apex, 0.1 mm below the blank's lower
/// surface at z = −t0/2, in mm (FS-110).
const PUNCH_RADIUS: f64 = 25.0;
const PUNCH_APEX_Z: f64 = -0.6;

/// The full dome's mesh, R 50 mm and h 2 mm: its nodes and elements (docs/theory/mesh.md,
/// "Reference values"; FS-110).
const FULL_MESH: (usize, usize) = (2753, 2688);

/// The coarse dome's mesh, R 50 mm and h 5 mm, from mesh.md's "Circle":
/// N = max(2, round((2·25 + π·50/2)/(2·5))) = round(12.85) = 13 and M = max(1, round(25/5)) = 5,
/// so (N + 1)² + 4NM = 456 nodes and N² + 4NM = 429 elements.
const COARSE_MESH: (usize, usize) = (456, 429);

/// The environment variable that names the full dome's results file for
/// [`the_full_domes_results_pass_every_plausibility_check`].
const FULL_DOME_RESULTS: &str = "FORMSIM_DOME_RESULTS";

/// The repository's root, two folders above this crate's.
fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("the crate lies two folders below the repository's root")
        .to_path_buf()
}

/// The full dome's project folder.
fn full_dome() -> PathBuf {
    repository().join("benchmarks/dome")
}

/// The coarse dome's project folder.
fn coarse_dome() -> PathBuf {
    repository().join("benchmarks/dome/coarse")
}

// ------------------------------------------------------------------------------------------
// Criterion 1: the projects and the punch

#[test]
fn both_domes_validate_without_diagnostics_and_mesh_as_the_task_says() {
    for (folder, mesh) in [(full_dome(), FULL_MESH), (coarse_dome(), COARSE_MESH)] {
        let name = folder.display();
        let project =
            Project::open(&folder).unwrap_or_else(|error| panic!("{name} opens: {error}"));
        assert_eq!(project.validate(), [], "{name}");
        let EndTime::EndOfLastMotion(Some(end)) = project.end_time() else {
            panic!(
                "{name} ends at the end of its motion: {:?}",
                project.end_time()
            );
        };
        // S/V + tr, up to the rounding of its two operations.
        assert!((end - END_TIME).abs() <= 1e-15, "{name}: T = {end} s");
        let preview = project
            .mesh()
            .unwrap_or_else(|errors| panic!("{name} meshes: {errors:?}"));
        assert_eq!(
            (preview.nodes.len(), preview.elements.len()),
            mesh,
            "{name}: nodes and elements"
        );
        // The blank: the circle of radius 50 mm about the punch's axis, in the plane z = 0.
        // The outer ring lies on the circle to round-off (mesh.md).
        let radius = preview
            .nodes
            .iter()
            .map(|p| p[0].hypot(p[1]))
            .fold(0.0, f64::max);
        assert!(
            (radius - BLANK_RADIUS).abs() <= 1e-9,
            "{name}: R = {radius}"
        );
        assert!(preview.nodes.iter().all(|p| p[2] == 0.0), "{name}: z = 0");
    }
}

#[test]
fn the_coarse_dome_is_the_full_dome_with_5_mm_elements() {
    let read = |folder: PathBuf| {
        fs::read_to_string(folder.join("formsim-project.json")).expect("the project file reads")
    };
    let full = read(full_dome());
    let (h2, h5) = ("\"element_size\": 2.0\n", "\"element_size\": 5.0\n");
    assert_eq!(full.matches(h2).count(), 1);
    assert_eq!(read(coarse_dome()), full.replace(h2, h5));
}

#[test]
fn the_committed_punch_files_are_the_scripts_output() {
    let expected = punch::stl();
    for folder in [full_dome(), coarse_dome()] {
        let file = folder.join("tools/punch.stl");
        let committed =
            fs::read(&file).unwrap_or_else(|error| panic!("{} reads: {error}", file.display()));
        // Not assert_eq!, which would print 720 kB.
        assert!(
            committed == expected,
            "{} is not benchmarks/dome/punch.rs's output: rebuild it as benchmarks/dome/README.md \
             says",
            file.display()
        );
    }
}

#[test]
fn the_punch_is_the_hemisphere_of_the_task() {
    let file = full_dome().join("tools/punch.stl");
    let triangles = binary_stl(&fs::read(&file).expect("the punch reads"));
    assert!(!triangles.is_empty());
    let centre = [0.0, 0.0, PUNCH_APEX_Z - PUNCH_RADIUS];
    let rim_z = centre[2];
    let mut highest = f64::NEG_INFINITY;
    let mut chordal_error = 0.0_f64;
    for triangle in &triangles {
        let [p, q, r] = triangle.map(|v| v.map(f64::from));
        for v in [p, q, r] {
            // On the sphere, up to the rounding of the f32 coordinates: below 2e-6 mm.
            let distance = norm(sub(v, centre));
            assert!((distance - PUNCH_RADIUS).abs() <= 1e-5, "{v:?}: {distance}");
            highest = highest.max(v[2]);
        }
        // Outward: the normal by the right-hand rule points away from the sphere's centre.
        let n = cross(sub(q, p), sub(r, p));
        let centroid = [0, 1, 2].map(|i| (p[i] + q[i] + r[i]) / 3.0);
        assert!(
            dot(n, sub(centroid, centre)) > 0.0,
            "{triangle:?} faces inward"
        );
        // Every point of the triangle is at least the plane's distance from the centre, so
        // R minus that distance bounds how far the triangle lies inside the sphere. It lies
        // outside by no more than its vertices do, 1e-5 mm, since the distance from the
        // centre is a convex function.
        let plane = dot(sub(p, centre), n) / norm(n);
        chordal_error = chordal_error.max(PUNCH_RADIUS - plane);
    }
    println!("the punch's chordal error: at most {chordal_error:.5} mm");
    assert!(chordal_error < 0.01, "chordal error {chordal_error} mm");
    assert!(
        (highest - PUNCH_APEX_Z).abs() <= 1e-6,
        "the apex at {highest}"
    );

    // Open at the rim and nowhere else: every edge of one triangle lies at z = −25.6 mm, and
    // every other edge has two triangles, which run along it in opposite directions.
    let key = |v: [f32; 3]| v.map(|x| (x + 0.0).to_bits());
    let mut edges: BTreeMap<([u32; 3], [u32; 3]), Vec<bool>> = BTreeMap::new();
    for triangle in &triangles {
        for i in 0..3 {
            let (a, b) = (key(triangle[i]), key(triangle[(i + 1) % 3]));
            edges.entry((a.min(b), a.max(b))).or_default().push(a < b);
        }
    }
    let mut boundary = 0;
    for ((a, b), directions) in &edges {
        match directions.as_slice() {
            [_] => {
                boundary += 1;
                for v in [a, b] {
                    let z = f64::from(f32::from_bits(v[2]));
                    assert!((z - rim_z).abs() <= 1e-5, "a boundary edge at z = {z}");
                }
            }
            [first, second] => assert_ne!(first, second, "an edge with two triangles"),
            _ => panic!("an edge with {} triangles", directions.len()),
        }
    }
    assert!(boundary > 0, "the punch is open at its rim");

    // Four-fold symmetric about the Z axis, bit for bit: a quarter turn, (x, y) to (−y, x),
    // maps every triangle onto a triangle of the punch, with its vertices in the same order.
    let canonical = |triangle: [[f32; 3]; 3]| {
        let keys = triangle.map(key);
        let first = (0..3).min_by_key(|&i| keys[i]).expect("three vertices");
        [0, 1, 2].map(|i| keys[(first + i) % 3])
    };
    let set: BTreeSet<_> = triangles.iter().map(|&t| canonical(t)).collect();
    assert_eq!(set.len(), triangles.len(), "a triangle appears twice");
    for triangle in &triangles {
        let turned = triangle.map(|[x, y, z]| [-y, x, z]);
        assert!(
            set.contains(&canonical(turned)),
            "{triangle:?} turned is no triangle"
        );
    }
}

/// The triangles of a binary STL file, three vertices each: an 80-byte header, a little-endian
/// u32 count n, and 50 bytes per triangle, of which the facet normal's three f32 come first
/// (docs/theory/geometry.md#stl-import).
fn binary_stl(bytes: &[u8]) -> Vec<[[f32; 3]; 3]> {
    assert!(bytes.len() >= 84, "a binary STL file has 84 bytes or more");
    let count = u32::from_le_bytes(bytes[80..84].try_into().expect("4 bytes")) as usize;
    assert_eq!(
        bytes.len(),
        84 + 50 * count,
        "a binary STL file has 84 + 50n bytes"
    );
    bytes[84..]
        .as_chunks::<50>()
        .0
        .iter()
        .map(|record| {
            let value = |i: usize| {
                f32::from_le_bytes(record[4 * i..4 * i + 4].try_into().expect("4 bytes"))
            };
            [0, 1, 2].map(|v| [0, 1, 2].map(|c| value(3 + 3 * v + c)))
        })
        .collect()
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn norm(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

// ------------------------------------------------------------------------------------------
// Criteria 2 and 3: the runs and their checks

#[test]
fn the_coarse_dome_runs_and_passes_every_plausibility_check() {
    let run = coarse_dome_run();
    // A warning, such as a strain past the hardening table's end, which the full dome reaches
    // at its pole, fails no check; it is shown with the values.
    for diagnostic in &run.diagnostics {
        println!("{diagnostic}");
    }
    println!("The coarse dome:\n{}", run.checks);
    run.checks.assert_plausible();
}

#[test]
#[ignore = "FS-290"]
fn the_coarse_domes_energy_checks_count_the_rows_from_the_first_ramp_on() {
    let CoarseDomeRun {
        checks, history, ..
    } = coarse_dome_run();
    // Each row's time is compared with tr here, independently of `largest_after`.
    let from_the_ramp_on = |value: &dyn Fn(usize) -> f64| {
        largest(
            (0..history.time.len())
                .filter(|&row| history.time[row] >= RAMP_TIME)
                .map(value),
        )
    };
    // ADR-0013's table: the coarse dome's row at t = 0.5612 ms, before the first ramp ends,
    // holds a balance error of 0.901 %, and its rows from tr on stay below 0.005 %. A balance
    // check over every row takes that row's 0.901 %, and the assertion below fails.
    let every_row = largest(history.balance_error.iter().copied());
    let balance = from_the_ramp_on(&|row| history.balance_error[row]);
    println!("the balance error: {every_row} over every row, {balance} from tr on");
    assert_eq!(checks.balance_error, balance);
    // The coarse dome's Ehg is not negative, so the magnitude changes nothing here; the value
    // is still the largest of the rows from tr on.
    let hourglass = from_the_ramp_on(&|row| history.hourglass[row].abs() / history.internal[row]);
    assert_eq!(checks.hourglass_ratio, hourglass);
}

/// The coarse dome's run through formsim-api, made once for the tests that need it: the values
/// of its checks, the history columns that they come from, and the run's diagnostics.
struct CoarseDomeRun {
    checks: Checks,
    history: History,
    /// Each of the run's diagnostics as one text, in the run's order.
    diagnostics: Vec<String>,
}

/// Runs the coarse dome at the first call, and returns that run from then on. The first call
/// panics if the run does not complete, or if its mesh or its thickness is not the coarse
/// dome's; the cell then stays empty, so each test that asks for the run later runs the dome
/// again, and fails the same way.
fn coarse_dome_run() -> &'static CoarseDomeRun {
    static RUN: OnceLock<CoarseDomeRun> = OnceLock::new();
    RUN.get_or_init(|| {
        // A copy, so that the run's folder does not go into the repository.
        let folder = common::project_folder("m1-dome-coarse");
        for file in ["formsim-project.json", "tools/punch.stl"] {
            fs::copy(coarse_dome().join(file), folder.join(file)).expect("the coarse dome copies");
        }
        let project = Project::open(&folder).expect("the coarse dome opens");
        let run = project
            .run(&RunOptions::default(), |_| Control::Continue)
            .unwrap_or_else(|errors| panic!("the coarse dome starts: {errors:?}"));
        assert_eq!(run.outcome(), Outcome::Completed, "{:?}", run.diagnostics());
        let results = Results::open(run.forming_results()).expect("the results open");
        let mesh = results.mesh().expect("the results hold the mesh");
        assert_eq!((mesh.nodes.len(), mesh.elements.len()), COARSE_MESH);
        assert_eq!(mesh.integration_points, INTEGRATION_POINTS);
        assert!(
            mesh.initial_thickness
                .iter()
                .all(|&t| f64::from(t) == THICKNESS)
        );
        CoarseDomeRun {
            checks: Checks::of(&results),
            history: History::of(&results),
            diagnostics: run.diagnostics().iter().map(ToString::to_string).collect(),
        }
    })
}

#[test]
fn the_full_domes_results_pass_every_plausibility_check() {
    let Some(file) = std::env::var_os(FULL_DOME_RESULTS) else {
        println!(
            "{FULL_DOME_RESULTS} is not set, so no full dome's results are checked: \
             docs/validation/m1-demo.md says how to run the full dome and check it"
        );
        return;
    };
    // A relative path is taken from the repository's root, where m1-demo.md runs formsim.
    let path = repository().join(file);
    let name = path.display();
    let results = Results::open(&path).unwrap_or_else(|error| panic!("{name} opens: {error}"));
    let mesh = results.mesh().expect("the results hold the mesh");
    assert_eq!(
        (mesh.nodes.len(), mesh.elements.len()),
        FULL_MESH,
        "{name} holds another blank than the full dome's"
    );
    let checks = Checks::of(&results);
    println!("The full dome, {name}:\n{checks}");
    checks.assert_plausible();
}

/// The values of FS-110's plausibility checks of one run, from its results file.
#[derive(Debug)]
struct Checks {
    /// Whether the run that wrote the file closed it.
    closed: bool,
    /// The number of states.
    states: usize,
    /// The time of the last state, in s.
    last_time: f64,
    /// The number of history rows.
    rows: usize,
    /// The largest balance error of every history row.
    balance_error: f64,
    /// The largest ratio Ekin/Eint of the history rows after the first ramp, t ≥ tr.
    kinetic_ratio: f64,
    /// The largest ratio Ehg/Eint of the history rows after the first ramp.
    hourglass_ratio: f64,
    /// The largest nodal thinning in the last state, in %.
    thinning: f64,
    /// The distance of the node with the largest thinning from the punch's axis, the Z axis,
    /// in the last state, in mm.
    thinning_radius: f64,
    /// The largest difference in nodal thinning in the last state between two nodes that a
    /// quarter turn about the Z axis maps onto each other, in %.
    symmetry: f64,
    /// Σ A·t over the elements in the first state and in the last, in mm³.
    volume: [f64; 2],
    /// The punch's stroke, in mm, and the +Z component of the force the punch exerts on the
    /// blank, in N, at the first history row at or past half the stroke.
    half_stroke: [f64; 2],
    /// The same at the last history row.
    end_of_stroke: [f64; 2],
}

impl Checks {
    /// The checks' values of `results`, the results of a dome.
    fn of(results: &Results) -> Self {
        let n = results.n_states();
        assert!(n >= 2, "the results hold {n} states");
        let first = results.state(0).expect("the first state reads");
        let last = results.state(n - 1).expect("the last state reads");
        let history = History::of(results);
        let rows = history.time.len();
        assert!(rows > 0, "the results hold no history rows");

        let thinning = nodal_thinning_percent(&last);
        let largest_thinning = largest(thinning.iter().map(|&t| f64::from(t)));
        // The first node with the largest thinning; none if it is NaN, which fails below.
        let radius = thinning
            .iter()
            .position(|&t| f64::from(t) == largest_thinning)
            .map_or(f64::NAN, |node| {
                let [x, y, _] = last.nodes[node].map(f64::from);
                x.hypot(y)
            });
        let partners = quarter_turn_partners(last.mesh.nodes)
            .unwrap_or_else(|error| panic!("the blank's mesh is not four-fold symmetric: {error}"));
        let half = first_row_at_or_past(&history.stroke, STROKE / 2.0)
            .expect("the punch reaches half its stroke");
        let end = rows - 1;
        let [balance_error, kinetic_ratio, hourglass_ratio] = energy_checks(&history);
        Self {
            closed: *results.end() == FileEnd::Closed,
            states: n,
            last_time: last.time,
            rows,
            balance_error,
            kinetic_ratio,
            hourglass_ratio,
            thinning: largest_thinning,
            thinning_radius: radius,
            symmetry: largest_difference(&thinning, &partners),
            volume: [
                volume(first.nodes, first.mesh.elements, first.thickness),
                volume(last.nodes, last.mesh.elements, last.thickness),
            ],
            half_stroke: [history.stroke[half], history.punch_force[half]],
            end_of_stroke: [history.stroke[end], history.punch_force[end]],
        }
    }

    /// The checks that fail, each in a few words; none for a plausible run. A NaN fails every
    /// check it enters. The run completes only if its last history row, where the force at the
    /// end is read, lies at the end of the stroke S, which the end time T = S/V + tr alone does
    /// not pin.
    fn failures(&self) -> Vec<&'static str> {
        let [start, end] = self.volume;
        let [_, half_force] = self.half_stroke;
        let [stroke, end_force] = self.end_of_stroke;
        [
            (
                self.closed
                    && self.states == 1 + OUTPUT_STATES
                    && self.last_time >= END_TIME
                    && (stroke - STROKE).abs() <= STROKE_TOLERANCE,
                "the run did not complete",
            ),
            (self.balance_error <= 0.01, "a balance error above 1 %"),
            (
                self.kinetic_ratio <= 0.1,
                "a kinetic energy above 10 % of the internal energy after the first ramp",
            ),
            (
                self.hourglass_ratio <= 0.1,
                "an hourglass energy above 10 % of the internal energy after the first ramp",
            ),
            (self.thinning > 0.0, "no thinning"),
            (
                self.thinning_radius <= 10.0,
                "the largest thinning farther than 10 mm from the pole",
            ),
            (
                self.symmetry <= 0.01 * self.thinning,
                "thinning that differs a quarter turn away by more than 1 % of the largest",
            ),
            (
                (end - start).abs() <= 0.01 * start,
                "a volume Σ A·t that changed by more than 1 %",
            ),
            (half_force > 0.0, "no upward punch force at half the stroke"),
            (
                end_force > half_force,
                "a punch force at the end no larger than at half the stroke",
            ),
        ]
        .into_iter()
        .filter_map(|(passes, failure)| (!passes).then_some(failure))
        .collect()
    }

    /// Panics with every failed check and every value, unless all checks pass.
    fn assert_plausible(&self) {
        let failures = self.failures();
        assert!(failures.is_empty(), "{}\n{self}", failures.join("; "));
    }
}

impl fmt::Display for Checks {
    /// The checks as the rows of a Markdown table, with their limits and values, as the
    /// validation log records them.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [start, end] = self.volume;
        let [half, half_force] = self.half_stroke;
        let [stroke, end_force] = self.end_of_stroke;
        let closed = if self.closed { "closed" } else { "not closed" };
        writeln!(f, "| Check | Limit | Value |")?;
        writeln!(f, "|---|---|---|")?;
        writeln!(
            f,
            "| The run completes | the file closed, {} states, the last at t ≥ T = {END_TIME} s; \
             the last history row at s = S = {STROKE} mm, to {STROKE_TOLERANCE} mm \
             | {closed}, {} states, the last at t = {} s; the last row at s = {stroke:.3} mm |",
            1 + OUTPUT_STATES,
            self.states,
            self.last_time
        )?;
        writeln!(
            f,
            "| Balance error, the largest of the {} history rows | ≤ 1 % | {:.3} % |",
            self.rows,
            100.0 * self.balance_error
        )?;
        writeln!(
            f,
            "| Kinetic energy over internal energy, the largest after the first ramp | ≤ 10 % \
             | {:.3} % |",
            100.0 * self.kinetic_ratio
        )?;
        writeln!(
            f,
            "| Hourglass energy over internal energy, the largest after the first ramp | ≤ 10 % \
             | {:.3} % |",
            100.0 * self.hourglass_ratio
        )?;
        writeln!(
            f,
            "| The largest thinning at the end: its node's distance from the punch's axis \
             | ≤ 10 mm | {:.2} % at {:.2} mm |",
            self.thinning, self.thinning_radius
        )?;
        writeln!(
            f,
            "| Thinning at nodes a quarter turn apart: the largest difference \
             | ≤ 1 % of the largest thinning: {:.4} % | {:.4} % |",
            0.01 * self.thinning,
            self.symmetry
        )?;
        writeln!(
            f,
            "| Σ A·t at the end against the start | within 1 % \
             | {end:.2} mm³ against {start:.2} mm³: {:+.3} % |",
            100.0 * (end - start) / start
        )?;
        writeln!(
            f,
            "| Punch force along +Z at half the stroke, s = {half:.3} mm | > 0 \
             | {half_force:.1} N |"
        )?;
        writeln!(
            f,
            "| Punch force along +Z at the end, s = {stroke:.3} mm | larger than at half the \
             stroke | {end_force:.1} N |"
        )
    }
}

/// The history columns that the checks use, one entry per row, over every history record.
#[derive(Default)]
struct History {
    /// The time, in s.
    time: Vec<f64>,
    /// Ekin, Eint and Ehg, in N·mm.
    kinetic: Vec<f64>,
    internal: Vec<f64>,
    hourglass: Vec<f64>,
    /// The balance error, relative.
    balance_error: Vec<f64>,
    /// The +Z component of the force that the punch exerts on the blank, in N.
    punch_force: Vec<f64>,
    /// The punch's stroke, in mm.
    stroke: Vec<f64>,
}

impl History {
    fn of(results: &Results) -> Self {
        let widen = |values: &[f32]| values.iter().map(|&v| f64::from(v)).collect::<Vec<_>>();
        let mut history = Self::default();
        for chunk in results.history().chunks() {
            assert_eq!(chunk.n_tools, 1, "the dome has one tool, its punch");
            history.time.extend_from_slice(chunk.time);
            history.kinetic.extend(widen(chunk.kinetic_energy));
            history.internal.extend(widen(chunk.internal_energy));
            history.hourglass.extend(widen(chunk.hourglass_energy));
            history.balance_error.extend(widen(chunk.balance_error));
            history
                .punch_force
                .extend(chunk.tool_forces.iter().map(|force| f64::from(force[2])));
            history.stroke.extend(widen(chunk.tool_strokes));
        }
        history
    }
}

/// The values of the three energy checks of `history`, in the order of [`Checks`]: the
/// balance error, Ekin/Eint and Ehg/Eint. FS-110's wiring: the balance error the largest of
/// every row, and both ratios the largest from the end of the first ramp on, t ≥ tr.
fn energy_checks(history: &History) -> [f64; 3] {
    [
        largest(history.balance_error.iter().copied()),
        largest_ratio_after(
            &history.time,
            &history.kinetic,
            &history.internal,
            RAMP_TIME,
        ),
        largest_ratio_after(
            &history.time,
            &history.hourglass,
            &history.internal,
            RAMP_TIME,
        ),
    ]
}

/// The largest of `values`; NaN if one of them is NaN or there are none, so that a check of
/// it fails.
fn largest(values: impl IntoIterator<Item = f64>) -> f64 {
    let mut values = values.into_iter();
    let Some(first) = values.next() else {
        return f64::NAN;
    };
    // Not f64::max, which drops a NaN.
    values.fold(first, |largest, value| {
        if largest.is_nan() || value.is_nan() {
            f64::NAN
        } else {
            largest.max(value)
        }
    })
}

/// The largest ratio `numerators[r] / denominators[r]` of the rows r whose time is `from` or
/// later; NaN if one is NaN, if a denominator is not positive, or if there are none.
///
/// A check numerator ≤ c·denominator, c > 0, with a numerator ≥ 0 such as Ekin or Ehg, fails
/// for a negative denominator, though the ratio is then below c; and a run without internal
/// energy after the first ramp has formed nothing. So such a row makes the ratio NaN, which
/// fails the check.
fn largest_ratio_after(times: &[f64], numerators: &[f64], denominators: &[f64], from: f64) -> f64 {
    largest(
        times
            .iter()
            .zip(numerators.iter().zip(denominators))
            .filter(|(time, _)| **time >= from)
            .map(|(_, (&numerator, &denominator))| {
                if denominator > 0.0 {
                    numerator / denominator
                } else {
                    f64::NAN
                }
            }),
    )
}

/// The largest of `values[r]` over the rows r whose time `times[r]` is `from` or later; NaN if
/// one of them is NaN or there are none, as for [`largest`].
///
/// The balance check takes it from the end of the first ramp on, t ≥ tr (FS-290; ADR-0013).
/// At a contact onset the central-difference scheme misses Σa Δt²|fa|²/(8 ma), with fa the net
/// force on node a and ma its mass: 2.5 % of the penalty energy, while the penalty springs hold
/// most of the run's energy. The coarse dome's row at t = 0.5612 ms, before tr, holds 0.901 %,
/// and its rows from tr on stay below 0.005 %.
fn largest_after(times: &[f64], values: &[f64], from: f64) -> f64 {
    let _ = (times, values);
    todo!("FS-290: the largest value of the rows from t = {from} s on")
}

/// The largest ratio |numerators[r]| / denominators[r] of the rows r whose time is `from` or
/// later: [`largest_ratio_after`] of the numerators' magnitudes, so NaN if one is NaN, if a
/// denominator is not positive, or if there are none. Only the numerator's sign is dropped: a
/// row with a negative denominator still fails.
///
/// The hourglass check takes it (FS-290; ADR-0013). M1's hourglass resultants are elastic
/// (docs/theory/shell.md, "Hourglass control"), so a correct Ehg is not negative while the
/// hourglass stiffness stays constant. Thinning lowers that stiffness between loading and
/// unloading, which can leave a small negative Ehg without any fault. A negative Ehg beyond
/// 10 % of Eint, as a sign error can give, fails the check |Ehg| ≤ 0.1·Eint, which
/// Ehg ≤ 0.1·Eint lets pass.
fn largest_magnitude_ratio_after(
    times: &[f64],
    numerators: &[f64],
    denominators: &[f64],
    from: f64,
) -> f64 {
    let _ = (times, numerators, denominators);
    todo!("FS-290: the largest ratio of a magnitude of the rows from t = {from} s on")
}

/// The first row whose stroke is `stroke` or more.
fn first_row_at_or_past(strokes: &[f64], stroke: f64) -> Option<usize> {
    strokes.iter().position(|&s| s >= stroke)
}

/// For each node, the node at the position that a quarter turn about the Z axis,
/// counterclockwise seen from +Z, takes it to: from (x, y, z) to (−y, x, z), within 0.001 mm,
/// far above the rounding of the nodes' f32 coordinates and far below the distance between
/// two nodes. An error names a node that has no such partner.
fn quarter_turn_partners(nodes: &[[f32; 3]]) -> Result<Vec<usize>, String> {
    let points: Vec<[f64; 3]> = nodes.iter().map(|p| p.map(f64::from)).collect();
    points
        .iter()
        .enumerate()
        .map(|(node, &[x, y, z])| {
            let turned = [-y, x, z];
            points
                .iter()
                .position(|&p| norm(sub(p, turned)) <= 1e-3)
                .ok_or_else(|| format!("no node at {turned:?}, node {node} turned"))
        })
        .collect()
}

/// The largest |values[n] − values[partners[n]]| of every node n; NaN if one is NaN.
fn largest_difference(values: &[f32], partners: &[usize]) -> f64 {
    largest(
        partners
            .iter()
            .enumerate()
            .map(|(node, &partner)| (f64::from(values[node]) - f64::from(values[partner])).abs()),
    )
}

/// Σ A·t over the elements, with each element's area A from the nodes' coordinates
/// (formsim-results' `element_areas`) and its thickness t, in mm³.
fn volume(nodes: &[[f32; 3]], elements: &[[u32; 4]], thickness: &[f32]) -> f64 {
    let mut areas = vec![0.0; elements.len()];
    derived::element_areas(nodes, elements, &mut areas);
    areas
        .iter()
        .zip(thickness)
        .map(|(&area, &t)| f64::from(area) * f64::from(t))
        .sum()
}

// ------------------------------------------------------------------------------------------
// The checks' limits and helpers

/// The checks of a plausible run: the coarse dome's values (docs/validation/log.md).
fn plausible() -> Checks {
    Checks {
        closed: true,
        states: 1 + OUTPUT_STATES,
        last_time: 0.011000085403162886,
        rows: 1001,
        balance_error: 0.00901,
        kinetic_ratio: 0.06096,
        hourglass_ratio: 0.01858,
        thinning: 34.87,
        thinning_radius: 3.40,
        symmetry: 0.0284,
        volume: [7834.88, 7846.56],
        half_stroke: [10.0, 10793.2],
        end_of_stroke: [20.0, 26376.3],
    }
}

/// The failures of [`plausible`]'s checks after `change`.
fn failures_with(change: impl FnOnce(&mut Checks)) -> Vec<&'static str> {
    let mut checks = plausible();
    change(&mut checks);
    checks.failures()
}

#[test]
fn each_check_fails_alone_just_past_its_limit() {
    let completes = "the run did not complete";
    let balance = "a balance error above 1 %";
    let kinetic = "a kinetic energy above 10 % of the internal energy after the first ramp";
    let hourglass = "an hourglass energy above 10 % of the internal energy after the first ramp";
    let thinning = "no thinning";
    let pole = "the largest thinning farther than 10 mm from the pole";
    let symmetry = "thinning that differs a quarter turn away by more than 1 % of the largest";
    let volume = "a volume Σ A·t that changed by more than 1 %";
    let half_force = "no upward punch force at half the stroke";
    let end_force = "a punch force at the end no larger than at half the stroke";
    assert_eq!(plausible().failures(), Vec::<&str>::new());

    // The run completes: the file closed, 1 + 20 states, the last at T or later, and the last
    // history row at the end of the stroke, S = 20 mm, not only at T = S/V + tr.
    assert_eq!(failures_with(|c| c.closed = false), [completes]);
    assert_eq!(failures_with(|c| c.states = OUTPUT_STATES), [completes]);
    assert_eq!(failures_with(|c| c.states = 2 + OUTPUT_STATES), [completes]);
    assert_eq!(
        failures_with(|c| c.last_time = END_TIME - 1e-6),
        [completes]
    );
    assert_eq!(
        failures_with(|c| c.end_of_stroke[0] = STROKE - 0.0011),
        [completes]
    );
    assert_eq!(
        failures_with(|c| c.end_of_stroke[0] = STROKE + 0.0011),
        [completes]
    );
    // S = 18 mm with tr = 2 ms has the same T.
    assert_eq!(failures_with(|c| c.end_of_stroke[0] = 18.0), [completes]);

    // The balance error and the two ratios are fractions, so a limit written in % would let
    // these pass.
    assert_eq!(failures_with(|c| c.balance_error = 0.0101), [balance]);
    assert_eq!(failures_with(|c| c.kinetic_ratio = 0.101), [kinetic]);
    assert_eq!(failures_with(|c| c.hourglass_ratio = 0.101), [hourglass]);

    // Thinning and its symmetry are in %, the radius in mm.
    assert_eq!(
        failures_with(|c| {
            c.thinning = 0.0;
            c.symmetry = 0.0;
        }),
        [thinning]
    );
    assert_eq!(failures_with(|c| c.thinning_radius = 10.01), [pole]);
    assert_eq!(
        failures_with(|c| c.symmetry = 0.0101 * c.thinning),
        [symmetry]
    );

    // The volume, either way.
    assert_eq!(
        failures_with(|c| c.volume[1] = 1.0101 * c.volume[0]),
        [volume]
    );
    assert_eq!(
        failures_with(|c| c.volume[1] = 0.9899 * c.volume[0]),
        [volume]
    );

    // The punch force: positive at half the stroke, and larger at the end.
    assert_eq!(failures_with(|c| c.half_stroke[1] = 0.0), [half_force]);
    assert_eq!(
        failures_with(|c| c.end_of_stroke[1] = c.half_stroke[1]),
        [end_force]
    );

    // A NaN fails every check it enters.
    assert_eq!(failures_with(|c| c.last_time = f64::NAN), [completes]);
    assert_eq!(
        failures_with(|c| c.end_of_stroke[0] = f64::NAN),
        [completes]
    );
    assert_eq!(failures_with(|c| c.balance_error = f64::NAN), [balance]);
    assert_eq!(failures_with(|c| c.kinetic_ratio = f64::NAN), [kinetic]);
    assert_eq!(failures_with(|c| c.hourglass_ratio = f64::NAN), [hourglass]);
    assert_eq!(
        failures_with(|c| c.thinning = f64::NAN),
        [thinning, symmetry]
    );
    assert_eq!(failures_with(|c| c.thinning_radius = f64::NAN), [pole]);
    assert_eq!(failures_with(|c| c.symmetry = f64::NAN), [symmetry]);
    assert_eq!(failures_with(|c| c.volume[0] = f64::NAN), [volume]);
    assert_eq!(failures_with(|c| c.volume[1] = f64::NAN), [volume]);
    assert_eq!(
        failures_with(|c| c.half_stroke[1] = f64::NAN),
        [half_force, end_force]
    );
    assert_eq!(
        failures_with(|c| c.end_of_stroke[1] = f64::NAN),
        [end_force]
    );
}

#[test]
fn a_value_at_an_at_most_or_within_limit_passes() {
    let mut checks = plausible();
    checks.last_time = END_TIME;
    checks.balance_error = 0.01;
    checks.kinetic_ratio = 0.1;
    checks.hourglass_ratio = 0.1;
    checks.thinning_radius = 10.0;
    checks.symmetry = 0.01 * checks.thinning;
    // 1 % of 1000 mm³ is 10 mm³, and 1000 ± 10 is exact in f64.
    checks.volume = [1000.0, 1010.0];
    assert_eq!(checks.failures(), Vec::<&str>::new());
    checks.volume = [1000.0, 990.0];
    assert_eq!(checks.failures(), Vec::<&str>::new());
}

#[test]
fn largest_is_nan_if_a_value_is_or_there_is_none() {
    assert_eq!(largest([1.0, 3.0, 2.0]), 3.0);
    // Not the 0 of a fold that starts at 0.
    assert_eq!(largest([-4.0, -1.5]), -1.5);
    assert!(largest([1.0, f64::NAN, 2.0]).is_nan());
    assert!(largest([f64::NAN, 2.0]).is_nan());
    assert!(largest([2.0, f64::NAN]).is_nan());
    assert!(largest([]).is_nan());
}

#[test]
fn the_ratio_counts_only_the_rows_from_the_time_on() {
    let times = [0.0, 0.0005, 0.001, 0.002];
    let kinetic = [0.0, 50.0, 1.0, 3.0];
    let internal = [0.0, 1.0, 10.0, 100.0];
    // The row at 0.5 ms, before the first ramp ends, has a ratio of 50; it does not count.
    assert_eq!(largest_ratio_after(&times, &kinetic, &internal, 0.001), 0.1);
    // No internal energy after the ramp is a failure, not a pass.
    assert!(largest_ratio_after(&times, &[0.0; 4], &[0.0; 4], 0.001).is_nan());
    assert!(largest_ratio_after(&times, &kinetic, &internal, 0.003).is_nan());
    // A negative internal energy after the ramp fails too: Ekin ≤ 0.1·Eint cannot hold for
    // Ekin ≥ 0, though the ratio, −0.03 here, is below 0.1. An hourglass energy counted too
    // large makes Eint = Wint − Ehg negative.
    let negative = [0.0, 1.0, 10.0, -100.0];
    assert!(largest_ratio_after(&times, &kinetic, &negative, 0.001).is_nan());
}

#[test]
#[ignore = "FS-290"]
fn the_balance_check_counts_the_rows_from_the_end_of_the_first_ramp_on() {
    let balance = "a balance error above 1 % after the first ramp";
    let times = [0.0, 0.0005, 0.001, 0.002];
    let after_the_ramp = |values: [f64; 4]| largest_after(&times, &values, RAMP_TIME);

    // A balance error above 1 % before the first ramp ends, as at a contact onset, does not
    // count, and the check passes (ADR-0013).
    let onset = [0.0, 0.02, 0.0001, 0.00005];
    assert_eq!(after_the_ramp(onset), 0.0001);
    assert_eq!(
        failures_with(|c| c.balance_error = after_the_ramp(onset)),
        Vec::<&str>::new()
    );
    // One from tr on fails, and the row at t = tr itself counts.
    let at_tr = [0.0, 0.0, 0.0101, 0.00005];
    assert_eq!(after_the_ramp(at_tr), 0.0101);
    assert_eq!(
        failures_with(|c| c.balance_error = after_the_ramp(at_tr)),
        [balance]
    );
    // The largest of the rows from the time on, not the first or the last.
    assert_eq!(
        largest_after(&times, &[0.0, 0.00002, 0.0003, 0.0001], 0.0005),
        0.0003
    );

    // A NaN from tr on fails, wherever it lies, and also with its sign bit set, which
    // `f64::total_cmp` ranks below every number; one before tr does not count.
    assert!(after_the_ramp([0.0, 0.0, f64::NAN, 0.0001]).is_nan());
    assert!(after_the_ramp([0.0, 0.0, 0.0001, f64::NAN]).is_nan());
    assert!(after_the_ramp([0.0, 0.0, -f64::NAN, 0.0001]).is_nan());
    assert_eq!(after_the_ramp([f64::NAN, f64::NAN, 0.0001, 0.0002]), 0.0002);
    // No row from the time on fails: not the 0 of a fold that starts at 0.
    assert!(largest_after(&times, &onset, 0.003).is_nan());
    assert!(largest_after(&[], &[], RAMP_TIME).is_nan());
}

#[test]
#[ignore = "FS-290"]
fn the_hourglass_check_bounds_the_magnitude_of_the_hourglass_energy() {
    let hourglass = "an hourglass energy whose magnitude is above 10 % of the internal energy \
                     after the first ramp";
    let times = [0.0, 0.0005, 0.001, 0.002];
    let internal = [0.0, 1.0, 10.0, 100.0];
    let ratio = |ehg: [f64; 4]| largest_magnitude_ratio_after(&times, &ehg, &internal, RAMP_TIME);

    // A negative Ehg beyond 10 % of Eint after the first ramp, a sign error, fails (ADR-0013).
    let negative = [0.0, 0.0, -1.01, 2.0];
    assert_eq!(ratio(negative), 1.01 / 10.0);
    assert_eq!(
        failures_with(|c| c.hourglass_ratio = ratio(negative)),
        [hourglass]
    );
    // One of exactly 10 % passes, as a positive one does.
    assert_eq!(ratio([0.0, 0.0, -1.0, 2.0]), 0.1);
    assert_eq!(
        failures_with(|c| c.hourglass_ratio = ratio([0.0, 0.0, -1.0, 2.0])),
        Vec::<&str>::new()
    );
    assert_eq!(ratio([0.0, 0.0, 0.5, 3.0]), 0.05);
    // Before the first ramp ends, a negative Ehg does not count, however large.
    assert_eq!(ratio([0.0, -50.0, 0.2, 3.0]), 0.03);

    // Only Ehg's sign is dropped: a negative Eint after the ramp still fails, though
    // |Ehg/Eint| and |Ehg|/|Eint| are both 0.05 here.
    let negative_internal = [0.0, 1.0, 10.0, -100.0];
    assert!(
        largest_magnitude_ratio_after(&times, &[0.0, 0.0, 0.5, -5.0], &negative_internal, 0.001)
            .is_nan()
    );
    assert!(largest_magnitude_ratio_after(&times, &[0.0; 4], &[0.0; 4], RAMP_TIME).is_nan());
    // So does an Eint of −0.0 after the ramp, for which a guard Eint ≥ 0 would give
    // 0.5/−0.0 = −inf, below the other row's ratio, and the check would pass.
    assert!(
        largest_magnitude_ratio_after(
            &times,
            &[0.0, 0.0, 0.5, 3.0],
            &[0.0, 1.0, -0.0, 100.0],
            RAMP_TIME
        )
        .is_nan()
    );
    // And an Eint of +0.0, for which a guard on the sign bit would give 0.5/0.0 = +inf.
    assert!(
        largest_magnitude_ratio_after(
            &times,
            &[0.0, 0.0, 0.5, 3.0],
            &[0.0, 1.0, 0.0, 100.0],
            RAMP_TIME
        )
        .is_nan()
    );
    // A NaN fails, and so do no rows from the time on.
    assert!(ratio([0.0, 0.0, f64::NAN, 3.0]).is_nan());
    assert!(largest_magnitude_ratio_after(&times, &negative, &internal, 0.003).is_nan());
}

#[test]
#[ignore = "FS-290"]
fn the_energy_checks_of_a_history_count_the_rows_from_the_first_ramp_on() {
    // Before tr, at t = 0.5 ms: a balance error of 2 %, Ekin/Eint = 50 and Ehg = −50, none of
    // which counts. From tr on: balance errors of 0.01 % and 0.005 %, Ekin/Eint of 0.1 and
    // 0.03, and Ehg = −1.01 at Eint = 10, whose magnitude counts: 0.101, not the last row's
    // 0.02, which the ratio without the magnitude would give.
    let history = History {
        time: vec![0.0, 0.0005, 0.001, 0.002],
        kinetic: vec![0.0, 50.0, 1.0, 3.0],
        internal: vec![0.0, 1.0, 10.0, 100.0],
        hourglass: vec![0.0, -50.0, -1.01, 2.0],
        balance_error: vec![0.0, 0.02, 0.0001, 0.00005],
        ..History::default()
    };
    assert_eq!(energy_checks(&history), [0.0001, 0.1, 1.01 / 10.0]);
}

#[test]
#[ignore = "FS-290"]
fn the_table_gives_the_two_changed_checks_in_their_new_rows() {
    // Values near the coarse dome's from tr on, as the scaffold's reference run gave them (#45):
    // a balance error of 4.5942e-5 is 4.5942e-3 %, which {:.3e} prints as 4.594e-3, while
    // {:.3} would print 0.005 and {:e} every digit.
    let mut checks = plausible();
    checks.balance_error = 4.5942e-5;
    checks.hourglass_ratio = 0.01858;
    let table = checks.to_string();
    assert!(
        table
            .contains("| Balance error, the largest after the first ramp | ≤ 1 % | 4.594e-3 % |\n"),
        "{table}"
    );
    assert!(
        table.contains(
            "| Magnitude of the hourglass energy over internal energy, the largest after the \
             first ramp | ≤ 10 % | 1.858 % |\n"
        ),
        "{table}"
    );
}

#[test]
fn half_the_stroke_is_the_first_row_that_reaches_it() {
    assert_eq!(
        first_row_at_or_past(&[0.0, 4.0, 9.99, 10.0, 12.0], 10.0),
        Some(3)
    );
    assert_eq!(first_row_at_or_past(&[0.0, 5.0, 11.0, 20.0], 10.0), Some(2));
    assert_eq!(first_row_at_or_past(&[0.0, 5.0, 9.0], 10.0), None);
}

#[test]
fn quarter_turn_partners_turn_counterclockwise_about_z() {
    let nodes = [
        [0.0, 0.0, 1.0],
        [1.0, 0.0, 1.0],
        [0.0, 1.0, 1.0],
        [-1.0, 0.0, 1.0],
        // Within 0.001 mm of (0, −1, 1).
        [0.0004, -1.0, 1.0],
    ];
    assert_eq!(quarter_turn_partners(&nodes), Ok(vec![0, 2, 3, 4, 1]));
    // (0, 1) turns to (−1, 0), which is missing.
    let error = quarter_turn_partners(&[[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]])
        .expect_err("a node without a partner");
    assert!(error.contains("node 1"), "{error}");
}

#[test]
fn the_largest_difference_compares_each_node_with_its_partner() {
    let partners = [0, 2, 3, 4, 1];
    assert_eq!(
        largest_difference(&[5.0, 2.0, 2.0, 2.0, 2.0], &partners),
        0.0
    );
    assert_eq!(
        largest_difference(&[5.0, 2.0, 2.5, 2.0, 2.0], &partners),
        0.5
    );
    assert!(largest_difference(&[5.0, 2.0, f32::NAN, 2.0, 2.0], &partners).is_nan());
}

#[test]
fn the_volume_sums_each_elements_area_times_its_own_thickness() {
    // Two flat elements: 2 × 1 mm with t = 1 mm and 1 × 1 mm with t = 3 mm.
    let nodes = [
        [0.0, 0.0, 0.0],
        [2.0, 0.0, 0.0],
        [2.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
        [3.0, 0.0, 0.0],
        [3.0, 1.0, 0.0],
    ];
    let elements = [[0, 1, 2, 3], [1, 4, 5, 2]];
    assert_eq!(volume(&nodes, &elements, &[1.0, 3.0]), 2.0 + 3.0);
}
