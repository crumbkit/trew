//! The rows `trew report` prints: one per rule, failing rows first.

use jiff::civil::Date;
use schemars::JsonSchema;
use serde::Serialize;
use trew::__private::escaped;
use trew::{Basis, Counted, DeclaredBy, Judged, Outcome, REVIEW_WARN_DAYS, Verdict};

mod limit;
mod summary;
#[cfg(test)]
mod tests;

pub use self::limit::{LimitedFile, RowLimit, UncountedFile};
pub use self::summary::ReportSummary;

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
    /// A results file, a version pin or a word limit says the rule fails.
    Failing,
    /// The rule could not be judged.
    NotReadable,
    /// The rule's review is out of date, or it has none and no result.
    Stale,
    /// Nothing accounts for a rule of an adopted profile.
    NotReported,
    /// The rule passes, or its review is in date.
    Current,
    /// `[[opt_out]]` names the rule.
    OptedOut,
    /// `[[not_applicable]]` names the rule, or no map adopts its profile.
    NotApplicable,
}

/// One rule as `trew report` prints it. `--json` prints every field, so a
/// rule with a word limit has its `limit` there without `--full`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema, crumbkit::Row)]
#[non_exhaustive]
#[row(whole)]
pub struct ReportRow {
    /// The rule's state. With --gate, a `failing` or `not_readable` row
    /// exits with 1.
    #[row(column, problem_by = ReportRow::stops)]
    pub state: State,
    /// The rule's full name, such as `local/readme`.
    #[row(column, uncut)]
    pub rule: String,
    /// How the rule is checked, as standards.toml says.
    #[row(long)]
    pub check: String,
    /// Why the row is not current, that its review ends soon or is dated
    /// after today, or the words that the first file of its word limit
    /// holds, in one line of at most 200 characters.
    #[row(column, warning_by = ReportRow::warns)]
    pub detail: String,
    /// The last lines a failure's output holds, each cut to 200
    /// characters, the lines to add to standards.toml after a review, or
    /// for a word limit the other files over it and each limit that the
    /// repository replaces, with its reason.
    #[row(children)]
    pub lines: Vec<String>,
    /// The days until the rule's review goes out of date, for a review in
    /// date.
    pub days_left: Option<i64>,
    /// The rule's word limit and what it counted. It is absent for a rule
    /// without a word limit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<RowLimit>,
    /// True when the rule is current and still needs attention, from the
    /// judgement rather than from the detail, which is for display only.
    #[serde(skip)]
    #[schemars(skip)]
    warning: bool,
    /// True when the run is gated, so that a row that fails ends it with 1.
    #[serde(skip)]
    #[schemars(skip)]
    gated: bool,
}

impl ReportRow {
    /// Returns true when the rule fails or could not be judged.
    #[must_use]
    pub const fn fails(&self) -> bool {
        matches!(self.state, State::Failing | State::NotReadable)
    }

    /// Returns true when the row makes the command exit with 1: the run is
    /// gated and the row fails.
    #[must_use]
    pub const fn stops(&self) -> bool {
        self.gated && self.fails()
    }

    /// Returns true when the row is current and still needs attention:
    /// its review has at most 14 days left or is dated after today. A row
    /// that is not current is named by its state instead.
    #[must_use]
    pub const fn warns(&self) -> bool {
        self.warning
    }

    /// Returns true when the text lists the row without `--all`: the rule
    /// is not current, opted out or not applicable, or it is current and
    /// [`ReportRow::warns`].
    #[must_use]
    pub const fn needs_attention(&self) -> bool {
        match self.state {
            State::Current => self.warning,
            State::OptedOut | State::NotApplicable => false,
            State::Failing | State::NotReadable | State::Stale | State::NotReported => true,
        }
    }
}

