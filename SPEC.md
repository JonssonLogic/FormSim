# FormSim specification, version 1

What version 1 of FormSim must do. Each requirement has an ID, the check that will show it is
met, and the tasks that build it. [ARCHITECTURE.md](ARCHITECTURE.md) says how FormSim is
built, and the ADRs in [docs/decisions/](docs/decisions/) record why. The scope itself is
[ADR-0001](docs/decisions/0001-scope-of-version-1.md).

**How requirements link to tests and tasks**

- A test that checks a requirement names it in its doc comment, for example
  `/// Verifies R-MAT-02.` Then `git grep R-MAT-02` finds its tests, tasks and documents.
- A task's description names the requirements it implements.
- The Tasks column below uses the plan's task IDs. Tasks of later milestones are written
  just before their milestone starts, so some IDs are not on the board yet. "–" means no task
  is planned yet.
- The Tasks column lists the tasks that implement or verify a requirement. Theory tasks
  (FS-200, FS-210, FS-220, FS-230 and FS-240 in M2) name the requirements their chapters
  serve but are not listed; `git grep` finds them.
- Changing a requirement changes the scope: it needs an ADR that the owner approves.

## The workflow

1. In SOLIDWORKS, the student opens the FormSim task pane and picks the faces: the blank, the
   die, punch 1..n, blankholder 1..n, and optionally the target part.
2. *Send to FormSim* opens the app with a new project folder.
3. In the app, the student sets the material, thickness, rolling direction, the punch
   timeline, clamp forces, friction, an optional symmetry plane, and the solve level
   (Lecture, Standard or Custom).
4. The student checks the mesh preview, the runtime estimate and the preflight checks.
5. The run starts. Springback follows forming automatically.
6. The student views the results.

**Without SOLIDWORKS**, the student imports STEP, IGES, STL or OBJ files into the app, which
asks for each role the same way the SOLIDWORKS page does: one selection list per role, filled
by picking faces or bodies in the 3-D view. Steps 3 to 6 stay the same.

**From a script**, everything above works through the command line with JSON project files,
or through the Python package.

## Requirements

### R-GEO: Geometry

| ID | Requirement | Verified by | Tasks |
|---|---|---|---|
| R-GEO-01 | Import `.fsgeo` files written by CAD adapters | Round-trip tests of the reader and writer | FS-221 |
| R-GEO-02 | Import STEP and IGES through the `formsim-occt` converter, which runs as a separate process | The S-rail and the multi-punch demo convert; normals agree with the SOLIDWORKS export within 0.1° | FS-520, FS-521 |
| R-GEO-03 | Import STL and OBJ; the user confirms the unit of an STL file | Import tests | FS-107 (STL), FS-111; OBJ: – |
| R-GEO-04 | Import several files into one project at once | Import test with several files | FS-522 |
| R-GEO-05 | Roles (blank, die, punch 1..n, blankholder 1..n, target part) are assigned only by explicit selection, never inferred from file, body or face names | Renaming every file and body changes no role | FS-101, FS-512, FS-522 |
| R-GEO-06 | Tool surfaces from `.fsgeo` carry exact CAD normals at their vertices, with vertices duplicated across sharp edges and a weld map. STL and OBJ tools, which carry no CAD normals, get vertex normals from their facets, with edges sharper than a crease angle kept sharp | Normals agree with the analytic surface on test geometry | FS-107 (STL), FS-221, FS-222, FS-223, FS-513, FS-521 |
| R-GEO-07 | The blank outline is read with its holes | A plate with holes keeps its holes through import and meshing | FS-221, FS-241, FS-513, FS-521 |
| R-GEO-08 | Tool normals are oriented toward the blank automatically, shown for a visual check, and can be flipped | A model with flipped normals is corrected and flagged | FS-504, FS-522 |
| R-GEO-09 | Tools may be given in the closed (part) position or the open position; in the closed case, travel and start positions are computed | A synthetic closed model gets the right travel | FS-504 |

### R-MESH: Meshing

| ID | Requirement | Verified by | Tasks |
|---|---|---|---|
| R-MESH-01 | An all-quad blank mesh at a target element size, with a quality report | Rectangle and circle meshes pass the quality tests; the S-rail blank and a plate with holes mesh with every element valid and sizes within ±20 % | FS-103, FS-241, FS-503 |
| R-MESH-02 | Adaptive refinement splits an element 1→4, up to 2 levels by default and 3 at most, with at most one hanging node per edge | Property tests of the refinement tree; a refined patch test | FS-242, FS-243 |

