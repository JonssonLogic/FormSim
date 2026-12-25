//! What the command line's tests share: the `formsim` binary, temporary project folders, STL
//! files of boxes, the project file of FS-111's fixture, and ways to read what `formsim` wrote.

#![allow(dead_code)]

use std::ffi::OsStr;
use std::fmt::Write as _;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{self, Command, Output, Stdio};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use formsim_api::{Control, Outcome, Project, RunOptions, Summary};

/// The fixture of formsim-api's tests (FS-111): a 10 × 10 mm blank of 1 mm steel, meshed at
/// h = 2.5 mm (4 × 4 = 16 elements, 5 × 5 = 25 nodes), clamped at its edge; a box punch 0.1 mm
/// above it (an ASCII STL file in mm) that presses 0.5 mm down, and a box die 1.5 mm below it
/// that it never reaches (a binary STL file in m). The punch's motion ends at
/// T = 0.5/2000 + 0.0001 = 3.5e-4 s; the run writes 20 states after the initial one.
pub const FIXTURE: &str = r#"{
  "format": "formsim-project",
  "version": 0,
  "blank": {
    "shape": { "type": "rectangle", "corner": [-5.0, -5.0], "width": 10.0, "height": 10.0 },
    "z": 0.0,
    "thickness": 1.0,
    "element_size": 2.5
  },
  "material": {
    "density": 7.85e-9,
    "youngs_modulus": 207000.0,
    "poissons_ratio": 0.3,
    "yield_function": { "type": "von_mises" },
    "hardening": { "type": "table", "points": [[0.0, 300.0], [0.1, 400.0], [1.0, 600.0]] }
  },
  "tools": [
    {
      "name": "Punch",
      "role": "punch",
      "geometry": { "type": "stl", "file": "tools/punch.stl", "unit": "mm" },
      "flip_normals": false,
      "motion": {
        "type": "prescribed",
        "axis": [0.0, 0.0, -1.0],
        "stroke": 0.5,
        "speed": 2000.0,
        "ramp_time": 0.0001
      }
    },
    {
      "name": "Die",
      "role": "die",
      "geometry": { "type": "stl", "file": "tools/die.stl", "unit": "m" },
      "flip_normals": false,
      "motion": { "type": "fixed" }
    }
  ],
  "boundary": { "clamp": "all" },
  "forming": {
    "end_time": "end_of_last_motion",
    "time_step_factor": 0.9,
    "thickness_integration_points": 5,
    "hourglass": { "membrane": 0.05, "bending": 0.05, "transverse": 0.05 },
    "output_states": 20
  }
}"#;

/// The fixture's elements and nodes.
pub const FIXTURE_ELEMENTS: usize = 16;
pub const FIXTURE_NODES: usize = 25;

/// The fixture's states: the initial one and its 20 output states.
pub const FIXTURE_STATES: usize = 21;

/// Runs the built `formsim` with `args`.
#[track_caller]
pub fn formsim<S: AsRef<OsStr>>(args: &[S]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_formsim"))
        .args(args)
        .output()
        .expect("the formsim binary starts")
}

/// Runs the built `formsim` with `args`, with stdout and stderr both written to one file, the
/// output file `name` in the temporary folder, so that the order of their lines shows.
/// Returns the exit code and the file's text.
#[track_caller]
pub fn formsim_interleaved<S: AsRef<OsStr>>(name: &str, args: &[S]) -> (Option<i32>, String) {
    let path = temp_dir().join(format!("{name}.out"));
    let file = File::create(&path).expect("the output file can be created");
    let stdout = file
        .try_clone()
        .expect("the output file's handle can be cloned");
    let status = Command::new(env!("CARGO_BIN_EXE_formsim"))
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::from(stdout))
        .stderr(Stdio::from(file))
        .status()
        .expect("the formsim binary starts");
    let output = fs::read(&path).expect("the output file reads");
    (status.code(), text(&output))
}

/// stdout or stderr as text.
#[track_caller]
pub fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).expect("formsim writes UTF-8")
}

/// `value` as the command line writes a run's figures (formsim-cli's `output::short`): rounded
/// to 4 significant digits, then in Rust's shortest form of that f64.
#[track_caller]
pub fn short(value: f64) -> String {
    let rounded: f64 = format!("{value:.3e}")
        .parse()
        .expect("a number in exponent form parses");
    format!("{rounded:?}")
}

