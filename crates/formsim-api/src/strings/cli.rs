//! The CLI section: the strings of `formsim-cli`, whose IDs start with `cli.` (FS-108).
//!
//! `formsim-cli` renders them with [`Entry::render`](super::Entry::render) and
//! [`Entry::render_fix`](super::Entry::render_fix); every line it prints comes from here, apart
//! from clap's own texts (the usage line, the help's headings and the parse errors, an
//! exemption from R-UX-04 in M1) and the values filled in. Each entry is a public constant,
//! written as the API section writes its entries:
//!
//! ```text
//! NAME = "cli.id", "text with {placeholders}", fix: "the fix of a diagnostic";
//! ```
//!
//! The run's figures in the progress and summary lines (the times and the balance error) are
//! rounded to 4 significant digits before they are written in the shortest form: an exception
//! to ADR-0011's rule that numbers are written in the shortest form that reads back as the
//! same f64, which the diagnostics keep.

section! {
    pub,

    // The help, through clap's builder API: the command's and the options' descriptions, and
    // the names of the values in the usage line.
    ABOUT = "cli.about",
        "FormSim's command line: runs sheet-metal forming simulations of JSON project files";
    RUN_ABOUT = "cli.run.about",
        "Run a project: check it, mesh the blank, run the forming operation, and write the \
         results and the log into a new run folder, runs/<timestamp>/ in the project folder";
    ARG_PROJECT = "cli.arg.project",
        "The project folder, which holds formsim-project.json, or the project file";
    VALUE_PROJECT = "cli.value.project", "PROJECT";
    ARG_THREADS = "cli.arg.threads",
        "The number of threads, at least 1 [default: as many as the machine runs at once]";
    VALUE_THREADS = "cli.value.threads", "N";
    ARG_QUIET = "cli.arg.quiet",
        "Print only errors on stderr, with no progress, warnings or summary; stdout still \
         names the run folder";

    // How a diagnostic, or an error of the command line's own, is shown: its first line, then
    // the file it concerns, if it names one, on a line of its own.
    ERROR = "cli.error", "error [{id}]: {message}";
    WARNING = "cli.warning", "warning [{id}]: {message}";
    IN_FILE = "cli.in_file", "in {file}";
    IN_FILE_LINE = "cli.in_file.line", "in {file}, line {line}";
    IN_FILE_LINE_COLUMN = "cli.in_file.line_column", "in {file}, line {line}, column {column}";
    MESSAGE = "cli.message", "{cause}. Fix: {fix}";

    // The run.
    PROGRESS = "cli.progress", "t = {time} s of {end_time} s ({percent} %)";
    COMPLETED = "cli.run.completed",
        "completed: {steps} steps to t = {time} s, {states} states, largest energy balance \
         error {balance} %";
    CANCELLED = "cli.run.cancelled",
        "cancelled after step {steps} at t = {time} s, {states} states";
    LOG_CREATE = "cli.log.create",
        "cannot create the log file {file}: {error}",
        fix: "check that FormSim may write to the run folder and that the disk is not full";

    // A run folder whose path cannot be written to stdout, so that no run starts (FS-280).
    FOLDER_WRITE = "cli.folder.write",
        "cannot write the run folder's path {folder} to stdout: {error}",
        fix: "let stdout go to a terminal, to a file that can be written or to a program that \
              reads it, and run the project again";
    // A log file that could not be written in full, a warning at the end of the run (FS-287).
    LOG_WRITE = "cli.log.write",
        "the log file {file} is incomplete: writing to it failed: {error}",
        fix: "check that the disk has free space and that FormSim may write to the run folder; \
              the results and the exit status do not depend on the log";
    // A panic inside the run, which is a bug in FormSim (FS-288).
    RUN_PANIC = "cli.run.panic",
        "the run stopped at an internal error in FormSim: {message}",
        fix: "report it as a bug in FormSim, with the log file {file}; the results file is \
              readable up to the last state written";
    RUN_PANIC_NO_MESSAGE = "cli.run.panic.no_message", "a panic without a message";
}
