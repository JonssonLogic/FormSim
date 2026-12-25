//! The command line's grammar, through clap's builder API (ADR-0003):
//! `formsim run <PROJECT> [--threads <N>] [--quiet]`, `formsim --version` and `formsim --help`.

use std::ffi::OsString;
use std::num::NonZeroUsize;
use std::path::PathBuf;

use formsim_api::strings::cli;

/// What the command line asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Command {
    /// `formsim run`: run a project.
    Run(RunArgs),
}

/// The arguments of `formsim run`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RunArgs {
    /// The project folder or the project file, as given.
    pub(crate) project: PathBuf,
    /// The number of threads that `--threads` gives, or `None` without it: then the run has
    /// as many threads as the machine runs at once (`RunOptions::default()`).
    pub(crate) threads: Option<NonZeroUsize>,
    /// Whether `--quiet` was given.
    pub(crate) quiet: bool,
}

/// The command line, built with clap's builder API, so that every description comes from the
/// CLI section of the string table through [`text`](crate::output::text) (R-UX-04):
///
/// - The command: `clap::Command::new("formsim")`, with
///   - `bin_name("formsim")`, so that the usage line names `formsim` on every system, also
///     where the program's file is `formsim.exe`;
///   - `version(env!("CARGO_PKG_VERSION"))`, so that `--version` and `-V` print
///     `formsim <version>` and a newline, as FS-009's tests expect;
///   - `about` [`cli::ABOUT`];
///   - `subcommand_required(true)` and `arg_required_else_help(true)`, so that no arguments
///     are a usage error, with status 2 and the help on stderr.
///
///   The version is not propagated to the subcommand: `formsim run -V` is a usage error.
/// - The subcommand `clap::Command::new("run")`, `about` [`cli::RUN_ABOUT`], with:
///   - the positional argument `project`: required, parsed as a `PathBuf`, so that a path
///     that is not valid Unicode is accepted; `value_name` [`cli::VALUE_PROJECT`]; `help`
///     [`cli::ARG_PROJECT`];
///   - the option `--threads`, without a short form: parsed as a `NonZeroUsize`, so that 0, a
///     negative number and a word are usage errors; `value_name` [`cli::VALUE_THREADS`];
///     `help` [`cli::ARG_THREADS`];
///   - the flag `--quiet`, without a short form (`ArgAction::SetTrue`): `help`
///     [`cli::ARG_QUIET`].
///
/// clap adds `--help` and `-h` to both commands, `--version` and `-V` to `formsim`, and the
/// subcommand `help`. Their descriptions, the usage line, the help's headings and clap's parse
/// errors are clap's own texts, which stay English in M1 (FS-108's exemption from R-UX-04).
pub(crate) fn command() -> clap::Command {
    use crate::output::text;

    let run = clap::Command::new("run")
        .about(text(cli::RUN_ABOUT, &[]))
        .arg(
            clap::Arg::new("project")
                .value_name(text(cli::VALUE_PROJECT, &[]))
                .help(text(cli::ARG_PROJECT, &[]))
                .required(true)
                .value_parser(clap::value_parser!(PathBuf)),
        )
        .arg(
            clap::Arg::new("threads")
                .long("threads")
                .value_name(text(cli::VALUE_THREADS, &[]))
                .help(text(cli::ARG_THREADS, &[]))
                .value_parser(clap::value_parser!(NonZeroUsize)),
        )
        .arg(
            clap::Arg::new("quiet")
                .long("quiet")
                .help(text(cli::ARG_QUIET, &[]))
                .action(clap::ArgAction::SetTrue),
        );
    clap::Command::new("formsim")
        .bin_name("formsim")
        .version(env!("CARGO_PKG_VERSION"))
        .about(text(cli::ABOUT, &[]))
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(run)
}

