//! trew documents the standards a repository declares in `standards.toml`,
//! lints that document, and turns the results a team's own scripts write
//! into a compliance report.
//!
//! standards.toml (`trew/standards/v3`) names the repository and the
//! standards set, adopts files such as `acme-standards.toml` with the
//! index of their standard, writes rules
//! of its own, records reviews, declares the groups whose rules a results
//! file supplies, the suites whose cases it judges and the CI jobs whose
//! results judge rules and cases, and names where plans, ADRs and docs
//! live. A rule's
//! `check` is text: trew never runs it.
//!
//! - [`read`] reads and lints standards.toml into [`Standards`], and
//!   [`parse`] does the same from standards.toml's text.
//! - [`read_results`] reads `trew/results/v1` files into [`Supplied`], and
//!   [`Supplied::add_document`] reads one from bytes. [`Found::new`] and
//!   [`Supplied::new`] build results a caller already holds.
//! - [`results_from_needs`] turns the result of each CI job, as GitHub
//!   Actions gives it in `needs`, into a result for each rule and case
//!   that the job's [`Job`] judges.
//! - [`ci_cost`] and [`read_ci_cost`] read an export of GitHub Actions
//!   job records and count what each check cost in runner time and how
//!   often it alone caught a failure, as [`CiCost`]. [`ci_minutes`] reads
//!   the same records and adds up each pull request commit's test minutes.
//! - [`judge_pins`] judges each rule that has a version [`Pin`] against
//!   the repository's files, and gives its result. [`judge_limits`] does
//!   the same for each rule that has a word [`Limit`],
//!   [`judge_dependabot`] for each rule that has a [`Dependabot`] check,
//!   and [`judge_secrets`] for each rule that has a [`Secrets`] check.
//! - [`judge`] gives each rule its [`Verdict`]: from a result when one
//!   names it, otherwise from its newest review, and for a rule of an
//!   adopted standard that no binding measures ([`Unbound`]) from what
//!   accounts for it.
//! - [`judge_suites`] gives each suite its [`SuiteOutcome`] from its cases'
//!   results.
//! - [`trew_compliance_report_v1`] writes the `trew/compliance-report/v1` document that
//!   compliance-site builds its page from, and [`write_report`] replaces a
//!   file with it in one rename. The deprecated [`rules_report_v3`] writes
//!   the earlier `rules/report/v3`.
//! - [`standards_schema`], [`index_schema`], [`results_schema`] and
//!   [`secrets_schema`] describe the files trew reads.
//!
//! The library reads no clock and no environment variable; the `trew`
//! command in the `trew-cli` crate passes them in.
//!
//! # The report is bytes
//!
//! [`trew_compliance_report_v1`] returns the report as JSON bytes, and those bytes
//! are the API: their shape is `schemas/trew-compliance-report-v1.schema.json`, which
//! is Board's `rules/report/v3` schema, copied at a pinned commit, with the
//! results and fields trew adds. trew keeps no typed report, and a reader
//! that wants types parses the bytes into its own. [`Judged`] is the typed result before the report:
//! sorting by [`Verdict`] puts the worst measured rules first, and the
//! rules that no binding measures after them.

#![cfg_attr(test, allow(clippy::disallowed_methods, reason = "BASE-5: test code"))]

mod characters;
mod ci_cost;
mod ci_minutes;
mod code;
mod dependabot;
mod files;
mod git;
mod jobs;
mod judge;
mod limit;
mod pin;
mod report;
mod results;
mod rule;
mod schemas;
mod secrets;
mod standards;
mod suites;

pub use self::ci_cost::{
    CI_JOBS_MAX_BYTES, CheckCost, CiCost, CiJobsError, CostOptions, ci_cost, read_ci_cost,
};
pub use self::ci_minutes::{
    CiMinutes, CommitMinutes, MEDIAN_COMMITS, MinutesOptions, ci_minutes, read_ci_minutes,
};
pub use self::code::{Code, InvalidCode};
pub use self::dependabot::{Dependabot, judge_dependabot};
pub use self::jobs::{Job, NeedsError, read_needs, results_from_needs};
pub use self::judge::{Basis, Judged, REVIEW_WARN_DAYS, Verdict, judge};
pub use self::limit::{Counted, CountedFile, Limit, Uncounted, judge_limits};
pub use self::pin::{Pin, judge_pins};
#[expect(deprecated, reason = "the library still offers rules/report/v3")]
pub use self::report::rules_report_v3;
pub use self::report::{About, SourceRun, trew_compliance_report_v1};
pub use self::results::{
    Found, LargeFile, Outcome, RESULTS_MAX_BYTES, RESULTS_SCHEMA, RESULTS_WARN_BYTES, ResultsError,
    Supplied, read_results,
};
pub use self::rule::{
    DEFAULT_MAX_AGE_DAYS, Declaration, DeclaredBy, Group, MAX_AGE_DAYS_CAP, Reviewed, Rule, Stance,
    Unbound,
};
pub use self::schemas::{index_schema, results_schema, secrets_schema, standards_schema};
pub use self::secrets::{Secrets, judge_secrets};
pub use self::standards::{
    LAYOUT_WARN_PERCENT, LOCAL_GROUP, Layout, PinnedStandard, STANDARDS_FILE, STANDARDS_SCHEMA,
    STARTER, SizeWarning, Standards, StandardsError, StandardsWarning, parse, read, size_warnings,
};
pub use self::suites::{JudgedSuite, Suite, SuiteOutcome, judge_suites};

/// The escape of the `trew` command's text. It is not part of the library's
/// public API, and any release may change it.
#[doc(hidden)]
pub mod __private {
    pub use crate::characters::escaped;
}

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
