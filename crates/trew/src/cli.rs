//! trew's command line, behind the `cli` feature: `trew check`, `trew list`
//! and `trew validate`, built on crumbkit. A team's own binary is one call
//! with its own registry:
//!
//! ```no_run
//! fn main() -> std::process::ExitCode {
//!     trew::cli::run(trew::Registry::builtin())
//! }
//! ```

mod codes;
mod commands;
mod failure;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use crumbkit::commands::{COMMANDS_LIST, CommandsList};
use crumbkit::help::{Effects, Example, Help, Leaf};
use crumbkit::schemas::{SCHEMAS_LIST, SCHEMAS_SHOW, SchemasList, SchemasShow};
use crumbkit::tool::{Exit, Failures};
use crumbkit::{NoInput, Page, Tool, ViewFlags};

pub use self::codes::CODES;
pub use self::commands::{RuleLine, Validated};
use self::commands::{TREW_CHECK, TREW_LIST, TREW_VALIDATE};
pub use self::failure::CliError;
use crate::Registry;

#[cfg(test)]
mod tests;

/// Check a repository against the standards it declares in standards.toml.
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
    /// Run every rule's checks and print one row per rule, failing rows
    /// first.
    Check(CheckArgs),
    /// List each rule and what its checks run, running nothing.
    List(ListArgs),
    /// Read standards.toml and the files it adopts, running nothing.
    Validate,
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

/// The arguments of `trew check`.
#[derive(Debug, Args)]
struct CheckArgs {
    /// Also write the report to this file, replacing it only once the run
    /// is done. With --rule, the report holds only that rule.
    #[arg(long, value_name = "FILE")]
    out: Option<PathBuf>,

    /// The writer of the report that --out writes.
    #[arg(long, value_name = "NAME", default_value = "rules/report/v3")]
    format: String,

    /// Run only this rule, such as local/readme.
    #[arg(long, value_name = "NAME")]
    rule: Option<String>,
}

/// The arguments of `trew list`.
#[derive(Debug, Args)]
struct ListArgs {
    /// How many rules to print.
    #[command(flatten)]
    page: Page<100>,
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

/// trew's tool record: `check`, `list` and `validate` as verbs of the root,
/// the examples, effects and document of each command, and exit 2 for
/// declarations that cannot be read.
pub const TOOL: Tool = Tool::new()
    .failures(Failures::new().exits(&[Exit::new(
        2,
        "standards.toml, or a file it adopts, cannot be read, so nothing ran.",
    )
    .failures(codes::STANDARDS)]))
    .help(
        Help::new()
            .root_verbs(
                &["check", "list", "validate"],
                "trew checks one repository, so its verbs act on the standards.toml in the directory it runs in.",
            )
            .leaves(&[
                Leaf::new(&["check"])
                    .examples(&[
                        Example::new(&[], "Run every rule's checks and print one row per rule"),
                        Example::new(
                            &["--out", "compliance.json"],
                            "Also write the rules/report/v3 document that compliance-site builds its page from",
                        ),
                        Example::new(&["--rule", "local/readme"], "Run one rule"),
                    ])
                    .effects(Effects::additive().idempotent().open_world())
                    .document(TREW_CHECK),
                Leaf::new(&["list"])
                    .examples(&[Example::new(&[], "List each rule and what its checks run")])
                    .effects(Effects::read_only())
                    .document(TREW_LIST),
                Leaf::new(&["validate"])
                    .examples(&[Example::new(&[], "Read standards.toml and the files it adopts")])
                    .effects(Effects::read_only())
                    .document(TREW_VALIDATE),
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
                        &["trew/check/v1"],
                        "Print the JSON Schema of the rows that trew check prints",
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

/// Runs trew's command line with `registry`, reading the process's
/// arguments, directory, clock and environment once, and returns the exit
/// code: 0 when no check fails, 1 when one fails, and 2 when the
/// declarations cannot be read.
///
/// It first installs crumbkit-process's signal forwarder, so when the
/// process receives SIGINT, SIGTERM or SIGHUP, the running check's process
/// group is stopped before trew ends as the signal would end it.
/// [`run_from`] installs nothing; a binary that calls it directly calls
/// `crumbkit_process::forward::install` itself when it wants the same.
#[must_use = "the exit code reports how the run ended, so return it from main"]
pub fn run(registry: Registry) -> ExitCode {
    // When the forwarder cannot start, trew still runs: a signal then ends
    // trew and leaves the running check to its own timeout.
    #[cfg(unix)]
    let _: std::io::Result<()> = crumbkit_process::forward::install();
    #[expect(
        clippy::disallowed_methods,
        reason = "BASE-6: cli.rs is the entry point, which reads the environment once"
    )]
    let vars: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    #[expect(
        clippy::disallowed_methods,
        reason = "BASE-6: cli.rs is the entry point, which reads the directory once"
    )]
    let dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    #[expect(
        clippy::disallowed_methods,
        reason = "BASE-5: cli.rs is the entry point, which reads the clock once"
    )]
    let now = jiff::Timestamp::now();
    run_from(
        registry,
        std::env::args_os(),
        &Environment::new(&dir, now, vars),
    )
}

/// Runs trew's command line with `registry` on `args`, whose first item is
/// the program's name, in `environment`, and returns the exit code as
/// [`run`] does.
#[must_use = "the exit code reports how the run ended, so return it from main"]
pub fn run_from<I, T>(registry: Registry, args: I, environment: &Environment) -> ExitCode
where
    I: IntoIterator<Item = T>,
    T: Into<OsString>,
{
    let (cli, mut run) = match crumbkit::parse_from::<Cli>(&TOOL, args) {
        Ok(parsed) => parsed,
        Err(stop) => return stop.exit_code(),
    };
    let _ = (&cli.view, &cli.no_input);
    match cli.resource {
        Resource::Check(args) => {
            let result = commands::check(&registry, &args, environment);
            crumbkit::finish(run, TREW_CHECK, result)
        }
        Resource::List(args) => {
            let result = commands::list(&registry, &args, environment);
            crumbkit::finish(run, TREW_LIST, result)
        }
        Resource::Validate => {
            let result = commands::validate(&registry, environment);
            crumbkit::finish(run, TREW_VALIDATE, result)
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
