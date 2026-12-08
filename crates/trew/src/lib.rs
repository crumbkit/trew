//! trew documents the standards a repository declares in `standards.toml`,
//! lints that document, and turns the results a team's own scripts write
//! into a compliance report.
//!
//! standards.toml (`trew/standards/v1`) names the repository and the
//! standards set, adopts files such as `acme-standards.toml` with the
//! index of their standard, writes rules
//! of its own, records reviews, declares the groups whose rules a results
//! file supplies and the suites whose cases it judges, and names where
//! plans, ADRs and docs live. A rule's
//! `check` is text: trew never runs it.
//!
//! - [`read`] reads and lints standards.toml into [`Standards`], and
//!   [`parse`] does the same from standards.toml's text.
//! - [`read_results`] reads `trew/results/v1` files into [`Supplied`], and
//!   [`Supplied::add_document`] reads one from bytes. [`Found::new`] and
//!   [`Supplied::new`] build results a caller already holds.
//! - [`judge_pins`] judges each rule that has a version [`Pin`] against
//!   the repository's files, and gives its result. [`judge_limits`] does
//!   the same for each rule that has a word [`Limit`].
//! - [`judge`] gives each rule its [`Verdict`]: from a result when one
//!   names it, and otherwise from its newest review.
//! - [`judge_suites`] gives each suite its [`SuiteOutcome`] from its cases'
//!   results.
//! - [`rules_report_v3`] writes the `rules/report/v3` document that
//!   compliance-site builds its page from, and [`write_report`] replaces a
//!   file with it in one rename.
//! - [`standards_schema`], [`index_schema`] and [`results_schema`]
//!   describe the files trew reads.
//!
//! The library reads no clock and no environment variable; the `trew`
//! command in the `trew-cli` crate passes them in.
//!
//! # The report is bytes
//!
//! [`rules_report_v3`] returns the report as JSON bytes, and those bytes
//! are the API: their shape is the `rules/report/v3` schema, which
//! `schemas/rules-report-v3.schema.json` copies at a pinned commit. trew
//! keeps no typed report, because the schema belongs to the program that
//! defines `rules/report/v3`, and a reader that wants types parses the
//! bytes into its own. [`Judged`] is the typed result before the report:
//! sorting by [`Verdict`] puts the worst rules first.

mod code;
mod files;
mod git;
mod judge;
mod limit;
mod pin;
mod report;
mod results;
mod rule;
mod schemas;
mod standards;
mod suites;

pub use self::code::{Code, InvalidCode};
pub use self::judge::{Basis, Judged, REVIEW_WARN_DAYS, Verdict, judge};
pub use self::limit::{Counted, CountedFile, Limit, Uncounted, judge_limits};
pub use self::pin::{Pin, judge_pins};
pub use self::report::{About, SourceRun, rules_report_v3};
pub use self::results::{
    Found, LargeFile, Outcome, RESULTS_MAX_BYTES, RESULTS_SCHEMA, RESULTS_WARN_BYTES, ResultsError,
    Supplied, read_results,
};
pub use self::rule::{DEFAULT_MAX_AGE_DAYS, Group, MAX_AGE_DAYS_CAP, Reviewed, Rule};
pub use self::schemas::{index_schema, results_schema, standards_schema};
pub use self::standards::{
    LAYOUT_WARN_PERCENT, LOCAL_GROUP, Layout, STANDARDS_FILE, STANDARDS_SCHEMA, STARTER,
    SizeWarning, Standards, StandardsError, StandardsWarning, parse, read, size_warnings,
};
pub use self::suites::{JudgedSuite, Suite, SuiteOutcome, judge_suites};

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