### R-MAT: Materials

| ID | Requirement | Verified by | Tasks |
|---|---|---|---|
| R-MAT-01 | Plane-stress elastoplasticity, integrated in the corotational material frame | Material-point tests; single-element tests | FS-104, FS-105, FS-203, FS-207, FS-211 |
| R-MAT-02 | Yield criteria: von Mises, Hill48 (from r-values or from yield stresses) and Barlat Yld89 | Reference values of yield stresses, r-values and gradients from the material theory chapter | FS-104, FS-201, FS-202, FS-205 |
| R-MAT-03 | Isotropic hardening: tabulated, Swift, Voce, Hockett–Sherby and Swift–Voce, with a stated rule for strains beyond a table | Reference values of each law; uniaxial tension reproduces the BH250 curve | FS-104, FS-204, FS-205 |
| R-MAT-04 | A rolling direction: material axes set at the start and rotated with the in-plane polar rotation | Off-axis single-element tests | FS-207 |
| R-MAT-05 | A material library with an editor. It starts with the course's three materials and grows with user materials and materials fitted to test data | The three course materials load with their published values | FS-206; editor: FS-502; fitting: – |

### R-PROC: Process

| ID | Requirement | Verified by | Tasks |
|---|---|---|---|
| R-PROC-01 | Each tool is fixed, follows a prescribed motion (curves with smooth ramps), or is force-controlled | Motions follow their curves; a blankholder force reaches its target | FS-101, FS-106, FS-231 |
| R-PROC-02 | Several punches and blankholders, moving in sequence or overlapping | The multi-punch demo runs with sequential and overlapping strokes | FS-231, FS-251, FS-255 |
| R-PROC-03 | Coulomb friction, default μ = 0.125 | An analytical sliding case | FS-224 |
| R-PROC-04 | An optional symmetry plane, with mirrored display | A half model gives the full model's result | FS-233, FS-401 |
| R-PROC-05 | Solve-level presets: Lecture, Standard and Custom (defaults below) | The presets produce the documented settings | FS-501, FS-502 |

### R-EXP: Explicit forming

| ID | Requirement | Verified by | Tasks |
|---|---|---|---|
| R-EXP-01 | Explicit forming that monitors energies (kinetic, internal, hourglass, contact and sliding, external work) and added mass | An elastic run conserves energy; the energy balance closes; added mass matches a hand calculation | FS-106, FS-110, FS-213, FS-224, FS-232, FS-234 |
| R-EXP-02 | Results are bit-identical whatever the number of threads | Determinism tests with 1 and 16 threads | FS-005, FS-102, FS-105, FS-106, FS-111, FS-235 |
| R-EXP-03 | Results stay readable up to the last state written before a crash | A truncated results file can be read | FS-102 |

### R-SPB: Springback

| ID | Requirement | Verified by | Tasks |
|---|---|---|---|
| R-SPB-01 | Implicit static springback follows forming automatically | Springback converges on the dome and the S-rail; the U-channel falls within the published scatter | FS-244, FS-304, FS-305, FS-307, FS-505 |
| R-SPB-02 | 3-2-1 supports, chosen automatically or by the user | Automatic supports remove the rigid-body modes without straining the part | FS-305 |

### R-RES: Results

