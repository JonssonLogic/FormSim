# Changelog

User-visible changes to FormSim. Each pull request with a user-visible change adds a line under
"Unreleased", with its task ID. A release moves those lines under its version and date.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions
follow [Semantic Versioning](https://semver.org/).

## Unreleased

### Added

- `formsim --version` prints the version (FS-009).
- `formsim run <PROJECT> [--threads N] [--quiet]` runs a project headless: progress on stderr, the results and `log.txt` in a new `runs/<timestamp>/` folder, which stdout names, and every refusal or failure with its cause and fix; exit status 0 for a run that completed, 1 for a failed run, 2 for a refused project, a usage error, or a `log.txt` that cannot be created in the new run folder (FS-108).
- The engine facade, `formsim-api` v0: open a project folder and validate it, with every problem given as a diagnostic with a message ID, its cause, its fix and its place, in document order; preview the blank's mesh with its quality report and time-step estimate; run the forming operation into `runs/<timestamp>/forming.fsres` in a thread pool of its own, the same file for any number of threads, with progress and cancel, keeping the states written before a failure; and open results with the nodal thinning in %. Every user-facing string is in one string table (FS-111).
- Explicit forming: the time loop with a variable time step, rigid tools that stand still or follow a stroke with smooth ramps, penalty contact, clamped nodes, the energies and their balance, failure checks that name the step and the node or element, results written as the run goes, and a progress report that can cancel the run (FS-106).
- Contact against rigid tools: a penalty force on each blank node from the tools' triangle meshes, with the open-boundary and crossing rules of the contact theory, and a check at t = 0 that lists the nodes that start inside a tool (FS-112).
- STL tools: binary and ASCII STL files are read in the unit the user states (mm, m or inch), welded into a triangle mesh with its contact normals, and searched for the closest point through a bounding-volume hierarchy (FS-107).
- Project files, `formsim-project.json` version 0: reading, writing and validation, where every error names its place (a JSON path, the `format` or `version` field, or a line and a column), its cause and its fix (FS-101).
- Blank meshes: all-quad meshes of a rectangle and a circle at a target element size, with a quality report (corner angles, Jacobian ratio, aspect ratio, size relative to h, warpage and the invalid elements) for every blank (FS-103).
- Results files (`.fsres`, container version 0): written record by record while a run goes on, read without copying through a memory map, and readable up to the last complete record after a crash; the format is specified byte by byte in `docs/formats/results.md` (FS-102).
- Renderer v0 (`formsim-render`): a quad shell mesh with a fringe through a five-stop colormap, element edges and grey rigid tools, seen from an orbit camera, drawn into a caller's texture or offscreen into an image; a scene or an image too large for the device is an error, not a panic (FS-109).
- Results viewer, `formsim-app [results file]` (app v0): opens a results file on a background thread and shows the formed blank with the thinning fringe in %, the tools, a colour bar, a state slider and an animation, with an orbit, pan and zoom camera; a missing, foreign or damaged file, a cut run and states that are not finite are dialogs with a message ID, cause and fix (FS-113).
- The M1 dome stretch, `benchmarks/dome/`: a clamped BH250 blank stretched 20 mm by a hemispherical punch, with a coarse copy that the test suite runs, the script that writes the punch, plausibility checks, the owner's demo script `docs/validation/m1-demo.md` and the first entry of the validation log, `docs/validation/log.md` (FS-110).
