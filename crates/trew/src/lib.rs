//! trew checks a repository against the standards it declares in
//! `standards.toml` and writes a compliance report.
//!
//! standards.toml (`trew/standards/v1`) names the repository and the
//! standards set, adopts files such as `rust-standards.toml`, writes rules
//! of its own, and imports rules that another tool judges. trew runs each
//! rule's checks and writes the `rules/report/v3` document that
//! compliance-site builds its page from.
//!
//! A team adapts trew through four traits, which a [`Registry`] holds:
//!
//! - [`Format`] reads a declaration or adoption file into rules.
//! - [`RuleSource`] supplies rules with outcomes at run time.
//! - [`CheckKind`] runs one kind of check and returns an [`Outcome`].
//! - [`ReportWriter`] turns the results into an output.
//!
//! [`Registry::builtin`] holds trew's own, and a team's binary adds its own
//! and passes the registry to `cli::run`, behind the default `cli`
//! feature. Without the CLI, [`read`] reads the declarations and [`run`]
//! runs them.

mod check;
mod checks;
mod code;
mod error;
mod files;
mod format;
mod formats;
mod git;
mod outcome;
mod process;
mod registry;
mod report;
mod results;
mod rule;
mod run;
mod source;
mod sources;
mod standards;
mod writers;

#[cfg(feature = "cli")]
pub mod cli;

pub use toml;

pub use self::check::{CheckContext, CheckKind, DEFAULT_TIMEOUT};
pub use self::checks::{CommandCheck, ReviewCheck};
pub use self::code::{Code, InvalidCode};
pub use self::error::ExtensionError;
pub use self::format::{AdoptedFile, Format};
pub use self::formats::Adoption;
pub use self::outcome::{Outcome, ReviewState, State};
pub use self::registry::{Duplicate, Registry, Sort};
pub use self::report::{About, Report, ReportWriter, SourceRun};
pub use self::results::{Group, Refusal, Results, RuleResult};
pub use self::rule::{Check, DEFAULT_MAX_AGE_DAYS, Recorded, Review, Reviewed, Rule};
pub use self::run::{RunOptions, run};
pub use self::source::{Import, RuleSource, SourceContext, SourcedRule};
pub use self::sources::{CommandImport, RESULTS_SCHEMA};
pub use self::standards::{
    Declarations, LOCAL_GROUP, STANDARDS_FILE, STANDARDS_SCHEMA, STARTER, StandardsError, read,
};
pub use self::writers::{CheckRow, RowsWriter, RulesReportV3, rows};

/// Replaces the file at `path` with `bytes` through a temporary file, a
/// sync and a rename, so a run killed before the rename leaves the
/// previous file.
///
/// # Errors
///
/// Returns an error that names the step that failed and carries the
/// operating system's error. A failure before the rename leaves `path`
/// unchanged.
pub fn write_report(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    files::write_atomically(path, bytes).map_err(std::io::Error::from)
}