| ID | Requirement | Verified by | Tasks |
|---|---|---|---|
| R-RES-01 | Displacement magnitude and X, Y, Z for all states, with animation | Viewer and derived-variable tests | FS-109, FS-113, FS-402, FS-403 |
| R-RES-02 | Major and minor strain at the mid, top and bottom surfaces, and the larger of top and bottom | Unit tests; ε1 + ε2 + ε3 ≈ 0 | FS-402 |
| R-RES-03 | Thinning in %, thickness, von Mises stress and plastic strain | Unit tests of the derived variables | FS-102, FS-109, FS-113, FS-402 |
| R-RES-04 | A forming limit diagram: the Keeler forming limit curve; the zones Crack, Risk of crack, Severe thinning, Safe, Wrinkle tendency, Wrinkle, Severe wrinkle and Insufficient stretch; the area per zone in %; a zone fringe on the part. Its parameters (n, K or t, R, the safety margin and the thinning limits) can be changed in the viewer without a rerun | Zone probe points from the formability theory chapter | FS-405 |
| R-RES-05 | Energy curves: kinetic, internal, sliding and total, and their sum as an energy-balance check | Curves match the solver's histories | FS-234, FS-404 |
| R-RES-06 | Added mass in grams and as a percentage of the blank's mass | A hand calculation | FS-232, FS-404 |
| R-RES-07 | Tool forces against time and against stroke | Pressing equilibrium in a contact test | FS-224, FS-404 |
| R-RES-08 | Springback displacement, shown with a deformation scale (×5 by default) | Viewer test | FS-306, FS-403 |
| R-RES-09 | A checks panel for the three run checks (motion, energy balance, added mass), with traffic lights and explanations | Runs that break each check are flagged | FS-406 |
| R-RES-10 | Deviation from the CAD part: the signed distance from the sprung-back shape to the target faces, a ±0.1 mm tolerance band, alignment as constrained in springback or by best fit; the result can go back to SOLIDWORKS as a coloured 3MF body | A synthetic offset test | FS-408, FS-514 |
| R-RES-11 | Export to PNG, MP4, CSV, STL and OBJ (formed and sprung-back shapes), and VTU/PVD | ParaView opens the VTU files; round trips of the other formats | FS-407 |

### R-CAD: SOLIDWORKS add-in

| ID | Requirement | Verified by | Tasks |
|---|---|---|---|
| R-CAD-01 | A SOLIDWORKS 2026 add-in, registered once per machine, or per user if a route exists | The add-in loads in SOLIDWORKS 2026 after a clean install | FS-510, FS-511, FS-702 |
| R-CAD-02 | One selection box per role; roles are remembered through persistent references in a sidecar file next to the part, and the CAD file is never modified | Roles survive closing and reopening SOLIDWORKS; the part file is unchanged | FS-512 |
| R-CAD-03 | The export carries exact normals, face loops, mm units and component transforms | The S-rail and the demo export, and FormSim's reader accepts them | FS-513 |
| R-CAD-04 | The press axis defaults to the blank's plane normal, pointing toward the punch | Export test | FS-512, FS-513 |
| R-CAD-05 | The add-in starts the app, and imports the sprung-back shape as a coloured body | Deviation colours show in SOLIDWORKS | FS-514 |

SOLIDWORKS for Makers and the Connected edition cannot run third-party add-ins; their users
take the STEP/IGES route.

### R-UX: Usability

| ID | Requirement | Verified by | Tasks |
|---|---|---|---|
| R-UX-01 | Every refusal is a dialog that gives the cause and the fix | Review of every user-facing error (definition of done, item 7) | every UI task |
| R-UX-02 | Decimal input accepts both a comma and a point | Input tests | FS-502 |
| R-UX-03 | Units are always shown, in mm, tonne, s, N and MPa | Review of every displayed value | FS-113, FS-401, FS-404, FS-502 |
| R-UX-04 | The UI is in English, and every UI string is in one table, so that a translation can be added | No UI string outside the table | FS-111, FS-113, FS-502 |
| R-UX-05 | The results viewer's 3-D view navigates as CAD programs do: a middle-button drag rotates freely about the point of the model under the pointer, or about the part's centre over empty space; Ctrl + middle drag pans; the wheel zooms toward the pointer; the arrow keys rotate and Ctrl + arrow keys pan. The view is orthographic, with a perspective as an option; Fit centres and zooms without turning the view; the standard views Front, Back, Left, Right, Top, Bottom and Isometric have the shortcuts Ctrl+1 to Ctrl+7 | Camera tests (a rotation keeps its centre in place on the screen, a pan keeps the grabbed point under the pointer, a zoom keeps the point under the pointer, Fit keeps the orientation) and viewer tests of each input | FS-292, FS-295 |

### R-API: Scripting