/// Returns the rows of `judged` on `today`, failing rows first, and of the
/// current rows those that warn first. When the run is `gated`, each row that
/// fails makes the command exit with 1. The rows of the `json` document hold
/// each text as it is, and those of the text output show its control and
/// invisible characters escaped.
#[must_use]
pub(crate) fn rows(judged: &[Judged], today: Date, gated: bool, json: bool) -> Vec<ReportRow> {
    let mut rows: Vec<ReportRow> = judged
        .iter()
        .map(|rule| {
            let mut row = row(rule, today, gated, json);
            if !json {
                for text in [&mut row.check, &mut row.detail]
                    .into_iter()
                    .chain(&mut row.lines)
                {
                    *text = escaped(text).into_owned();
                }
            }
            row
        })
        .collect();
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

/// Returns `line` as lines of at most [`LINE_CHARS`] characters, broken
/// between words, so that a long reason prints whole. A longer word keeps a
/// line of its own.
fn wrapped(line: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in line.split(' ') {
        match lines.last_mut() {
            Some(last) if last.chars().count() + 1 + word.chars().count() <= LINE_CHARS => {
                last.push(' ');
                last.push_str(word);
            }
            Some(_) | None => lines.push(word.to_owned()),
        }
    }
    lines
}

/// Returns the detail and the lines of a rule whose word limit counted its
/// files.
fn counted_text(counted: &Counted, json: bool) -> (String, Vec<String>) {
    let mut lines = if json {
        split(&counted.to_string())
    } else {
        counted.lines()
    }
    .into_iter();
    let detail = lines.next().unwrap_or_default();
    (detail, lines.flat_map(|line| wrapped(&line)).collect())
}

/// Returns the lines of `text`.
fn split(text: &str) -> Vec<String> {
    text.lines().map(str::to_owned).collect()
}

/// Returns the row of `rule` in a run that is `gated` or not. The `json`
/// document splits what trew wrote about a rule at every line feed, also
/// one in a path, and the text output keeps each of trew's lines whole.
fn row(rule: &Judged, today: Date, gated: bool, json: bool) -> ReportRow {
    let state = match rule.verdict {
        Verdict::Over => State::Failing,
        Verdict::Unreadable => State::NotReadable,
        Verdict::Stale | Verdict::NoRun => State::Stale,
        Verdict::NotReported => State::NotReported,
        Verdict::Within => State::Current,
        Verdict::OptedOut => State::OptedOut,
        Verdict::NotApplicable => State::NotApplicable,
        // A verdict a later trew adds shows as stale until this match names
        // it, since stale asks the reader to look again.
        _ => State::Stale,
    };
    let (detail, lines, days_left) = match &rule.basis {
        Basis::Result(Outcome::Pass | Outcome::Fail { .. })
            if let Some(counted) = &rule.counted =>
        {
            let (detail, lines) = counted_text(counted, json);
            (detail, lines, None)
        }
        Basis::Result(Outcome::Pass) => (String::new(), Vec::new(), None),
        Basis::Result(Outcome::Fail { output }) => {
            let mut lines = if json || rule.lines.is_empty() {
                split(output)
            } else {
                rule.lines.clone()
            };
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
        Basis::Declared(declaration) => {
            let by = if declaration.by == DeclaredBy::Profile {
                "trew"
            } else {
                "standards.toml"
            };
            let mut lines = vec![format!("Declared by {by}.")];
            lines.extend(declaration.link.iter().map(|link| format!("Link: {link}")));
            (declaration.reason.clone(), lines, None)
        }
        // A repository can have dozens of rules nothing accounts for, so
        // each prints on one line and the note says once what to do.
        Basis::Unaccounted => (
            "no binding, [[opt_out]] or [[not_applicable]] entry names it".to_owned(),
            Vec::new(),
            None,
        ),
        _ => (String::new(), Vec::new(), None),
    };
    let warning = state == State::Current && (rule.review_ends_soon() || rule.review_after_today());
    ReportRow {
        state,
        rule: rule.name(),
        check: rule.check.clone().unwrap_or_else(|| {
            if rule.verdict.is_unbound() {
                "no binding measures it".to_owned()
            } else {
                "supplied by a results file".to_owned()
            }
        }),
        detail: cut(detail),
        lines: lines.into_iter().map(cut).collect(),
        days_left,
        limit: RowLimit::of(rule),
        warning,
        gated,
    }
}
