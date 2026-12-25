# ADR-0011: formsim-api v0, the engine facade

- Status: Accepted
- Date: 2026-12-25
- Needs owner: yes (contract)
- Tasks: FS-111

## Context

`formsim-api` is the engine facade: the command line (FS-108), the app (FS-113) and later the
Python package (FS-410) call it and nothing else (R-API-01, ADR-0002). Its public API is a
contract (ARCHITECTURE.md, "Public APIs"). FS-111 makes the sketch real for M1: open and
validate a project, mesh the blank, run the forming operation, and open the results. The
forces at play:

- **Every refusal gives the cause and the fix** (R-UX-01), and every user-facing string is in
  one table with a message ID, so that a translation can later replace it (R-UX-04).
- **Nothing reaches a user without a message ID:** formsim-model's read errors and problems,
  formsim-geom's `GeomError`, formsim-mesh's `MeshError`, formsim-results' `ResultsError`,
  and formsim-explicit's `ExplicitError` with the `SetupError`, `CoreError`, `ElementError`,
  `MaterialError` and `ContactError` it carries all become diagnostics. By the owner's decision
  of 2026-12-23 these enums are not `#[non_exhaustive]`, and the facade matches each without a
  wildcard arm, so that a new variant stops formsim-api from compiling until it has an ID.
  formsim-results' `FileEnd` keeps `#[non_exhaustive]` (ADR-0010).
- **The same run gives the same bytes for any number of threads** (R-EXP-02, ADR-0005), and
  tests run in parallel in one process: each run has its own rayon pool, and the global pool
  is never configured (ARCHITECTURE.md, "Threads and determinism").
- **A failure keeps the states written** (R-EXP-03): formsim-explicit's `run` borrows the
  results writer, and its caller finishes the writer whatever the outcome (ADR-0010).
- **A small surface:** every public item is part of the contract, and internal types (setups,
  solvers, writers) stay out of it. The facade owns no numerics: it maps and orchestrates.
