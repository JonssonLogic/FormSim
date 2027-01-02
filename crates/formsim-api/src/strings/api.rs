//! The API section: the diagnostics and messages of `formsim-api`, and the parts they are
//! made of (ADR-0011).
//!
//! An entry with a fix is a diagnostic: its text is the cause. An entry without one is a
//! message for the log, or a part of another entry's text: a list, the name of a field, the
//! rule that a value breaks. Numbers, units, JSON paths and file paths are filled in; the
//! words around them come from here.

section! {
    pub(crate),

    // How a diagnostic is shown.
    DIAGNOSTIC = "api.diagnostic", "{cause}. Fix: {fix}";
    DIAGNOSTIC_AT_FIELD = "api.diagnostic.at_field", "{field}: {cause}. Fix: {fix}";

    // Lists and places.
    LIST_OR = "api.list.or", "{items} or {last}";
    LIST_AND = "api.list.and", "{first} and {second}";
    LIST_MORE = "api.list.more", "{items} and {more} more";
    PLACE_VALUE = "api.place.value", "the value";
    PLACE_DOCUMENT = "api.place.document", "the project file's content";

    // The project file.
    PROJECT_NOT_FOUND = "api.project.not_found",
        "the project file {file} does not exist",
        fix: "check the path: a project folder holds its formsim-project.json";
    PROJECT_UNREADABLE = "api.project.unreadable",
        "cannot read the project file {file}: {error}",
        fix: "check that it is a file, not a folder, and that FormSim may read it";
    PROJECT_NOT_UTF8 = "api.project.not_utf8",
        "the project file {file} is not UTF-8 text",
        fix: "save it as UTF-8, the encoding of JSON files";

    // Reading the project file (formsim-model's ReadError).
    READ_SYNTAX = "api.read.syntax",
        "the project file is not valid JSON: {message} at line {line}, column {column}",
        fix: "correct the JSON at that place; an editor that checks JSON shows the error";
    READ_UNKNOWN_FORMAT = "api.read.unknown_format",
        "the file's format is {found}, so it is not a FormSim project file (\"format\": \
         \"{format}\", version {version})",
        fix: "open a formsim-project.json file; in a file written by hand, set \"format\" to \
              \"{format}\"";
    READ_MISSING_FORMAT = "api.read.missing_format",
        "the file has no \"format\" field, so it is not a FormSim project file (\"format\": \
         \"{format}\", version {version})",
        fix: "open a formsim-project.json file; in a file written by hand, set \"format\" to \
              \"{format}\"";
    READ_UNSUPPORTED_VERSION = "api.read.unsupported_version",
        "the project file has version {found}, but this FormSim reads formsim-project \
         version {version}",
        fix: "open the file with the FormSim that wrote it, or a newer one; in a file written \
              by hand for version {version}, set \"version\" to {version}, written without a \
              decimal point or exponent";
    READ_MISSING_VERSION = "api.read.missing_version",
        "the project file has no \"version\" field, but this FormSim reads formsim-project \
         version {version}",
        fix: "in a file written by hand for version {version}, add \"version\": {version}, \
              written without a decimal point or exponent";
    READ_UNKNOWN_FIELD = "api.read.unknown_field",
        "formsim-project version {version} has no such field",
        fix: "remove it, or correct its name if it is misspelt";
    READ_FIELD_OF_ANOTHER_KIND = "api.read.field_of_another_kind",
        "a \"{kind}\" {choice} has no field \"{field}\"; a {kinds} {choice} has",
        fix: "remove it, or set \"type\" to {kinds}";
    READ_DUPLICATE_FIELD = "api.read.duplicate_field",
        "the field appears more than once in its object",
        fix: "keep one of them";
    READ_MISSING_FIELD = "api.read.missing_field",
        "this field is required, but it is missing",
        fix: "add it";
    READ_WRONG_TYPE = "api.read.wrong_type",
        "{place} is {found}, but it must be {expected}",
        fix: "replace it with {expected}";

    // What a value must be (formsim-model's Expected).
    EXPECTED_OBJECT = "api.expected.object", "an object";
    EXPECTED_ARRAY = "api.expected.array", "an array";
    EXPECTED_NUMBER = "api.expected.number", "a number";
    EXPECTED_COUNT = "api.expected.count",
        "a whole number from 0 to 4294967295, written without a decimal point or exponent, \
         such as 7";
    EXPECTED_STRING = "api.expected.string", "a string";
    EXPECTED_BOOL = "api.expected.bool", "true or false";
    EXPECTED_NUMBERS = "api.expected.numbers", "an array of {count} numbers";
    EXPECTED_NUMBER_OR = "api.expected.number_or", "a number or {names}";

    // The choices of a "type" field (formsim-model's Choice).
    CHOICE_SHAPE = "api.choice.shape", "shape";
    CHOICE_YIELD_FUNCTION = "api.choice.yield_function", "yield function";
    CHOICE_HARDENING = "api.choice.hardening", "hardening";
    CHOICE_GEOMETRY = "api.choice.geometry", "geometry";
    CHOICE_MOTION = "api.choice.motion", "motion";

    // The rules of the project (formsim-model's ProblemKind).
    PROBLEM_NOT_FINITE = "api.problem.not_finite",
        "the value is {value}, which is not a finite number",
        fix: "give a finite number";
    PROBLEM_THICKNESS_NOT_POSITIVE = "api.problem.thickness_not_positive",
        "the blank's thickness t0 is {thickness} mm, but it must be greater than 0",
        fix: "give the sheet's initial thickness in mm, such as 1.0";
    PROBLEM_ELEMENT_SIZE_NOT_POSITIVE = "api.problem.element_size_not_positive",
        "the element size h is {size} mm, but it must be greater than 0",
        fix: "give the target element size in mm, such as 2.0";
    PROBLEM_BLANK_SIZE_NOT_POSITIVE = "api.problem.blank_size_not_positive",
        "{name} is {size} mm, but it must be greater than 0",
        fix: "give {name} in mm";
    PROBLEM_DENSITY_NOT_POSITIVE = "api.problem.density_not_positive",
        "the density ρ is {density} t/mm³, but it must be greater than 0",
        fix: "give the density in t/mm³: steel's is 7.85e-9 t/mm³ (7850 kg/m³)";
    PROBLEM_YOUNGS_MODULUS_NOT_POSITIVE = "api.problem.youngs_modulus_not_positive",
        "Young's modulus E is {modulus} MPa, but it must be greater than 0",
        fix: "give Young's modulus in MPa, such as 207000.0 for steel";
    PROBLEM_POISSONS_RATIO_OUT_OF_RANGE = "api.problem.poissons_ratio_out_of_range",
        "Poisson's ratio ν is {ratio}, but it must be at least 0 and less than 0.5",
        fix: "give Poisson's ratio, such as 0.3 for steel";
    PROBLEM_TOO_FEW_TABLE_POINTS = "api.problem.too_few_table_points",
        "the hardening table needs at least 2 points, but it has {count}",
        fix: "give at least two points [ε̄p, σy], the first at ε̄p = 0";
    PROBLEM_FIRST_PLASTIC_STRAIN_NOT_ZERO = "api.problem.first_plastic_strain_not_zero",
        "the table's first plastic strain ε̄p is {strain}, but it must be 0",
        fix: "start the table at ε̄p = 0, with the initial yield stress";
    PROBLEM_PLASTIC_STRAIN_NOT_INCREASING = "api.problem.plastic_strain_not_increasing",
        "the point's plastic strain ε̄p is {strain}, but it must be greater than the \
         previous point's, {previous}",
        fix: "order the points by increasing plastic strain, each strain once";
    PROBLEM_YIELD_STRESS_NOT_POSITIVE = "api.problem.yield_stress_not_positive",
        "the point's yield stress σy is {stress} MPa, but it must be greater than 0",
        fix: "give the yield stress in MPa at the point's plastic strain";
    PROBLEM_YIELD_STRESS_DECREASING = "api.problem.yield_stress_decreasing",
        "the point's yield stress σy is {stress} MPa, less than the previous point's \
         {previous} MPa, but the hardening may not soften",
        fix: "give each point a yield stress at least as large as the previous point's";
    PROBLEM_SWIFT_K_NOT_POSITIVE = "api.problem.swift_k_not_positive",
        "Swift's K is {k} MPa, but it must be greater than 0",
        fix: "give K in MPa, the factor of Swift's law σy = K (ε0 + ε̄p)ⁿ";
    PROBLEM_SWIFT_EPS0_NOT_POSITIVE = "api.problem.swift_eps0_not_positive",
        "Swift's ε0 is {eps0}, but it must be greater than 0",
        fix: "give ε0 greater than 0, so that the initial yield stress K ε0ⁿ is too";
    PROBLEM_SWIFT_EXPONENT_OUT_OF_RANGE = "api.problem.swift_exponent_out_of_range",
        "Swift's exponent n is {n}, but it must be at least 0 and less than 1",
        fix: "give an exponent from 0 up to, but not including, 1";
    PROBLEM_NO_TOOLS = "api.problem.no_tools",
        "the project has no tools",
        fix: "add the tools, each with its STL file, role and motion";
    PROBLEM_DUPLICATE_TOOL_NAME = "api.problem.duplicate_tool_name",
        "the tool's name \"{name}\" is also the name of the tool at /tools/{first}",
        fix: "give each tool a name of its own";
    PROBLEM_ZERO_AXIS = "api.problem.zero_axis",
        "the tool's axis is (0, 0, 0), which gives no direction",
        fix: "give the direction of the motion, such as [0.0, 0.0, -1.0] for down along Z";
    PROBLEM_STROKE_NOT_POSITIVE = "api.problem.stroke_not_positive",
        "the tool's stroke S is {stroke} mm, but it must be greater than 0",
        fix: "give the distance the tool moves along its axis, in mm; to move the other way, \
              reverse the axis";
    PROBLEM_SPEED_NOT_POSITIVE = "api.problem.speed_not_positive",
        "the tool's speed V is {speed} mm/s, but it must be greater than 0",
        fix: "give the speed between the ramps in mm/s, such as {default}, the default";
    PROBLEM_RAMP_TIME_NEGATIVE = "api.problem.ramp_time_negative",
        "the tool's ramp time tr is {ramp_time} s, but it must be 0 or more",
        fix: "give the time of each ramp in s, such as {default}, or 0 for no ramps";
    PROBLEM_STROKE_SHORTER_THAN_RAMPS = "api.problem.stroke_shorter_than_ramps",
        "the tool's two ramps need a stroke of at least V·tr = {speed} mm/s × {ramp_time} s, \
         but the stroke S is {stroke} mm",
        fix: "shorten the ramp time to at most S/V, lower the speed, or lengthen the stroke";
    PROBLEM_MOTION_END_OUT_OF_RANGE = "api.problem.motion_end_out_of_range",
        "the tool's motion ends at T = S/V + tr = {stroke} mm / {speed} mm/s + {ramp_time} s, \
         which is {end} s, but T must be finite and greater than 0",
        fix: "give the stroke in mm and the speed in mm/s, so that S/V is the time of the \
              stroke in s, such as 20.0 mm / 2000.0 mm/s = 0.01 s";
    PROBLEM_END_TIME_REQUIRED = "api.problem.end_time_required",
        "the end time is the end of the last motion, but no tool moves",
        fix: "give the end time in s, or a prescribed motion to a tool";
    PROBLEM_END_TIME_NOT_POSITIVE = "api.problem.end_time_not_positive",
        "the end time is {end_time} s, but it must be greater than 0",
        fix: "give the end time in s, or \"end_of_last_motion\" to end with the last motion";
    PROBLEM_TIME_STEP_FACTOR_OUT_OF_RANGE = "api.problem.time_step_factor_out_of_range",
        "the time-step factor is {factor}, but it must be greater than 0 and at most 1",
        fix: "give a factor such as {default}, the default";
    PROBLEM_INTEGRATION_POINTS_OUT_OF_RANGE = "api.problem.integration_points_out_of_range",
        "the number of integration points through the thickness is {count}, but it must be \
         {min} to {max}",
        fix: "give a number of points such as {default}, the default";
    PROBLEM_HOURGLASS_COEFFICIENT_OUT_OF_RANGE =
        "api.problem.hourglass_coefficient_out_of_range",
        "{name} is {value}, but it must be greater than 0 and at most {max}",
        fix: "give a coefficient such as {default}, the default";
    PROBLEM_NO_OUTPUT_STATES = "api.problem.no_output_states",
        "the number of output states is 0, so the run would keep only its first and last \
         states",
        fix: "give at least 1, such as {default}, the default";

    // Names of fields, for the rules that several fields share.
    SIZE_WIDTH = "api.size.width", "the blank's width W";
    SIZE_HEIGHT = "api.size.height", "the blank's height H";
    SIZE_RADIUS = "api.size.radius", "the blank's radius R";
    SIZE_ELEMENT_SIZE = "api.size.element_size", "the element size h";
    HOURGLASS_MEMBRANE = "api.hourglass.membrane", "the membrane hourglass coefficient rm";
    HOURGLASS_BENDING = "api.hourglass.bending", "the bending hourglass coefficient rb";
    HOURGLASS_TRANSVERSE = "api.hourglass.transverse",
        "the transverse hourglass coefficient rw";
    NAME_AT_FIELD = "api.name.at_field", "the value at {field}";

    // The facade's own rules of a project.
    PROJECT_DENSITY_UNITS = "api.project.density_units",
        "the density ρ is {density} t/mm³, more than {limit} t/mm³, which no metal reaches: \
         it looks like a density in kg/m³",
        fix: "give the density in t/mm³: divide a value in kg/m³ by 1e12, so that steel's \
              7850 kg/m³ becomes 7.85e-9 t/mm³";
    PROJECT_STL_PATH_ABSOLUTE = "api.project.stl_path_absolute",
        "the STL file's path \"{file}\" is absolute, but a project names its files from the \
         project folder, so that the folder can be moved",
        fix: "copy the file into the project folder and give its path from there, such as \
              tools/punch.stl";
    PROJECT_STL_PATH_EMPTY = "api.project.stl_path_empty",
        "the tool's STL file has no path",
        fix: "give the STL file's path from the project folder, such as tools/punch.stl";
    PROJECT_STL_PATH_BACKSLASH = "api.project.stl_path_backslash",
        "the STL file's path \"{file}\" holds a backslash, but a project's paths have / \
         between folders, so that they work on every system",
        fix: "write the path with / between folders, such as tools/punch.stl";
    PROJECT_STL_PATH_PARENT = "api.project.stl_path_parent",
        "the STL file's path \"{file}\" goes up a folder with .., but a project's files lie \
         in the project folder, so that the folder can be moved",
        fix: "copy the file into the project folder and give its path from there, such as \
              tools/punch.stl";

    // The STL files (and formsim-geom's GeomError).
    STL_NOT_FOUND = "api.stl.not_found",
        "the STL file {file} does not exist",
        fix: "check the path, which starts from the project folder {folder}, or export the \
              tool's surface there";
    STL_UNREADABLE = "api.stl.unreadable",
        "cannot read the STL file {file}: {error}",
        fix: "check that it is a file, not a folder, and that FormSim may read it";
    STL_PARSE = "api.stl.parse",
        "line {line} of the STL file {file}: {message}",
        fix: "export the tool's surface again as STL, binary or ASCII";
    STL_NOT_FINITE = "api.stl.not_finite",
        "triangle {triangle} (counted from 0) of the STL file {file} has a coordinate that is \
         not a finite number",
        fix: "repair the tool's surface in the CAD program, or export it again";
    STL_INDEX_OUT_OF_RANGE = "api.stl.index_out_of_range",
        "triangle {triangle} (counted from 0) of the tool's mesh from {file} refers to a \
         vertex that does not exist",
        fix: "export the tool's surface again, and report this as a bug in FormSim if it \
              persists";
    STL_ZERO_AREA = "api.stl.zero_area",
        "triangle {triangle} (counted from 0) of the tool's mesh from {file} has zero area, \
         so it has no normal",
        fix: "export the tool's surface again, and report this as a bug in FormSim if it \
              persists";
    STL_EMPTY = "api.stl.empty",
        "the STL file {file} has no triangles, or only degenerate ones",
        fix: "export the tool's surface again";
    STL_NON_MANIFOLD = "api.stl.non_manifold",
        "the contact normal of the tool from {file} is not defined at the edges between the \
         vertices {edges}, each shared by three or more triangles (vertices counted from 0 \
         after welding)",
        fix: "repair the tool's surface so that every edge belongs to one or two triangles, \
              then export it again";
    STL_INCONSISTENT = "api.stl.inconsistent",
        "the orientation of the tool's surface from {file} flips at the edges between the \
         vertices {edges}, where two triangles run along an edge in the same direction \
         (vertices counted from 0 after welding)",
        fix: "orient the tool's faces consistently in the CAD program and export it again";
    STL_FOLDED = "api.stl.folded",
        "the tool's surface from {file} folds back on itself at {places}: the faces around \
         them point in opposite directions (a double-sided sheet or a fold of 180°), so \
         contact has no normal there (vertices counted from 0 after welding)",
        fix: "remove the doubled or folded faces from the tool's surface";
    STL_FOLD_EDGES = "api.stl.fold_edges", "the edges between the vertices {edges}";
    STL_FOLD_VERTICES = "api.stl.fold_vertices", "the vertices {vertices}";

    // Meshing the blank (formsim-mesh's MeshError) and its quality.
    MESH_INVALID_SIZE = "api.mesh.invalid_size",
        "{name} is {value} mm, but it must be a finite number greater than 0",
        fix: "correct {name}";
    MESH_TOO_MANY_NODES = "api.mesh.too_many_nodes",
        "the blank's mesh would have {nodes} nodes, more than the 4294967296 that FormSim can \
         number",
        fix: "use a larger element size";
    MESH_OUT_OF_MEMORY = "api.mesh.out_of_memory",
        "the blank's mesh would have {nodes} nodes and need {memory} GB for them and their \
         elements, more memory than this computer can give",
        fix: "use a larger element size";
    MESH_INVALID_ELEMENTS = "api.mesh.invalid_elements",
        "the number of inverted or non-convex elements in the blank's mesh is {count}; the \
         worst is element {element}",
        fix: "report this as a bug in FormSim, with the project file";

    // The results files (formsim-results' ResultsError and FileEnd).
    RESULTS_UNNAMED_FILE = "api.results.unnamed_file", "the file";
    RESULTS_ALREADY_EXISTS = "api.results.already_exists",
        "{file} exists already, and FormSim never overwrites results or states",
        fix: "write to a new file, or move the old one away first";
    RESULTS_CREATE = "api.results.create",
        "cannot create {file}: {error}",
        fix: "check that the folder exists and that FormSim may write there";
    RESULTS_THREAD = "api.results.thread",
        "cannot start the thread that writes the results: {error}",
        fix: "close other programs to free memory, then run again";
    RESULTS_WRITE_STORAGE_FULL = "api.results.write_storage_full",
        "writing {file} failed after {written} bytes, because the disk is full: {error}",
        fix: "free space on the disk, or write to another disk, then run again; the records \
              written before the failure stay readable";
    RESULTS_WRITE_TOO_LARGE = "api.results.write_too_large",
        "writing {file} failed after {written} bytes, because the file grew too large for \
         its file system: {error}",
        fix: "write to a disk whose file system takes files this large (FAT32 takes 4 GiB at \
              most), then run again; the records written before the failure stay readable";
    RESULTS_WRITE_DENIED = "api.results.write_denied",
        "writing {file} failed after {written} bytes, because FormSim may not write it: \
         {error}",
        fix: "check that FormSim may write to the folder and that the disk is not read-only, \
              then run again; the records written before the failure stay readable";
    RESULTS_WRITE_DISCONNECTED = "api.results.write_disconnected",
        "writing {file} failed after {written} bytes, because the disk or the network \
         drive went away: {error}",
        fix: "check that the disk or the network drive is still connected, then run again; \
              the records written before the failure stay readable";
    RESULTS_WRITE = "api.results.write",
        "writing {file} failed after {written} bytes: {error}",
        fix: "check the disk or the network drive that holds the file, then run again; the \
              records written before the failure stay readable";
    RESULTS_SYNC = "api.results.sync",
        "the operating system could not confirm that {file} reached the disk: {error}",
        fix: "every record was written, so once the disk or the network drive is back, open \
              the file again to check it";
    RESULTS_WRITER_PANICKED = "api.results.writer_panicked",
        "the thread that writes the results stopped unexpectedly; the records written \
         before stay readable",
        fix: "report this as a bug in FormSim";
    RESULTS_INVALID_RECORD = "api.results.invalid_record",
        "the {record} record does not fit the results file: {reason}",
        fix: "report this as a bug in FormSim";
    RESULTS_OPEN_NOT_FOUND = "api.results.open_not_found",
        "cannot open {file}: it does not exist",
        fix: "check the path, or run the project again";
    RESULTS_OPEN_DENIED = "api.results.open_denied",
        "cannot open {file}: {error}",
        fix: "check that it is a file, not a folder, and that FormSim may read it";
    RESULTS_OPEN = "api.results.open",
        "cannot open {file}: {error}",
        fix: "check that the file exists and that FormSim may read it";
    RESULTS_MAP = "api.results.map",
        "cannot map {file} into memory: {error}",
        fix: "check that it is a file, not a folder, and that FormSim may read it";
    RESULTS_INCOMPLETE = "api.results.incomplete",
        "{file} ends after {len} bytes, inside its {header}-byte header, so the run that \
         wrote it stopped at once",
        fix: "run the project again";
    RESULTS_NOT_FORMSIM = "api.results.not_formsim",
        "{file} is not a FormSim file: it starts with \"{found}\" where a FormSim file starts \
         with \"{magic}\"",
        fix: "open a .fsres or .fsstate file that FormSim wrote";
    RESULTS_UNSUPPORTED_VERSION = "api.results.unsupported_version",
        "{file} has format version {found}, but this FormSim reads version {supported} only",
        fix: "open it with the FormSim version that wrote it, or a newer one";
    RESULTS_WRONG_CONTENT = "api.results.wrong_content",
        "{file} holds {found}, not {expected}",
        fix: "choose a file that holds {expected}";
    CONTENT_RESULTS = "api.content.results", "results (.fsres)";
    CONTENT_BLANK_STATE = "api.content.blank_state", "a blank state (.fsstate)";
    CONTENT_UNKNOWN = "api.content.unknown",
        "content of kind {code}, which this FormSim does not know";
    RESULTS_CHANGED = "api.results.changed",
        "{file} has {bytes} bytes after its end, which FormSim did not write: another \
         program changed the file after FormSim closed it",
        fix: "the states are readable as FormSim wrote them; run the project again if the \
              file may have been changed elsewhere too";
    RESULTS_CUT = "api.results.cut",
        "{file} ends without its end record: the run that wrote it did not finish (it \
         crashed, was stopped, or still runs)",
        fix: "the states written are readable; run the project again for the rest";
    RESULTS_DAMAGED = "api.results.damaged",
        "{file} is damaged from byte {offset} on: {cause}",
        fix: "the states before that byte are readable; run the project again for the rest";
    RESULTS_END_UNKNOWN = "api.results.end_unknown",
        "{file} ends in a way that this FormSim does not know",
        fix: "open it with a newer FormSim";

    // The run's setup and its failures (formsim-explicit).
    RUN_IN_STEP = "api.run.in_step", "in step {step} (t = {time} s): {cause}";
    RUN_INVALID_STROKE = "api.run.invalid_stroke",
        "the stroke of S = {length} mm at V = {speed} mm/s with ramps of tr = {ramp} s is not \
         valid: {rule}",
        fix: "correct the tool's motion";
    STROKE_LENGTH_NOT_POSITIVE = "api.stroke.length_not_positive",
        "the stroke length S must be a finite number above 0";
    STROKE_SPEED_NOT_POSITIVE = "api.stroke.speed_not_positive",
        "the speed V must be a finite number above 0";
    STROKE_RAMP_NEGATIVE = "api.stroke.ramp_negative",
        "the ramp time tr must be a finite number of at least 0 (0 means no ramps)";
    STROKE_SHORTER_THAN_RAMPS = "api.stroke.shorter_than_ramps",
        "the stroke must be at least as long as its two ramps, S >= V·tr";
    STROKE_END_OUT_OF_RANGE = "api.stroke.end_out_of_range",
        "its end T = S/V + tr must be a finite number above 0";
    RUN_INVALID_AXIS = "api.run.invalid_axis",
        "the axis {axis} of a prescribed motion has no direction: its components must be \
         finite and not all zero",
        fix: "correct the tool's motion";
    RUN_INITIAL_PENETRATION = "api.run.initial_penetration",
        "the blank starts inside a tool, which penalty contact cannot resolve, so the run did \
         not start: {groups}",
        fix: "move the tools so that they start clear of the blank, and check that each \
              tool's normals point to the blank (flip_normals)";
    RUN_PENETRATION_BEHIND = "api.run.penetration_behind",
        "behind the surface of the tool \"{tool}\", the nodes {nodes} (gap down to {gap} mm, \
         below −t0/2 = {limit} mm)";
    RUN_PENETRATION_NEAR = "api.run.penetration_near",
        "within half the blank's thickness of the tool \"{tool}\", the nodes {nodes} (gap \
         down to {gap} mm, below −0.01 t0 = {limit} mm)";
    RUN_ELEMENT_TIME_STEP = "api.run.element_time_step",
        "element {element} got the time step {time_step} s, which is not a finite number \
         above 0: the simulation diverged",
        fix: "lower the time-step factor, and report it as a bug in FormSim if the model is \
              valid";
    RUN_TIME_STEP_COLLAPSE = "api.run.time_step_collapse",
        "the time step fell to {time_step} s, below 1 % of the first step ({first} s), at \
         element {element}: the element is collapsing",
        fix: "refine the mesh there or lower the tool speed";
    RUN_ACCELERATION = "api.run.acceleration",
        "node {node} got an acceleration that is not a finite number: the simulation \
         diverged",
        fix: "lower the time-step factor, and report it as a bug in FormSim if the model is \
              valid";
    RUN_BEYOND_TABLE = "api.run.beyond_table",
        "from step {step} (t = {time} s) on, the equivalent plastic strain at an integration \
         point of element {element} lies past the last point of the hardening table, where \
         FormSim continues the table's last segment (this warning is given once per run)",
        fix: "extend the table to larger strains";
    RUN_NO_THREADS = "api.run.no_threads",
        "the run was given 0 threads",
        fix: "give at least 1 thread";
    RUN_THREAD_POOL = "api.run.thread_pool",
        "cannot start the run's {threads} threads: {error}",
        fix: "close other programs to free memory, or give fewer threads, then run again";
    RUN_FOLDER = "api.run.folder",
        "cannot create the run folder {folder}: {error}",
        fix: "check that FormSim may write to the project folder and that the disk is not \
              full or read-only";

    // formsim-explicit's SetupError.
    SETUP_NO_ELEMENTS = "api.setup.no_elements",
        "the blank's mesh has no elements, so there is nothing to simulate",
        fix: "mesh the blank";
    SETUP_NODE_NOT_FINITE = "api.setup.node_not_finite",
        "node {node} of the blank has a coordinate that is not a finite number",
        fix: "correct the blank's position and size";
    SETUP_ELEMENT_NODE_OUT_OF_RANGE = "api.setup.element_node_out_of_range",
        "element {element} names node {node}, but the blank has {nodes} nodes",
        fix: "report this as a bug in FormSim, with the project file";
    SETUP_NODE_WITHOUT_ELEMENT = "api.setup.node_without_element",
        "node {node} belongs to no element, so it has no mass",
        fix: "report this as a bug in FormSim, with the project file";
    SETUP_ELEMENT_DEGENERATE = "api.setup.element_degenerate",
        "element {element} has no area at the start (its diagonals are parallel, or its side \
         from node 1 to node 2 has no length in its plane)",
        fix: "use a larger element size, and report this as a bug in FormSim if it persists";
    SETUP_ELEMENT_INVERTED = "api.setup.element_inverted",
        "element {element} is not convex at the start, or its sides cross: the Jacobian at \
         its corner {corner} (counted from 0) is {jacobian} mm²",
        fix: "report this as a bug in FormSim, with the project file";
    SETUP_ELEMENT_TIME_STEP = "api.setup.element_time_step",
        "element {element} has the time step {time_step} s at the start, which is not a \
         finite number above 0: the density and Young's modulus give a wave speed \
         c = √(E/(ρ(1 − ν²))) that is not finite",
        fix: "check their units: the density in t/mm³ and Young's modulus in MPa";
    SETUP_THICKNESS = "api.setup.thickness",
        "the blank's thickness t0 = {value} mm is not valid: it must be a finite number above \
         0",
        fix: "give the sheet's initial thickness in mm, such as 1.0";
    SETUP_DENSITY = "api.setup.density",
        "the density {value} t/mm³ is not valid: it must be a finite number above 0",
        fix: "give the density in t/mm³: steel's is 7.85e-9 t/mm³";
    SETUP_TIME_STEP_FACTOR = "api.setup.time_step_factor",
        "the time-step factor {value} is not valid: it must be above 0 and at most 1",
        fix: "give a factor such as {default}, the default";
    SETUP_END_TIME = "api.setup.end_time",
        "the end time {value} s is not valid: it must be a finite number above 0",
        fix: "give the end time in s";
    SETUP_OUTPUT_TIME = "api.setup.output_time",
        "output time {index} (counted from 0), {value} s, is not valid: it must be a finite \
         number from 0 to the end time, {end_time} s",
        fix: "report this as a bug in FormSim, with the project file";
    SETUP_CLAMP_OUT_OF_RANGE = "api.setup.clamp_out_of_range",
        "clamp {index} (counted from 0) names node {node}, but the blank has {nodes} nodes",
        fix: "report this as a bug in FormSim, with the project file";
    SETUP_TOOL_AXIS = "api.setup.tool_axis",
        "the axis {axis} of the tool \"{tool}\" has the length {length}, but it must be a \
         unit vector, of length 1 within 1e-12",
        fix: "report this as a bug in FormSim, with the project file";
    SETUP_FIRST_TIME_STEP = "api.setup.first_time_step",
        "the first time step, the time-step factor {factor} times the smallest element time \
         step {smallest} s, is {time_step} s, which is not a normal number above 0, so the \
         time would not advance",
        fix: "raise the time-step factor (the default is {default})";
    SETUP_INITIAL_VELOCITY_COUNT = "api.setup.initial_velocity_count",
        "the initial velocities have {found} entries for {nodes} nodes",
        fix: "report this as a bug in FormSim, with the project file";
    SETUP_INITIAL_VELOCITY = "api.setup.initial_velocity",
        "the initial velocity or angular velocity of node {node} has a component that is not \
         finite",
        fix: "report this as a bug in FormSim, with the project file";

    // formsim-element's ElementError.
    ELEMENT_INVALID_NIP = "api.element.invalid_nip",
        "{nip} integration points through the thickness are not valid: the element takes \
         {min} to {max}",
        fix: "give {min} to {max} points (the default is {default})";
    ELEMENT_INVALID_HOURGLASS = "api.element.invalid_hourglass",
        "the hourglass coefficient {name} = {value} is not valid: it must be finite and not \
         negative",
        fix: "give a coefficient such as {default}, the default";
    ELEMENT_DEGENERATE = "api.element.degenerate",
        "element {element} has collapsed (its diagonals are parallel, its side from node 1 \
         to node 2 has no length in the element's plane, or a coordinate is not finite): the \
         simulation diverged or the mesh folded",
        fix: "lower the time-step factor or refine the mesh there, and report it as a bug in \
              FormSim if the model is valid";
    ELEMENT_INVALID_CORNER = "api.element.invalid_corner",
        "element {element} is inverted or not convex: the Jacobian at its corner {corner} \
         (counted from 0) is {jacobian} mm², so the mesh is too distorted there",
        fix: "refine the mesh there or lower the tool speed";
    ELEMENT_AT_POINT = "api.element.at_point",
        "element {element}, integration point {point} (counted from 0, from the bottom): \
         {cause}";

    // formsim-material's MaterialError.
    MATERIAL_INVALID_ELASTIC = "api.material.invalid_elastic",
        "Young's modulus E = {e} MPa and Poisson's ratio ν = {nu} are not valid: E must be \
         positive and ν at least 0 and below 0.5, both finite",
        fix: "correct the elastic constants";
    MATERIAL_TOO_FEW_TABLE_POINTS = "api.material.too_few_table_points",
        "the hardening table needs at least 2 points, but it has {count}",
        fix: "give at least two points [ε̄p, σy], the first at ε̄p = 0";
    MATERIAL_INVALID_TABLE = "api.material.invalid_table",
        "point {index} (counted from 0) of the hardening table is not valid: {rule}",
        fix: "correct the hardening table";
    TABLE_FIRST_STRAIN_NOT_ZERO = "api.table.first_strain_not_zero",
        "the first plastic strain must be 0";
    TABLE_STRAIN_NOT_INCREASING = "api.table.strain_not_increasing",
        "the plastic strain must increase from point to point";
    TABLE_STRESS_NOT_POSITIVE = "api.table.stress_not_positive",
        "the yield stress must be positive";
    TABLE_STRESS_DECREASING = "api.table.stress_decreasing",
        "the yield stress must not decrease from point to point";
    TABLE_NOT_FINITE = "api.table.not_finite",
        "the plastic strain and the yield stress must be finite";
    MATERIAL_INVALID_SWIFT = "api.material.invalid_swift",
        "Swift hardening with K = {k} MPa, ε0 = {eps0} and n = {n} is not valid: K and ε0 \
         must be positive and n at least 0 and below 1, all finite",
        fix: "correct the parameters";
    MATERIAL_NOT_FINITE = "api.material.not_finite",
        "the material got a value that is not finite: the simulation diverged before this \
         step",
        fix: "lower the time-step factor, and report it as a bug in FormSim if the model is \
              valid";
    MATERIAL_NOT_CONVERGED = "api.material.not_converged",
        "the return mapping did not converge in 50 iterations",
        fix: "lower the time-step factor, and report it as a bug in FormSim if it persists";

    // formsim-contact's ContactError.
    CONTACT_CROSSING = "api.contact.crossing",
        "node {node} has passed through the surface of the tool \"{tool}\": its distance \
         from the surface along the surface's normal is {distance} mm, and penalty contact \
         cannot push it back",
        fix: "check that no two tools come closer to each other than the blank's thickness, \
              also at the ends of their strokes; if none does, make the blank's elements \
              smaller, which makes the contact stiffer";
    CONTACT_NOT_FINITE = "api.contact.not_finite",
        "node {node} has a position that is not a finite number: the simulation diverged",
        fix: "lower the time-step factor, and report it as a bug in FormSim if the model is \
              valid";

    // formsim-core's CoreError.
    CORE_ID_OVERFLOW = "api.core.id_overflow",
        "the {kind} index {index} does not fit in 32 bits (the largest is 4294967295)",
        fix: "use a larger element size; if the model is not that large, report this as a \
              bug in FormSim";
    CORE_NODE_OUT_OF_RANGE = "api.core.node_out_of_range",
        "slot {slot} names node {node}, but the mesh has {nodes} nodes",
        fix: "report this as a bug in FormSim, with the project file";

    // The run's log.
    LOG_RUN_STARTED = "api.log.run_started",
        "run started in {folder}: {elements} elements, {nodes} nodes, {threads} threads, end \
         time {end_time} s";
    LOG_RUN_COMPLETED = "api.log.run_completed",
        "run completed: {steps} steps to t = {time} s, {states} states in {file}";
    LOG_RUN_CANCELLED = "api.log.run_cancelled",
        "run cancelled after step {steps} at t = {time} s, {states} states in {file}";
    LOG_RUN_FAILED = "api.log.run_failed", "run failed: {diagnostic}";
}
