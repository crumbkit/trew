//! trew's command line: `trew validate`, `trew list` and `trew report`,
//! built on crumbkit. `main.rs` reads the process's arguments, directory,
//! clock and environment once and calls [`run_from`].

pub mod codes;
mod commands;
mod failure;
mod rows;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{ArgAction, Args, Parser, Subcommand};
use crumbkit::commands::{COMMANDS_LIST, CommandsList};
use crumbkit::help::{Effects, Example, Help, Leaf};
use crumbkit::schemas::{SCHEMAS_LIST, SCHEMAS_SHOW, SchemasList, SchemasShow};
use crumbkit::{NoInput, Page, Tool, ViewFlags};

pub use self::codes::CODES;
pub use self::commands::{RuleLine, SizeLine, Validated};
use self::commands::{TREW_LIST, TREW_REPORT, TREW_VALIDATE};
pub use self::failure::CliError;
pub use self::rows::{LimitedFile, ReportRow, RowLimit, State, UncountedFile};

#[cfg(test)]
mod tests;

/// Lint a repository's standards.toml and turn its scripts' results into a
/// compliance report.
#[derive(Debug, Parser)]
#[command(name = "trew", version)]
pub struct Cli {
    /// The command to run.
    #[command(subcommand)]
    resource: Resource,

    /// The flags that choose how the result prints.
    #[command(flatten)]
    view: ViewFlags,

    /// The flag that tells trew that nobody can answer a question.
    #[command(flatten)]
    no_input: NoInput,
}

/// trew's commands.
#[derive(Debug, Subcommand)]
enum Resource {
    /// Lint standards.toml and the files it adopts, running nothing.
    Validate,
    /// List each declared rule and how it is checked.
    List(ListArgs),
    /// Turn results files into one row per rule, failing rows first, and
    /// write the compliance report.
    Report(ReportArgs),
    /// Explore trew's commands.
    Commands {
        /// What to do with the commands.
        #[command(subcommand)]
        command: CommandsCommand,
    },
    /// Explore the JSON documents that trew prints.
    Schemas {
        /// What to do with the documents.
        #[command(subcommand)]
        command: SchemasCommand,
    },
}

/// The arguments of `trew list`.
#[derive(Debug, Args)]
struct ListArgs {
    /// How many rules to print.
    #[command(flatten)]
    page: Page<100>,
}

/// The arguments of `trew report`.
#[derive(Debug, Args)]
struct ReportArgs {
    /// A trew/results/v1 file that a script wrote. Repeat --results, or
    /// separate the files with commas, to read several.
    #[arg(long = "results", value_name = "FILE", value_delimiter = ',', action = ArgAction::Append)]
    results: Vec<PathBuf>,

    /// Also write the trew/compliance-report/v1 document to this file, replacing it
    /// only once the whole report is ready.
    #[arg(long, value_name = "FILE")]
    out: Option<PathBuf>,

    /// Exit with 1 when a rule is failing or not_readable, after printing
    /// the rows and writing --out. A stale rule does not change the exit
    /// code.
    #[arg(long)]
    gate: bool,
}

/// The commands for trew's own commands.
#[derive(Debug, Subcommand)]
enum CommandsCommand {
    /// List a branch of trew's commands with their arguments, examples and columns.
    List(CommandsList),
}

/// The commands for the JSON documents that trew prints.
#[derive(Debug, Subcommand)]
enum SchemasCommand {
    /// List the JSON documents that trew prints, with a description of each.
    List(SchemasList),
    /// Print the JSON Schema of each document.
    Show(SchemasShow),
}