| ID | Requirement | Verified by | Tasks |
|---|---|---|---|
| R-API-01 | Everything the app does is available through the engine API, `formsim-api` | The app and the command line call only the facade | FS-108, FS-111 |
| R-API-02 | The command line runs JSON project files, so FormSim can be driven from any language | `formsim run` on the dome project | FS-101, FS-108 |
| R-API-03 | A Python package, `formsim`: build and edit projects, run them, and read results and derived variables as numpy arrays | A notebook parameter study reproduces the app's results | FS-410 |

### R-PKG: Installation

| ID | Requirement | Verified by | Tasks |
|---|---|---|---|
| R-PKG-01 | One per-user installer with auto-update | A clean install on a fresh Windows account | FS-701 |
| R-PKG-02 | Signed binaries | Neither Defender nor SmartScreen blocks the installer | FS-701 |
| R-PKG-03 | No script installers (`irm \| iex`) and no packers | Review of the release workflow | FS-701 |

### R-QA: Quality

| ID | Requirement | Verified by | Tasks |
|---|---|---|---|
| R-QA-01 | Verification follows a ladder: unit tests, material points, single elements, patch tests and the shell obstacle course, contact tests, forming benchmarks, then physical forming tests when they become available | Each rung's tests in CI; reports in `docs/validation/` | all solver tasks; physical tests: FS-604 |
| R-QA-02 | Accuracy and runtime are tracked from the start; a slowdown above 5 % or any accuracy drift is flagged | `docs/validation/bench-history.csv` and its check | FS-223, FS-235, FS-253, FS-601 |
| R-QA-03 | Public validation uses published benchmarks and analytical solutions only | Review of `docs/validation/` | FS-110, FS-252, FS-307, FS-602 |

## Defaults

FormSim's own defaults; the user can change each of them.

| Setting | Default |
|---|---|
| Friction coefficient | 0.125 |
| Time-step factor | 0.9 |
| Integration points through the thickness | 7 (Gauss) |
| Hourglass coefficients rm, rb and rw | 0.05 each |
| Tool speed V of a prescribed motion | 2000 mm/s |
| Ramp time tr of a prescribed motion | 1 ms |
| End time of the forming run | the end of the last motion: the largest S/V + tr |
| Output states of the forming run | 20 after the initial state, at equal intervals of time |
| Contact damping | 20 % of critical |
| Tool offset | 0 (the CAD face is the tool face) |
| Adaptive refinement | neighbour-normal angle 5°; refinement stops at 2 levels or at an element size of about 1 mm, whichever comes first |
| Standard level | element size 2.0 mm, mass-scaling target time step 2.5·10⁻⁷ s |
| Lecture level | element size 4.0 mm, mass-scaling target time step 1.0·10⁻⁶ s |
| Forming limit diagram | safety margin 0.1; thinning limits 0.3 (severe thinning), 0.02 (insufficient stretch) and 0.01 (thickening) |
| Springback display | deformation ×5 |

**The mass-scaling target** Δtms is a time step before the time-step factor. An element's
own stable step is Δte = L/c, with L its characteristic length and c the wave speed
(ADR-0007). An element whose Δte is below Δtms gets the mass that brings its Δte up to Δtms:
its mass becomes (Δtms/Δte)² times its own. The solver's step, the time-step factor times the
smallest Δte, is therefore never below the factor times Δtms (0.9·Δtms by default).
At the Lecture level, a square 4 mm steel element has Δte ≈ 7.4·10⁻⁷ s, so every element
gets mass: on the unrefined 4 mm mesh, about 84 % of the blank's mass, and the solver's step
is 9.0·10⁻⁷ s. Refined elements get far more: about 6.3 times their own mass at 2 mm and 28
times at 1 mm. At the Standard level, 2 mm elements (Δte ≈ 3.7·10⁻⁷ s) get no mass; only
elements refined below about 1.4 mm do. FS-232 and FS-406 take this into account.

## Acceptance of version 1

Version 1 is ready for the course pilot when:

1. someone following the Swedish student guide completes the S-rail and multi-punch exercises
   end to end, both through SOLIDWORKS and through STEP/IGES import;
2. the U-channel and the S-rail fall within the scatter of the published results;
3. the deviation from the CAD part is good enough for the course, as the owner judges;
4. the installer is signed, neither Defender nor SmartScreen blocks it, the course models run
   without crashing, and every error appears as a dialog.

The owner also runs checks with private models and private reference data on their own
machine; those checks and their results stay outside the repository.
