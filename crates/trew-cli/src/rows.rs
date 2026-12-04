//! The rows `trew report` prints: one per rule, failing rows first.

use jiff::civil::Date;
use schemars::JsonSchema;
use serde::Serialize;
use trew::{Basis, Judged, Outcome, REVIEW_WARN_DAYS, Verdict};

#[cfg(test)]
mod tests;

/// The most lines of a failure's output that a row shows.
const OUTPUT_LINES: usize = 20;

/// How a rule shows on the compliance page, worst first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// A results file says the rule fails: `over` in the report.
    Failing,
    /// A results file says the rule could not be judged: `unreadable`.
    NotReadable,
    /// The rule's review is out of date, or nobody has reviewed it and no
    /// results file names it: `stale` or `no_run`.
    Stale,
    /// A results file says the rule passes, or its review is in date:
    /// `within`.
    Current,
}

/// One rule as `trew report` prints it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema, crumbkit::Row)]
#[non_exhaustive]
pub struct ReportRow {
    /// `failing`, `not_readable`, `stale` or `current`. A row that is not
    /// current warns; no row fails the run, which exits with 0 once the
    /// report is written.
    #[row(column, warning_by = ReportRow::warns)]
    pub state: State,
    /// The rule's full name, such as `local/readme`.
    #[row(column, uncut)]
    pub rule: String,
    /// How the rule is checked, as standards.toml says.
    #[row(long)]
    pub check: String,
    /// Why the row is not current, or that its review ends soon, in one
    /// line.
    #[row(column)]
    pub detail: String,
    /// The last lines a failure's output holds, or the lines to add to
    /// standards.toml after a review.
    #[row(children)]
    pub lines: Vec<String>,
    /// The days until the rule's review goes out of date, for a review in
    /// date.
    pub days_left: Option<i64>,
}

impl ReportRow {
    /// Returns true when a results file says the rule fails or could not
    /// be judged.
    #[must_use]
    pub const fn fails(&self) -> bool {
        matches!(self.state, State::Failing | State::NotReadable)
    }

    /// Returns true when the row is not current, or its review is in date
    /// with at most 14 days left. A warning never fails the run.
    #[must_use]
    pub fn warns(&self) -> bool {
        self.state != State::Current || self.days_left.is_some_and(|days| days <= REVIEW_WARN_DAYS)
    }
}

/// Returns the rows of `judged` on `today`, failing rows first.
#[must_use]
pub(crate) fn rows(judged: &[Judged], today: Date) -> Vec<ReportRow> {
    let mut rows: Vec<ReportRow> = judged.iter().map(|rule| row(rule, today)).collect();
    rows.sort_by_key(|row| row.state);
    rows
}

/// Returns the row of `rule`.
fn row(rule: &Judged, today: Date) -> ReportRow {
    let state = match rule.verdict {
        Verdict::Over => State::Failing,
        Verdict::Unreadable => State::NotReadable,
        Verdict::Stale | Verdict::NoRun => State::Stale,
        Verdict::Within => State::Current,
    };
    let (detail, lines, days_left) = match &rule.basis {
        Basis::Result(Outcome::Pass) => (String::new(), Vec::new(), None),
        Basis::Result(Outcome::Fail { output }) => {
            let mut lines: Vec<String> = output.lines().map(str::to_owned).collect();
            let detail = if lines.is_empty() {
                "the results file says the rule fails".to_owned()
            } else {
                lines.remove(0)
            };
            let skip = lines.len().saturating_sub(OUTPUT_LINES);
            (detail, lines.split_off(skip), None)
        }
        Basis::Result(Outcome::NotRun { code, message }) => {
            (format!("{code}: {message}"), Vec::new(), None)
        }
        Basis::Result(_) => (String::new(), Vec::new(), None),
        Basis::Review {
            reviewed,
            max_age_days,
            days_left,
        } => {
            let detail = match (rule.verdict, reviewed, days_left) {
                (Verdict::Stale, Some(reviewed), _) => format!(
                    "reviewed by {} on {}, more than {max_age_days} days ago",
                    reviewed.by, reviewed.on
                ),
                (Verdict::NoRun, _, _) => "never reviewed, and no results file names it".to_owned(),
                (_, Some(reviewed), Some(days)) if *days <= REVIEW_WARN_DAYS => format!(
                    "reviewed by {} on {}; {days} days left before it goes stale",
                    reviewed.by, reviewed.on
                ),
                _ => String::new(),
            };
            let lines = if detail.is_empty() {
                Vec::new()
            } else {
                vec![
                    "After a review, add to standards.toml:".to_owned(),
                    "[[review]]".to_owned(),
                    format!("rule = \"{}\"", rule.name()),
                    "by = \"<your name>\"".to_owned(),
                    format!("on = {today}"),
                ]
            };
            (detail, lines, *days_left)
        }
        _ => (String::new(), Vec::new(), None),
    };
    ReportRow {
        state,
        rule: rule.name(),
        check: rule
            .check
            .clone()
            .unwrap_or_else(|| "supplied by a results file".to_owned()),
        detail,
        lines,
        days_left,
    }
}