/// Parses `args`, the program's name first, as [`command`] defines them: [`Command::Run`] with
/// its arguments, or clap's error. clap also reports `--help` and `--version` as errors
/// (`ErrorKind::DisplayHelp` and `ErrorKind::DisplayVersion`), whose messages
/// [`crate::cli`] writes, with their exit codes.
///
/// clap stops at `--version` or `-V`: `formsim --version extra`, `formsim -V --version` and
/// `formsim --version` followed by an argument that is not valid Unicode print the version.
pub(crate) fn parse<I, T>(args: I) -> Result<Command, clap::Error>
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let matches = command().try_get_matches_from(args)?;
    let Some(("run", run)) = matches.subcommand() else {
        unreachable!("clap requires a subcommand, and run is the only one");
    };
    Ok(Command::Run(RunArgs {
        project: run
            .get_one::<PathBuf>("project")
            .cloned()
            .expect("clap requires <PROJECT>"),
        threads: run.get_one::<NonZeroUsize>("threads").copied(),
        quiet: run.get_flag("quiet"),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `text` with every run of whitespace, newlines and indentation too, made one space, so
    /// that a check does not depend on where clap wraps a long description.
    fn words(text: &str) -> String {
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    fn run_args(project: &str, threads: Option<usize>, quiet: bool) -> Command {
        Command::Run(RunArgs {
            project: PathBuf::from(project),
            threads: threads.map(|n| NonZeroUsize::new(n).expect("a number above 0")),
            quiet,
        })
    }

    #[test]
    fn run_takes_a_project_and_its_options_in_any_order() {
        let parsed = |args: &[&str]| parse(args.iter().copied()).expect("a valid command line");
        assert_eq!(
            parsed(&["formsim", "run", "dome"]),
            run_args("dome", None, false)
        );
        assert_eq!(
            parsed(&[
                "formsim",
                "run",
                "dome/formsim-project.json",
                "--threads",
                "3"
            ]),
            run_args("dome/formsim-project.json", Some(3), false)
        );
        assert_eq!(
            parsed(&["formsim", "run", "--quiet", "--threads", "12", "dome"]),
            run_args("dome", Some(12), true)
        );
        assert_eq!(
            parsed(&["formsim", "run", "dome", "--threads=1", "--quiet"]),
            run_args("dome", Some(1), true)
        );
    }

    /// An argument that is not valid Unicode: a lone surrogate on Windows, a lone 0xFF byte on
    /// Unix.
    fn non_unicode_argument() -> OsString {
        #[cfg(windows)]
        {
            std::os::windows::ffi::OsStringExt::from_wide(&[0xD800])
        }
        #[cfg(unix)]
        {
            std::os::unix::ffi::OsStringExt::from_vec(vec![0xFF])
        }
    }

    #[test]
    fn a_project_path_that_is_not_valid_unicode_is_kept_as_it_is() {
        let project = non_unicode_argument();
        let args = [
            OsString::from("formsim"),
            OsString::from("run"),
            project.clone(),
        ];
        assert_eq!(
            parse(args).expect("a valid command line"),
            Command::Run(RunArgs {
                project: PathBuf::from(project),
                threads: None,
                quiet: false,
            })
        );
    }

    #[test]
    fn usage_errors_have_exit_code_2_and_go_to_stderr() {
        for args in [
            &["formsim"][..],
            &["formsim", "run"],
            &["formsim", "-v"],
            &["formsim", "run", "-V"],
            &["formsim", "run", "dome", "--threads", "0"],
            &["formsim", "run", "dome", "--threads", "-2"],
            &["formsim", "run", "dome", "--threads", "x"],
            &["formsim", "run", "dome", "--threads"],
            // The options have no short forms.
            &["formsim", "run", "dome", "-q"],
            &["formsim", "run", "dome", "-t", "3"],
            &["formsim", "run", "dome", "extra"],
            &["formsim", "simulate", "dome"],
        ] {
            let error = parse(args.iter().copied()).expect_err(&args.join(" "));
            assert_eq!(error.exit_code(), 2, "{}: {error}", args.join(" "));
            assert!(error.use_stderr(), "{}", args.join(" "));
        }
    }

    #[test]
    fn help_and_version_have_exit_code_0_and_go_to_stdout() {
        for (args, kind) in [
            (
                &["formsim", "--help"][..],
                clap::error::ErrorKind::DisplayHelp,
            ),
            (&["formsim", "-h"], clap::error::ErrorKind::DisplayHelp),
            (
                &["formsim", "run", "--help"],
                clap::error::ErrorKind::DisplayHelp,
            ),
            (
                &["formsim", "--version"],
                clap::error::ErrorKind::DisplayVersion,
            ),
            (&["formsim", "-V"], clap::error::ErrorKind::DisplayVersion),
            (
                &["formsim", "--version", "extra"],
                clap::error::ErrorKind::DisplayVersion,
            ),
            (
                &["formsim", "-V", "--version"],
                clap::error::ErrorKind::DisplayVersion,
            ),
        ] {
            let error = parse(args.iter().copied()).expect_err(&args.join(" "));
            assert_eq!(error.kind(), kind, "{}", args.join(" "));
            assert_eq!(error.exit_code(), 0, "{}", args.join(" "));
            assert!(!error.use_stderr(), "{}", args.join(" "));
        }
        let version = parse(["formsim", "--version"]).expect_err("the version");
        assert_eq!(
            version.render().to_string(),
            format!("formsim {}\n", env!("CARGO_PKG_VERSION"))
        );
    }

    #[test]
    fn the_help_shows_the_descriptions_of_the_string_table() {
        let mut command = command();
        let help = words(&command.render_long_help().to_string());
        for entry in [cli::ABOUT, cli::RUN_ABOUT] {
            assert!(help.contains(&words(entry.text)), "{}: {help}", entry.id);
        }
        assert!(help.contains("formsim"), "{help}");
        let run = command
            .find_subcommand_mut("run")
            .expect("the subcommand run");
        let help = words(&run.render_long_help().to_string());
        for entry in [
            cli::RUN_ABOUT,
            cli::ARG_PROJECT,
            cli::ARG_THREADS,
            cli::ARG_QUIET,
        ] {
            assert!(help.contains(&words(entry.text)), "{}: {help}", entry.id);
        }
        // The values' names, in the usage line and in the options' list.
        assert!(
            help.contains(&format!("<{}>", cli::VALUE_PROJECT.text)),
            "{help}"
        );
        assert!(
            help.contains(&format!("--threads <{}>", cli::VALUE_THREADS.text)),
            "{help}"
        );
        assert!(help.contains("--quiet"), "{help}");
        // The usage line names the program `formsim`, whatever the program's file is called:
        // without a name of its own, clap takes the file's name from the first argument.
        let help = parse([r"C:\FormSim\bin\formsim.exe", "run", "--help"])
            .expect_err("the help")
            .render()
            .to_string();
        assert!(words(&help).contains("formsim run"), "{help}");
        assert!(!help.contains("formsim.exe"), "{help}");
    }
}
