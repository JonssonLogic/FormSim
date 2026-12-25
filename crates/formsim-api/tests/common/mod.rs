//! What the facade's tests share: temporary project folders, STL files of boxes, and the
//! project files of FS-111's fixture.

#![allow(dead_code)]

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

/// The fixture: a 10 × 10 mm blank of 1 mm steel, meshed at h = 2.5 mm (4 × 4 elements),
/// clamped at its edge; a box punch 0.1 mm above it (an ASCII STL file in mm) that presses
/// 0.5 mm down, and a box die 1.5 mm below it that it never reaches (a binary STL file in
/// m). The punch's motion ends at T = 0.5/2000 + 0.0001 = 3.5e-4 s.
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

/// The fixture's end time, the end of the punch's motion: S/V + tr, in s.
pub const FIXTURE_END_TIME: f64 = 0.5 / 2000.0 + 0.0001;

/// The folder of this process's temporary files under the target folder, made at the first
/// call. Its name holds the process ID and the time of the first call: Windows reuses
/// process IDs soon. Folders older than a day are removed.
pub fn temp_dir() -> PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("formsim-api");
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

/// A new, empty project folder `name` in the temporary folder.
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

/// A project folder `name` with the fixture.
pub fn fixture(name: &str) -> PathBuf {
    fixture_with(name, |json| json)
}
