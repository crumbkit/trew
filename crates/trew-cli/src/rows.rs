//! The rows `trew report` prints: one per rule, failing rows first.

use jiff::civil::Date;
use schemars::JsonSchema;
use serde::Serialize;
use trew::{Basis, Judged, Outcome, REVIEW_WARN_DAYS, Verdict};

#[cfg(test)]
mod tests;

/// The most lines of a failure's output that a row shows.
const OUTPUT_LINES: usize = 20;

/// The most characters a row's detail or one of its lines shows, so a huge
/// line of a failure's output cannot fill the output budget and hide the
/// row itself.
pub(crate) const LINE_CHARS: usize = 200;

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
    /// `failing`, `not_readable`, `stale` or `current`. No state fails
    /// the run, which exits with 0 once the report is written; a caller
    /// that gates on the rules reads this field.
    #[row(column, warning_by = ReportRow::warns)]
    pub state: State,
    /// The rule's full name, such as `local/readme`.
    #[row(column, uncut)]
    pub rule: String,
    /// How the rule is checked, as standards.toml says.
    #[row(long)]
    pub check: String,
    /// Why the row is not current, or that its review ends soon or is
    /// dated after today, in one line of at most 200 characters.
    #[row(column)]
    pub detail: String,
    /// The last lines a failure's output holds, each cut to 200
    /// characters, or the lines to add to standards.toml after a review.
    #[row(children)]
    pub lines: Vec<String>,
    /// The days until the rule's review goes out of date, for a review in
    /// date.
    pub days_left: Option<i64>,
    /// True when the rule is current and still needs attention, from the
    /// judgement rather than from the detail, which is for display only.
    #[serde(skip)]
    #[schemars(skip)]
    warning: bool,
}

impl ReportRow {
    /// Returns true when a results file says the rule fails or could not
    /// be judged.
    #[must_use]
    pub const fn fails(&self) -> bool {
        matches!(self.state, State::Failing | State::NotReadable)
    }

    /// Returns true when the row is current and still needs attention:
    /// its review has at most 14 days left or is dated after today. A row
    /// that is not current is named by its state instead.
    #[must_use]
    pub const fn warns(&self) -> bool {
        self.warning
    }
}

/// Returns the rows of `judged` on `today`, failing rows first, and of the
/// current rows those that warn first.
#[must_use]
pub(crate) fn rows(judged: &[Judged], today: Date) -> Vec<ReportRow> {
    let mut rows: Vec<ReportRow> = judged.iter().map(|rule| row(rule, today)).collect();
    rows.sort_by_key(|row| (row.state, !row.warns()));
    rows
}

/// Returns `line` cut to [`LINE_CHARS`] characters, with a marker that says
/// how many it left out.
fn cut(line: String) -> String {
    let count = line.chars().count();
    if count <= LINE_CHARS {
        return line;
    }
    let kept: String = line.chars().take(LINE_CHARS).collect();
    format!("{kept}… ({} more characters)", count - LINE_CHARS)
}

/// Returns the row of `rule`.
fn row(rule: &Judged, today: Date) -> ReportRow {
    let state = match rule.verdict {
        Verdict::Over => State::Failing,
        Verdict::Unreadable => State::NotReadable,
        Verdict::Stale | Verdict::NoRun => State::Stale,
        Verdict::Within => State::Current,
        // A verdict a later trew adds shows as stale until this match names
        // it, since stale asks the reader to look again.
        _ => State::Stale,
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
            after_today,
        } => {
            let detail = match (rule.verdict, reviewed, days_left) {
                (_, Some(reviewed), _) if *after_today => format!(
                    "reviewed by {} on {}, a date after today; correct the date in standards.toml",
                    reviewed.by, reviewed.on
                ),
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
            let lines = if detail.is_empty() || *after_today {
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
    let warning = state == State::Current && (rule.review_ends_soon() || rule.review_after_today());
    ReportRow {
        state,
        rule: rule.name(),
        check: rule
            .check
            .clone()
            .unwrap_or_else(|| "supplied by a results file".to_owned()),
        detail: cut(detail),
        lines: lines.into_iter().map(cut).collect(),
        days_left,
        warning,
    }
}
