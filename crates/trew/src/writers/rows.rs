//! The rows `trew check` prints, one per rule and one per refused import,
//! and the `trew/rows/v1` writer that writes them as JSON.

use jiff::civil::Date;
use jiff::tz::TimeZone;
use serde::Serialize;

use crate::rule::Recorded;
use crate::{
    Code, ExtensionError, Outcome, Report, ReportWriter, Results, ReviewState, RuleResult, State,
};

#[cfg(test)]
mod tests;

/// How a run judged one rule, or one import it could not read, as `trew
/// check` prints it: failing rows first, then rows that cannot be read,
/// then stale ones, then current ones.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "cli", derive(schemars::JsonSchema, crumbkit::Row))]
#[non_exhaustive]
pub struct CheckRow {
    /// `failing`, `not_readable`, `stale` or `current`.
    #[cfg_attr(feature = "cli", row(column, problem_by = CheckRow::fails))]
    pub state: State,
    /// The rule's full name, such as `local/readme`, or the name of an
    /// import that supplied no rules.
    #[cfg_attr(feature = "cli", row(column, uncut))]
    pub rule: String,
    /// What the rule's checks run.
    #[cfg_attr(feature = "cli", row(long))]
    pub check: String,
    /// Why the row is not current, in one line.
    #[cfg_attr(feature = "cli", row(column, warning_by = CheckRow::warns))]
    pub detail: String,
    /// The last lines a failed check printed, or the lines to add to
    /// standards.toml for a stale review.
    #[cfg_attr(feature = "cli", row(children))]
    pub lines: Vec<String>,
}

impl CheckRow {
    /// Returns true when the row makes `trew check` exit with 1.
    #[must_use]
    pub const fn fails(&self) -> bool {
        self.state.fails()
    }

    /// Returns true when the row is a stale or missing review, which warns
    /// and never fails the run.
    #[must_use]
    pub fn warns(&self) -> bool {
        self.state == State::Stale
    }
}

/// Returns the rows of `results` on `today`, failing rows first.
#[must_use]
pub fn rows(results: &Results, today: Date) -> Vec<CheckRow> {
    let mut rows: Vec<CheckRow> = results
        .rules
        .iter()
        .map(|result| row(result, today))
        .chain(results.refused.iter().map(|refusal| CheckRow {
            state: State::NotReadable,
            rule: refusal.import.clone(),
            check: format!("import {}", refusal.import),
            detail: format!("{}: {}", refusal.code, refusal.message),
            lines: Vec::new(),
        }))
        .collect();
    rows.sort_by_key(|row| row.state);
    rows
}

/// Returns the row of `result`.
fn row(result: &RuleResult, today: Date) -> CheckRow {
    let (detail, lines) = match &result.outcome {
        Outcome::Pass | Outcome::Review(ReviewState::Current) => (String::new(), Vec::new()),
        Outcome::Fail { output } => {
            let mut lines = output.lines().map(str::to_owned);
            let first = lines
                .next()
                .unwrap_or_else(|| "the check failed".to_owned());
            (first, lines.collect())
        }
        Outcome::NotRun { code, message } => (format!("{code}: {message}"), Vec::new()),
        Outcome::Review(state @ (ReviewState::Stale | ReviewState::Never)) => {
            stale(result, *state, today)
        }
    };
    CheckRow {
        state: result.outcome.state(),
        rule: result.name(),
        check: result.checks.join("; "),
        detail,
        lines,
    }
}

/// Returns the detail of a stale or missing review, and the lines that
/// record a new one.
fn stale(result: &RuleResult, state: ReviewState, today: Date) -> (String, Vec<String>) {
    let Some(review) = &result.review else {
        let detail = if state == ReviewState::Never {
            "never reviewed"
        } else {
            "the review is out of date"
        };
        return (detail.to_owned(), Vec::new());
    };
    let detail = match &review.reviewed {
        Some(reviewed) => format!(
            "reviewed by {} on {}, more than {} days ago",
            reviewed.by, reviewed.on, review.max_age_days
        ),
        None => "never reviewed".to_owned(),
    };
    let lines = match review.recorded {
        Recorded::Entry => vec![
            "After a review, add to standards.toml:".to_owned(),
            "[[review]]".to_owned(),
            format!("rule = \"{}\"", result.name()),
            "by = \"<your name>\"".to_owned(),
            format!("on = {today}"),
        ],
        Recorded::Inline => vec![
            format!(
                "After a review, set in the [[rule]] with id = \"{}\":",
                result.id
            ),
            format!("reviewed = {{ by = \"<your name>\", on = {today} }}"),
        ],
    };
    (detail, lines)
}

/// Writes the rows of `trew check` as a JSON array, `trew/rows/v1`.
#[derive(Clone, Copy, Debug, Default)]
pub struct RowsWriter;

impl ReportWriter for RowsWriter {
    fn name(&self) -> &str {
        "trew/rows/v1"
    }

    fn write(&self, report: &Report<'_>) -> Result<Vec<u8>, ExtensionError> {
        let today = report
            .about
            .generated
            .to_zoned_datetime(TimeZone::UTC)
            .date();
        let mut bytes =
            serde_json::to_vec_pretty(&rows(report.results, today)).map_err(|error| {
                ExtensionError::new(Code::trew("reports", "write_failed"), error.to_string())
            })?;
        bytes.push(b'\n');
        Ok(bytes)
    }
}
