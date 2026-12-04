//! trew documents the standards a repository declares in `standards.toml`,
//! lints that document, and turns the results a team's own scripts write
//! into a compliance report.
//!
//! standards.toml (`trew/standards/v1`) names the repository and the
//! standards set, adopts files such as `rust-standards.toml`, writes rules
//! of its own, records reviews, declares the groups whose rules a results
//! file supplies, and names where plans, ADRs and docs live. A rule's
//! `check` is text: trew never runs it.
//!
//! - [`read`] reads and lints standards.toml into [`Standards`].
//! - [`read_results`] reads `trew/results/v1` files into [`Supplied`].
//! - [`judge`] gives each rule its [`Verdict`]: from a result when one
//!   names it, and otherwise from its newest review.
//! - [`rules_report_v3`] writes the `rules/report/v3` document that
//!   compliance-site builds its page from, and [`write_report`] replaces a
//!   file with it in one rename.
//! - [`standards_schema`] and [`results_schema`] describe the two files
//!   trew reads.
//!
//! The library reads no clock and no environment variable; the `trew`
//! command in the `trew-cli` crate passes them in.

mod code;
mod files;
mod git;
mod judge;
mod report;
mod results;
mod rule;
mod schemas;
mod standards;

pub use self::code::{Code, InvalidCode};
pub use self::judge::{Basis, Judged, REVIEW_WARN_DAYS, Verdict, judge};
pub use self::report::{About, SourceRun, rules_report_v3};
pub use self::results::{
    Found, LargeFile, Outcome, RESULTS_MAX_BYTES, RESULTS_SCHEMA, RESULTS_WARN_BYTES, ResultsError,
    Supplied, read_results,
};
pub use self::rule::{DEFAULT_MAX_AGE_DAYS, Group, Reviewed, Rule};
pub use self::schemas::{results_schema, standards_schema};
pub use self::standards::{
    LAYOUT_WARN_PERCENT, LOCAL_GROUP, Layout, STANDARDS_FILE, STANDARDS_SCHEMA, STARTER,
    SizeWarning, Standards, StandardsError, read, size_warnings,
};

/// Replaces the file at `path` with `bytes` through a temporary file, a
/// sync and a rename, so a run killed before the rename, or a write that
/// fails, leaves the previous file.
///
/// # Errors
///
/// Returns an error that names the step that failed and carries the
/// operating system's error. A failure before the rename leaves `path`
/// unchanged.
pub fn write_report(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    files::write_atomically(path, bytes).map_err(std::io::Error::from)
}
