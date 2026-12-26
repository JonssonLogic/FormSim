# The M1 dome stretch

M1's milestone demo (FS-110): a circular blank, clamped at its rim, stretched by a
hemispherical punch. It runs end to end, from the project file through the mesh and the
explicit forming run to the results, and the viewer shows it. It is the walking skeleton that
M2 builds on, so it checks that the parts fit, not that the numbers match an experiment: M1 has
no friction, no anisotropy and the M1 hourglass control.

- The owner's demo script, with the commands and the checks' values, is
  [docs/validation/m1-demo.md](../../docs/validation/m1-demo.md).
- The validation log, [docs/validation/log.md](../../docs/validation/log.md), records the runs.
- The test suite runs the coarse dome and checks the punch: `crates/formsim-api/tests/m1_dome.rs`.

## The folder

| Path | Content |
|---|---|
| `formsim-project.json` | The full dome: element size 2 mm |
| `tools/punch.stl` | The punch: a binary STL file in mm |
| `punch.rs` | The script that writes the punch |
| `coarse/` | The coarse dome: the same project with an element size of 5 mm, and the same punch, small enough for the test suite |
| `.gitignore` | Keeps the run folders, `runs/` in each project folder, out of git |

## The setup

| | The dome |
|---|---|
| Blank | A circle of radius 50 mm about the origin, in the plane z = 0, thickness t0 = 1.0 mm. Element size 2 mm: 2688 elements and 2753 nodes ([mesh.md](../../docs/theory/mesh.md#reference-values)). The coarse dome: 5 mm, 429 elements and 456 nodes. |
| Boundary | The rim's nodes clamped in all six degrees of freedom (`"clamp": "all"`) |
| Material | BH250: ρ = 7.85e-9 t/mm³, E = 207 000 MPa, ν = 0.28, von Mises, with its hardening table: 251 points from ε̄p = 0 (286.57 MPa) to 0.5 (545.21 MPa), the values of `crates/formsim-material/tests/data/bh250.csv`. Past ε̄p = 0.5, M1 continues the last segment linearly and the run warns once ([material.md](../../docs/theory/material.md#hardening)). |
| Punch | A hemisphere of radius 25 mm about the Z axis, open at its rim, its apex at z = −0.6 mm: 0.1 mm below the blank's lower surface, so it starts with a gap ([explicit.md](../../docs/theory/explicit.md#contact-in-m1)). Its normals point outward, toward the blank (`"flip_normals": false`). |
| Motion | Prescribed along +Z: stroke 20 mm, speed 2000 mm/s, ramp time 1 ms. It ends at T = S/V + tr = 11 ms ([explicit.md](../../docs/theory/explicit.md#tool-motion)), which is the run's end time (`"end_of_last_motion"`). |
| Forming | Frictionless (M1); time-step factor 0.9; 7 integration points through the thickness; hourglass coefficients 0.05; 20 output states after the initial one |

The setup is a proposal that the owner confirms in the demo.

## The punch

`punch.rs` writes `tools/punch.stl` with nothing but Rust's standard library. The surface is
the upper half of an octahedron, its four faces about the Z axis each divided into 60² = 3600
triangles by 60 divisions of its edges, with every vertex projected onto the sphere: 14 400
triangles, whose largest chordal error is 0.0069 mm, below the limit of 0.01 mm. The
coordinates come from +, −, ×, ÷ and √ of whole numbers and the apex's height, which IEEE 754
rounds the same way on every system, so the file is the same everywhere. The other three faces
are the first one turned by quarter turns, which only swap two coordinates and change a sign,
so the punch is four-fold symmetric bit for bit.

To rebuild the punch of both projects, from the repository's root:

```text
rustc --edition 2024 -O --out-dir target benchmarks/dome/punch.rs
target/punch benchmarks/dome/tools/punch.stl benchmarks/dome/coarse/tools/punch.stl
```

The tests check that both committed files are the script's output
(`the_committed_punch_files_are_the_scripts_output`) and that the punch is the hemisphere above:
its radius, its apex, its open rim, its outward normals, its chordal error and its symmetry
(`the_punch_is_the_hemisphere_of_the_task`).

## Running it

From the repository's root, `formsim run` runs a project folder and prints its run folder:

```text
cargo run --release -p formsim-cli -- run benchmarks/dome
```

The results, `forming.fsres`, and the log, `log.txt`, go into that run folder,
`benchmarks/dome/runs/<timestamp>/`. [m1-demo.md](../../docs/validation/m1-demo.md) gives the
rest: the checks of the full dome and the viewer.