/// The figures of the facade's own run of the project file `file` with `threads` threads,
/// which must complete. Its figures are those of any run of the same project (R-EXP-02).
#[track_caller]
pub fn facade_summary(file: &Path, threads: usize) -> Summary {
    let project = Project::open(file).expect("the project opens");
    let run = project
        .run(&RunOptions::with_threads(threads), |_| Control::Continue)
        .expect("the project runs");
    assert_eq!(run.outcome(), Outcome::Completed, "{run:?}");
    run.summary().expect("a completed run has figures").clone()
}

/// The run folder that `formsim run` printed: stdout must hold its path, a newline, and
/// nothing else.
#[track_caller]
pub fn printed_folder(output: &Output) -> PathBuf {
    let stdout = text(&output.stdout);
    let path = stdout
        .strip_suffix('\n')
        .unwrap_or_else(|| panic!("stdout ends with a newline: {stdout:?}"));
    assert!(
        !path.is_empty() && !path.contains('\n'),
        "stdout holds one line, the run folder: {stdout:?}"
    );
    PathBuf::from(path)
}

/// Whether `name` is a run folder's name: the UTC time in ISO 8601's basic format, such as
/// `20261225T101530Z`, perhaps with `-2`, `-3` and so on after it (formsim-api's
/// `Project::prepare_run`).
pub fn is_timestamp(name: &str) -> bool {
    let (stamp, count) = match name.split_once('-') {
        Some((stamp, count)) => (stamp, Some(count)),
        None => (name, None),
    };
    let bytes = stamp.as_bytes();
    let digits = |range: std::ops::Range<usize>| bytes[range].iter().all(u8::is_ascii_digit);
    bytes.len() == 16
        && digits(0..8)
        && bytes[8] == b'T'
        && digits(9..15)
        && bytes[15] == b'Z'
        && count.is_none_or(|count| !count.is_empty() && count.bytes().all(|b| b.is_ascii_digit()))
}

/// The names in `folder`, sorted.
pub fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .unwrap_or_else(|error| panic!("{} reads: {error}", folder.display()))
        .map(|entry| {
            entry
                .expect("an entry reads")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

/// The values of the placeholders of the string-table text `template` in `line`, in their
/// order, if `line` is `template` with values in place of its placeholders. Each value runs up
/// to the first place where the text after its placeholder follows.
pub fn template_values(template: &str, line: &str) -> Option<Vec<String>> {
    let mut values = Vec::new();
    let (mut template, mut line) = (template, line);
    loop {
        let Some(open) = template.find('{') else {
            return (template == line).then_some(values);
        };
        line = line.strip_prefix(&template[..open])?;
        let close = open + template[open..].find('}')?;
        template = &template[close + 1..];
        let next = &template[..template.find('{').unwrap_or(template.len())];
        let end = if next.is_empty() {
            line.len()
        } else {
            line.find(next)?
        };
        values.push(line[..end].to_owned());
        line = &line[end..];
    }
}

/// The text of the entry `id` of formsim-api's section of the string table.
#[track_caller]
pub fn api_text(id: &str) -> &'static str {
    formsim_api::strings::api::ENTRIES
        .iter()
        .find(|entry| entry.id == id)
        .unwrap_or_else(|| panic!("the string table has {id}"))
        .text
}

/// The messages of the log's lines: each line is the UTC time, the level and the message.
#[track_caller]
pub fn log_messages(log: &str) -> Vec<(String, String)> {
    log.lines()
        .map(|line| {
            let mut parts = line.splitn(2, ' ');
            let _time = parts.next();
            let rest = parts.next().unwrap_or_default().trim_start();
            let (level, message) = rest
                .split_once(' ')
                .unwrap_or_else(|| panic!("a log line has a level and a message: {line:?}"));
            (level.to_owned(), message.to_owned())
        })
        .collect()
}

/// `text` with each control character written as `char::escape_default` writes it, as the
/// command line shows text from a project.
pub fn escaped(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_control() {
                c.escape_default().to_string()
            } else {
                c.to_string()
            }
        })
        .collect()
}