- **The notes of the tasks before** (FS-111's implementation notes): a density in kg/m³ and
  absolute or backslash STL paths (FS-101), the end of the last motion shown with its time
  (FS-101), GeomError's vertex numbers (FS-107), content errors that name no file (FS-102),
  elements whose Δte at the start is not valid (FS-105), a diverging run that still completes
  (FS-271), the elements' orientation, which the solver does not check (FS-272), and the
  beyond-table warning of a failed run (FS-106).

## Options

**Errors in the API:**

1. **Diagnostics:** every refusal is a `Diagnostic`, plain data: the message ID, the severity,
   the English cause and fix, and where it applies. Clients show it, or match on its ID. The
   lower crates' error types stay internal, so a change to them is no contract change; the
   one exception is formsim-core's `CoreError`, which `ElemId::try_from_index` returns
   (see the re-exports below).
2. **An error enum of the facade that wraps the lower crates' errors,** with a method that
   gives the diagnostic: clients could match on kinds, but the lower crates' enums would become
   part of the contract.
3. **A code per lower-crate error** (FS-102's note), looked up in the table: every crate would
   have to know the table's IDs, and the mapping would no longer be in one place.

**The string table:**

1. **Rust constants in formsim-api, one module per section** (`strings::api`, `strings::cli`,
   `strings::app`): each entry has an ID, an English text and, for a diagnostic, an English
   fix, with named placeholders, and each section lists its entries. A mistyped entry does not
   compile, and a test enumerates the section. A translation later replaces the texts by ID.
2. **A data file** (TOML, JSON or Fluent's `.ftl`), embedded or read at start: translators
   could edit it without Rust, and Fluent handles plurals. But the IDs in the code are then
   strings that only tests check, and reading the file needs code or a new dependency
   (fluent-bundle).
3. **The lower crates' messages** (their `thiserror` texts), as before: no IDs and no single
   table, against R-UX-04.

**The clients' own messages** (the first review asked): FS-108 and FS-113 show messages of
their own, and test that every entry of their section is used.

1. **Entries:** a client renders the entries of its section with `Entry::render` and
   `Entry::render_fix`, and shows them with their `id`. `Diagnostic`'s constructors and
   location builders, and the record of the entries used, stay inside formsim-api.
2. **Public constructors:** `Diagnostic::error`, `Diagnostic::warning`, the location builders
   and the record of the entries used become public, so that a client's messages are
   diagnostics too: a larger contract, for needs that FS-108 and FS-113 have not shown.

**Opening a project:**

1. **A folder or a file:** a folder means its `formsim-project.json`, the name that
   ARCHITECTURE.md's project folder and docs/formats/project.md fix; any other path is the
   project file.
2. **A folder only,** as ARCHITECTURE.md's sketch has it: a command-line user who gives the
   file's path gets an error.
3. **A file only:** the app's "open folder" adds the file name itself.

**STL paths** are relative to the project folder, with `/` between folders
(docs/formats/project.md). For an absolute path or one with a backslash (FS-101's note), for
one that goes up out of the project folder with `..`, and for an empty path, which
formsim-model accepts:

1. **Errors,** whose fixes say to copy the file into the project folder, to write `/`, or to
   give the file's path: a project folder then holds all its files, and moves between
   machines and between Windows and Linux, and an empty path is named as such.
2. **Accepted,** a backslash on Windows only: the project then works only where it was made.
3. **Absolute paths and backslashes refused, `..` accepted:** projects could share a file,
   such as `../shared/punch.stl`, but a project folder moved alone would lose it.
4. **No rule for an empty path:** it falls through to the error of a missing or unreadable
   file, whose text then names no file.

**A density that looks like kg/m³** (ρ > 1e-6 t/mm³, which no metal reaches; FS-101's note):

1. **A warning:** `validate()` reports it, and a run goes on.
2. **An error:** a run is refused.

**The run:**

1. **Two phases:** `Project::prepare_run` checks everything, builds the pool and makes the run
   folder; `PreparedRun::run` runs. The caller can install a log subscriber that writes into
   the folder (`log.txt`, FS-108) before the run starts. `Project::run` does both, for callers
   without a log file.
2. **One call with a log-file option:** the facade would write the log itself; it would need
   tracing-subscriber, a new dependency, and would fix the log's format for every client.
3. **One call that takes the folder from the caller:** every client would repeat the rule that
   never reuses a folder.

**The project's warnings in a run** (the first review asked): no rule of version 0 gives a
warning, but later rules will.

1. **The run carries them:** the prepared run keeps the warnings of `validate()`, and the run
   logs them and gives them first among its diagnostics, so that a client that prepares and
   runs shows them without asking for them.
2. **The clients show them:** each client calls `validate()` and shows its warnings itself;
   one that does not runs without a word (R-UX-01).

**A panic in the progress callback** (the first review asked):

1. **It goes on out of `run`,** which gives no `Run`. The results file keeps the states
   written before the panic, without the END record, so that it reads as a run that did not
   finish (ADR-0010).
2. **Caught:** `run` would finish the file and resume the panic. The file would then read as
   a run that finished at the time of the panic, which it did not.

**The facade's own types** (FS-263's review asks whether they follow the owner's rule):

1. **Its enums exhaustive, its structs with public fields `#[non_exhaustive]`:** a new variant
   is a contract change that clients must handle, as the owner's rule wants for errors, while a
   new field, such as a new part of a location, is a compatible change.
2. **Everything `#[non_exhaustive]`:** new variants would be compatible, but clients' matches
   would need wildcard arms, which the owner's rule avoids.

**GeomError's vertices** (FS-107's note): formsim-geom names edges and vertices by their
numbers after welding, which a user cannot find in the CAD model.

1. **Positions in mm in GeomError:** a change to FS-107's interface, an internal API, so no
   contract change.
2. **A second weld in the facade** that maps the numbers back to positions: numerics in the
   facade, repeating formsim-geom's weld.
3. **The vertex numbers,** with the words "counted from 0 after welding".

## Decision

Option 1 of each question, with two exceptions: the density is option 2, an error (the
owner's decision); GeomError's vertices are option 3 in version 0, with option 1 as a
follow-up task. The API, version 0:

**Projects** (`Project`, `EndTime`):

- `Project::open(path) -> Result<Project, Diagnostic>` takes a project folder or a project
  file. It reads the project file (formsim-project v0, ADR-0009) and each tool's STL file from
  the project folder, in the unit the project states (R-GEO-03), with its normals flipped if
  the project says so. The project file's errors stop the opening: not found, unreadable, not
  UTF-8, or not a formsim-project v0 file (a JSON syntax error with its line and column). An
  STL file that is missing, unreadable or invalid does not: its diagnostic comes from
  `validate()`, with the others. `file()` and `folder()` give the paths.
- `validate() -> Vec<Diagnostic>`: one diagnostic per problem of formsim-model's `validate`,
  the STL files' diagnostics, and the facade's own rules (below), in document order: the
  facade's diagnostics go where their fields come in docs/formats/project.md. An error stops
  the preview of the fields it concerns and every run; a project without errors runs. A
  warning stops nothing, and the run carries it (see Runs). No rule of version 0 gives a
  warning.
- **The facade's own rules** (the owner's decisions of 2026-12-25):
  - A density above 1e-6 t/mm³ is an error at `/material/density`
    (`api.project.density_units`): no metal reaches it, and a density written in kg/m³, such
    as steel's 7850, is 10¹² times too heavy. Its fix gives the unit, t/mm³, and steel's
    7.85e-9.
  - A tool's STL path is an error at its field if it is empty (`api.project.stl_path_empty`),
    holds a backslash (`api.project.stl_path_backslash`), is absolute, from a root or a
    drive on any system (`api.project.stl_path_absolute`), or has a `..` folder
    (`api.project.stl_path_parent`). The rules are checked in that order, and a path gets
    one diagnostic. The fixes say to write `/` between folders, and to copy the file into the
    project folder. A `.` folder, as in `./tools/punch.stl`, and a name that starts with `..`,
    such as `..punch.stl`, are accepted.
- `end_time() -> EndTime`: `At(t)`, or `EndOfLastMotion(Some(t))`, the rule with the time it
  gives now (FS-101's note); `EndOfLastMotion(None)` when no tool moves or a motion breaks a
  timing rule, which `validate()` reports.
- `mesh() -> Result<MeshPreview, Vec<Diagnostic>>`: the nodes and elements (FS-103), FS-103's
  quality report (for +Z and the project's element size), and the time-step estimate: the
  project's time-step factor times the smallest Δte of FS-105's `time_steps` at the initial
  geometry, which is a run's first time step. It refuses the errors at the fields it uses (the
  blank, the density, the elastic constants and the time-step factor) and no others, so a
  broken tool does not stop the preview. It refuses a mesh error, such as too many nodes, and
  an estimate that a run would refuse: an element whose Δte is not a finite number above 0
  (FS-105's note), named as `api.mesh.invalid_elements` when the quality report has
  inverted, non-convex or degenerate elements, and a first time step that is not a normal
  number above 0 (`api.setup.first_time_step`). Otherwise it shows a mesh with such elements,
  which its report counts, and a run refuses it. It runs on the current rayon pool; the
  estimate does not depend on the number of threads.

**Diagnostics** (`Diagnostic`, `Severity`, `Location`):

- `Diagnostic { id, severity, cause, fix, location }` with public fields: `id` is the ID of
  the string-table entry (`&'static str`, such as `api.stl.not_found`), `cause` and `fix` its
  English texts with the values filled in, and `location` a `Box<Location>`, boxed so that a
  `Result` with a diagnostic stays small. It implements `std::error::Error` and `Display`:
  `{field}: {cause}. Fix: {fix}`, or `{cause}. Fix: {fix}` without a field, which leaves out
  the ID and the rest of the location.
- `Severity`: `Error` stops what was asked; `Warning` does not.
- `Location`: each part optional: the file, the line and column in it (counted from 1), the
  project field (a JSON pointer, RFC 6901), the tool (by index), the step and time of the run,
  the element and the node (counted from 0). A diagnostic about the project names its file,
  the project file or the STL file it concerns; one about the run's options or the machine,
  such as 0 threads, names none.
- An STL file's error names its edges and vertices by their numbers, with the words "counted
  from 0 after welding", until GeomError gives positions in mm.
- A failure of the solver during a run has a cause that starts
  `in step {step} (t = {time} s):`, and a location with the step and the time, and the
  element or the node that failed. A failure to write the results, during the run or in
  `finish()`, has no step. Every failure of a run names the results file.

**Runs** (`RunOptions`, `PreparedRun`, `Progress`, `Control`, `Run`, `Outcome`, `Summary`):

- `RunOptions { threads }`, built with `RunOptions::with_threads(n)` or `default()` (as many
  threads as the machine runs at once). 0 threads is an error.
- `prepare_run(&RunOptions) -> Result<PreparedRun, Vec<Diagnostic>>` refuses a project with
  errors, with all of `validate()`'s errors, and keeps its warnings. It meshes the blank,
  refuses a mesh with inverted, non-convex or degenerate elements by FS-103's quality report
  (the solver does not check orientation, FS-272), and maps the project to FS-106's
  `FormingSetup`: the boundary nodes clamped as the project says (`Fixed::Translations` or
  `Fixed::All`), the tools with their surfaces and motions, the end time, the output times
  T·k/n for k = 1 … n with n the project's output states, and no initial velocities. It
  builds the run's pool of `threads` threads, checks the setup in it with formsim-explicit's
  `Solver::new` (so that nodes that start inside a tool are refused before anything is
  written), and makes the run folder.
- **The run folder** is `runs/<timestamp>/` in the project folder. The timestamp is the UTC
  time in ISO 8601's basic format, such as `20261225T101530Z`: it sorts by time, has no `:`
  (which Windows does not allow in names), and does not depend on the machine's time zone.
  Creating the folder is the test: if it exists, the run gets `-2`, then `-3`, so no run
  reuses another's folder. The timestamp is in the folder's name only, never in the results
  (ADR-0010). A prepared run that is dropped without `run` leaves its folder, empty.
- `PreparedRun::folder()`; `PreparedRun::warnings()`, the project's warnings; and
  `PreparedRun::run(progress) -> Run`: creates `forming.fsres` with FS-102's writer, runs
  FS-106's `run` in the pool, and finishes the writer whatever the outcome, so that the
  states written before a cancel or a failure stay readable. If the file cannot be created,
  the run is `Failed`, with its folder and no file. The log subscriber that is the default
  where `run` is called receives the run's log: the facade passes it on to the pool's thread
  that drives the run, where FS-106's `run` runs; a line logged on another of the pool's
  threads reaches only the global default subscriber, if there is one. The run logs the
  project's warnings right after its first line, and its own warnings, its failure and its
  last line at its end. The log's own lines are entries of the table too (`api.log.*`).
  `Project::run(&RunOptions, progress)` is `prepare_run` and then `run`.
- `progress: impl FnMut(&Progress) -> Control + Send` is called on the pool's thread that
  drives the run, at t = 0, about once per 10⁵ element steps, and at the last step (FS-106);
  an app passes the progress on through a channel. `Progress` has the step, the time, the end
  time, the time step, the energies and the balance error. `Control::Cancel` ends the run
  after the current step, which is written as the last state, and no call follows it. A panic
  in `progress` goes on out of `run`, which then gives no `Run`; the results file keeps the
  states written before it, without the END record.
- `Run` gives `folder()`, `forming_results()`, `outcome()`, `summary()` and `diagnostics()`.
  `Outcome` is `Completed`, `Cancelled` or `Failed`. A failure after the start is not an
  `Err`: the run has its folder and, once it is created, its file, so `Run` gives the failure
  as a diagnostic, and the states written before it stay readable. `Summary` has the steps,
  the time, the first time step, the states written, the energies, the balance error and the
  largest balance error. `Completed` does not certify the result, as a diverging run can
  reach a modest end time (FS-271); the largest balance error tells.
- `diagnostics()` gives first the project's warnings, then the run's own warnings, such as a
  strain past the hardening table's end, and last the failure of a failed run. A run that
  fails in the solver has no warnings of its own there: formsim-explicit's error does not
  carry them, so its beyond-table warning reaches only the log until a follow-up task.
- An error of the writer's `finish()` makes the run `Failed`, because its file may not be
  complete on the disk; a finish error that repeats the run's own error is given once.

**Results** (`Results`, `nodal_thinning_percent`, `derived`, the views):

- `Results::open(path) -> Result<Results, Diagnostic>` maps the file (FS-102). Every error
  names the file, also the content errors that formsim-results gives without a path (FS-102's
  note).
- `path()`, and formsim-results' accessors: `n_states()`, `state(i)`, `mesh()`, `n_epochs()`,
  `epoch(i)`, `n_operations()`, `operation(i)`, `history()`, `end()` and `ignored_bytes()`:
  for a closed file the bytes after its END record, which FormSim never writes, and for a cut
  or damaged file those from the record where reading stopped. `note() -> Option<Diagnostic>`
  is a warning for a file that its run did not finish, that is damaged, or that has bytes
  after its end, and `None` for a file that its run closed.
- `nodal_thinning_percent(&StateView) -> Vec<f32>`: the nodal thinning in % for the viewer,
  formsim-results' element thinning and element areas in the state, their area-weighted nodal
  mean, times 100.
- **Re-exports:** formsim-results' `derived` module, its views (`StateView`, `MeshView`,
  `OperationView`, `ToolView`, `HistoryView`, `HistoryChunk`), `FileEnd` and `OperationKind`;
  formsim-mesh's `QualityReport` and `Extremes`; formsim-core's `ElemId`, which brings
  `ElemId::try_from_index` with formsim-core's `CoreError`, and serde's `Serialize` and
  `Deserialize`; formsim-explicit's `Energies`. They keep one definition, with no copies of
  the quality report or the views, at the price that a change to one of them is a change to
  this contract, which its task names.

**The string table** (`strings`):

- `Entry { id, text, fix }`, `Arg`, `Entry::render` and `Entry::render_fix`, and three
  sections: `strings::api` with 176 entries (the diagnostics, the parts of their texts, and the
  log's lines), whose entries are crate-private while `api::ENTRIES` is public; `strings::cli`
  and `strings::app`, public and empty, for FS-108 and FS-113. `Entry` is
  `#[non_exhaustive]`: every section is in formsim-api, so only formsim-api builds entries,
  and a new part of an entry is a compatible change.
- An ID is lowercase words joined by dots, starting with its section's name. A text names its
  values with placeholders such as `{element}`, and `{{` and `}}` stand for the braces; no
  text ends with a full stop, which the display adds. Numbers are written in Rust's shortest
  form that reads back as the same f64, such as `7.85e-9` and `207000.0`.
- **Compatibility:** adding an entry is a compatible change; changing an entry's text, fix or
  placeholders, or removing it, is a contract change. FS-108 and FS-113 add their entries
  without the `contract` label.
- **The clients' own messages:** FS-108 and FS-113 render the entries of their sections with
  `Entry::render` and `Entry::render_fix`, and show each with its `id`; a message with a cause
  and a fix, such as FS-113's dialog for a state that is not finite, is an entry with a fix.
  Their messages are not `Diagnostic`s, whose constructors and location builders stay inside
  formsim-api; a dialog shows either the same way. The test that every entry of a section is
  used is the client's own: its messages go through one function of its own that records, in
  its unit tests, the IDs it renders, as formsim-api records its own for its tests; the test
  then compares them with the section's `ENTRIES`. Making the constructors public later adds
  to the contract without breaking a client, and the owner approves it as any contract change.
- Some values in the texts are English from elsewhere: the JSON parser's message, the STL
  parser's message, the reason of an invalid results record and the cause of a damaged file
  (formsim-results), rayon's error when the run's pool cannot be built
  (`api.run.thread_pool`), and the operating system's error texts. A translation would leave
  them in English. `CoreError` gives none: the facade maps each of its variants to an entry.

**The rule for matches:** formsim-api enables clippy's `wildcard_enum_match_arm` and
`match_wildcard_for_single_variants`, which `cargo xtask check` makes errors. Each lower-crate
error enum is matched with every variant listed. `FileEnd`'s match lists every known variant
and then has a wildcard arm, `api.results.end_unknown`, the only entry that no test can
produce. The facade's enums (`Severity`, `Control`, `Outcome`, `EndTime`) are exhaustive; its
structs with public fields (`Diagnostic`, `Location`, `RunOptions`, `Progress`, `Summary`,
`MeshPreview`, `Entry`) are `#[non_exhaustive]`.

## Consequences

- FS-108 calls `prepare_run`, prints `PreparedRun::warnings()`, installs a subscriber that
  writes `log.txt` into `PreparedRun::folder()`, then runs. After the run it prints the
  diagnostics of `Run::diagnostics()` that follow the project's warnings, and exits with a
  non-zero status on an error. It adds its strings to `strings::cli`.
- FS-113 shows diagnostics as dialogs with the message ID, the cause and the fix, and its own
  messages from `strings::app` the same way; it shows `Results::note()`, colours the thinning
  with `nodal_thinning_percent`, and adds its strings to `strings::app`.
- FS-410 wraps this API for Python.
- A rule that later gives a warning in `validate()` reaches the clients through
  `PreparedRun::warnings()` and `Run::diagnostics()`, with no change to them.
- A new variant of a lower crate's error enum stops formsim-api from compiling until it has a
  table entry; the test of criterion 2 then needs a sample of it.
- `prepare_run` builds formsim-explicit's solver to check the setup, and `run` builds it again:
  the setup's checks, the masses, the tools' search structures and the first contact pass run
  twice. A formsim-explicit API that runs a checked solver would avoid that.
- Follow-up tasks: positions in mm in GeomError (FS-107's interface); the warnings of a failed
  run (formsim-explicit); one start of the solver per run; message IDs for the English values
  from elsewhere, when translations come.

## Approval

Accepted by the owner on 2026-12-25, in the orchestrator's session, in two answers: first, a
density above 1e-6 t/mm³ and `..` in an STL path are errors, and the other points as written;
then, after review round 1, the round's API changes (`PreparedRun::warnings()`, the project's
warnings first in `Run::diagnostics()`, `strings::Entry` `#[non_exhaustive]`, an empty STL
path as an error, the string table's changes) and option 1 of the three new questions.