/// trew's tool record: `validate`, `list` and `report` as verbs of the
/// root, and the examples, effects and document of each command. A refused
/// command line exits with 2, and every other failure with 1.
pub const TOOL: Tool = Tool::new().help(
    Help::new()
        .root_verbs(
            &["validate", "list", "report"],
            "trew reads one repository, so its verbs act on the standards.toml in the directory it runs in.",
        )
        .leaves(&[
            Leaf::new(&["validate"])
                .examples(&[Example::new(&[], "Lint standards.toml and the files it adopts")])
                .effects(Effects::read_only())
                .document(TREW_VALIDATE),
            Leaf::new(&["list"])
                .examples(&[Example::new(&[], "List each rule and how it is checked")])
                .effects(Effects::read_only())
                .document(TREW_LIST),
            Leaf::new(&["report"])
                .examples(&[
                    Example::new(
                        &["--results", "results.json"],
                        "Print one row per rule from a script's results, failing rows first",
                    ),
                    Example::new(
                        &["--results", "results.json", "--out", "compliance.json"],
                        "Also write the trew/compliance-report/v1 document that compliance-site builds its page from",
                    ),
                    Example::new(
                        &["--results", "results.json", "--gate"],
                        "Exit with 1 when a rule is failing or not_readable, as a pull request check does",
                    ),
                ])
                .effects(Effects::additive().idempotent())
                .document(TREW_REPORT),
            Leaf::new(&["commands", "list"])
                .examples(&[Example::new(&[], "List every command")])
                .effects(Effects::read_only())
                .document(COMMANDS_LIST),
            Leaf::new(&["schemas", "list"])
                .examples(&[Example::new(&[], "List every document that trew prints")])
                .effects(Effects::read_only())
                .document(SCHEMAS_LIST),
            Leaf::new(&["schemas", "show"])
                .examples(&[Example::new(
                    &["trew/report/v2"],
                    "Print the JSON Schema of the rows that trew report prints",
                )])
                .effects(Effects::read_only())
                .document(SCHEMAS_SHOW),
        ]),
);

/// What a run of the command line reads from its process: the directory it
/// started in, the time, and the environment.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Environment {
    /// The directory trew started in, the repository's root.
    pub dir: PathBuf,
    /// When the run began.
    pub now: jiff::Timestamp,
    /// The process environment.
    pub vars: Vec<(OsString, OsString)>,
}

impl Environment {
    /// Returns the environment of a run in `dir` at `now` with `vars`.
    #[must_use]
    pub fn new(dir: &Path, now: jiff::Timestamp, vars: Vec<(OsString, OsString)>) -> Self {
        Self {
            dir: dir.to_path_buf(),
            now,
            vars,
        }
    }

    /// Returns the value of the variable `name`, when it is set and is
    /// UTF-8.
    fn var(&self, name: &str) -> Option<&str> {
        self.vars
            .iter()
            .find(|(key, _)| key == name)
            .and_then(|(_, value)| value.to_str())
    }
}

/// Runs trew's command line on `args`, whose first item is the program's
/// name, in `environment`, and returns the exit code: 0 when the command
/// did its work, 1 when an input is refused, the report cannot be written or
/// `trew report --gate` finds a failing or unreadable rule, and 2 when the command line itself is refused.
#[must_use = "the exit code reports how the run ended, so return it from main"]
pub fn run_from<I, T>(args: I, environment: &Environment) -> ExitCode
where
    I: IntoIterator<Item = T>,
    T: Into<OsString>,
{
    let (cli, mut run) = match crumbkit::parse_from::<Cli>(&TOOL, args) {
        Ok(parsed) => parsed,
        Err(stop) => return stop.exit_code(),
    };
    let _ = (&cli.view, &cli.no_input);
    let json = run.is_json();
    match cli.resource {
        Resource::Validate => {
            let result = commands::validate(environment).map_err(|error| error.shown(json));
            crumbkit::finish(run, TREW_VALIDATE, result)
        }
        Resource::List(args) => {
            let result =
                commands::list(&args, environment, json).map_err(|error| error.shown(json));
            crumbkit::finish(run, TREW_LIST, result)
        }
        Resource::Report(args) => {
            let result =
                commands::report(&args, environment, json).map_err(|error| error.shown(json));
            crumbkit::finish(run, TREW_REPORT, result)
        }
        Resource::Commands {
            command: CommandsCommand::List(args),
        } => {
            let result = crumbkit::commands::list(&mut run, &TOOL, &args);
            crumbkit::finish(run, COMMANDS_LIST, result)
        }
        Resource::Schemas { command } => match command {
            SchemasCommand::List(args) => {
                let result = crumbkit::schemas::list(&mut run, &TOOL, &args);
                crumbkit::finish(run, SCHEMAS_LIST, result)
            }
            SchemasCommand::Show(args) => {
                let result = crumbkit::schemas::show(&mut run, &TOOL, &args);
                crumbkit::finish(run, SCHEMAS_SHOW, result)
            }
        },
    }
}