/// `text` with every run of whitespace made one space, so that a check does not depend on
/// where clap wraps a line.
pub fn words(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The folder of this process's temporary files under the target folder, made at the first
/// call. Its name holds the process ID and the time of the first call: Windows reuses
/// process IDs soon. Folders older than a day are removed.
pub fn temp_dir() -> PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("formsim-cli");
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

/// A new, empty project folder `name` in the temporary folder, with an empty `tools` folder.
pub fn project_folder(name: &str) -> PathBuf {
    let folder = temp_dir().join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(folder.join("tools")).expect("the project folder can be made");
    folder
}

/// Writes `json` as the project file of `folder`, and returns its path.
pub fn write_project(folder: &Path, json: &str) -> PathBuf {
    let file = folder.join("formsim-project.json");
    fs::write(&file, json).expect("the project file can be written");
    file
}

/// The triangles of the box with the centre `centre` and the half-edges `a`, `b` and `c`,
/// which must be a right-handed set (a × b along c), counterclockwise seen from outside:
/// the box's normals point out.
pub fn box_triangles(
    centre: [f64; 3],
    a: [f64; 3],
    b: [f64; 3],
    c: [f64; 3],
) -> Vec<[[f64; 3]; 3]> {
    let neg = |v: [f64; 3]| v.map(|x| -x);
    // Each face: its outward half-edge n and two half-edges u, v along it with u × v along n.
    let faces = [
        (a, b, c),
        (neg(a), c, b),
        (b, c, a),
        (neg(b), a, c),
        (c, a, b),
        (neg(c), b, a),
    ];
    let mut triangles = Vec::new();
    for (n, u, v) in faces {
        let corner = |su: f64, sv: f64| [0, 1, 2].map(|k| centre[k] + n[k] + su * u[k] + sv * v[k]);
        let quad = [
            corner(-1.0, -1.0),
            corner(1.0, -1.0),
            corner(1.0, 1.0),
            corner(-1.0, 1.0),
        ];
        triangles.push([quad[0], quad[1], quad[2]]);
        triangles.push([quad[0], quad[2], quad[3]]);
    }
    triangles
}

/// An axis-aligned box from `low` to `high`.
pub fn aligned_box(low: [f64; 3], high: [f64; 3]) -> Vec<[[f64; 3]; 3]> {
    let centre = [0, 1, 2].map(|k| 0.5 * (low[k] + high[k]));
    let half = [0, 1, 2].map(|k| 0.5 * (high[k] - low[k]));
    box_triangles(
        centre,
        [half[0], 0.0, 0.0],
        [0.0, half[1], 0.0],
        [0.0, 0.0, half[2]],
    )
}

/// The triangles as an ASCII STL file.
pub fn ascii_stl(triangles: &[[[f64; 3]; 3]]) -> Vec<u8> {
    let mut text = String::from("solid box\n");
    for triangle in triangles {
        text.push_str("  facet normal 0 0 0\n    outer loop\n");
        for [x, y, z] in triangle {
            let _ = writeln!(text, "      vertex {x:?} {y:?} {z:?}");
        }
        text.push_str("    endloop\n  endfacet\n");
    }
    text.push_str("endsolid box\n");
    text.into_bytes()
}

/// The triangles as a binary STL file: an 80-byte header, the count, and per triangle the
/// normal (left 0), the corners as f32 and a 2-byte attribute.
pub fn binary_stl(triangles: &[[[f64; 3]; 3]]) -> Vec<u8> {
    let mut bytes = vec![0_u8; 80];
    bytes.extend_from_slice(&(triangles.len() as u32).to_le_bytes());
    for triangle in triangles {
        bytes.extend_from_slice(&[0_u8; 12]);
        for corner in triangle {
            for x in corner {
                bytes.extend_from_slice(&(*x as f32).to_le_bytes());
            }
        }
        bytes.extend_from_slice(&[0_u8; 2]);
    }
    bytes
}

/// The fixture's punch, in mm: 4 × 4 mm over the blank's centre, its bottom 0.1 mm above the
/// blank's top.
pub fn punch_stl() -> Vec<u8> {
    ascii_stl(&aligned_box([-2.0, -2.0, 0.6], [2.0, 2.0, 2.6]))
}

/// The fixture's die, in m: 6 × 6 mm under the blank's centre, its top 2 mm below the
/// blank's mid-surface.
pub fn die_stl() -> Vec<u8> {
    binary_stl(&aligned_box(
        [-0.003, -0.003, -0.0026],
        [0.003, 0.003, -0.002],
    ))
}

/// A project folder `name` with the fixture's project file, after `edit`, and its STL files;
/// returns the project file.
pub fn fixture_with(name: &str, edit: impl FnOnce(String) -> String) -> PathBuf {
    let folder = project_folder(name);
    fs::write(folder.join("tools/punch.stl"), punch_stl()).expect("the punch is written");
    fs::write(folder.join("tools/die.stl"), die_stl()).expect("the die is written");
    write_project(&folder, &edit(FIXTURE.to_owned()))
}

/// A project folder `name` with the fixture; returns the project file.
pub fn fixture(name: &str) -> PathBuf {
    fixture_with(name, |json| json)
}

/// `json` with `from` replaced by `to`, which must occur in it exactly once.
#[track_caller]
pub fn replace_once(json: &str, from: &str, to: &str) -> String {
    assert_eq!(json.matches(from).count(), 1, "{from:?} occurs once");
    json.replacen(from, to, 1)
}
