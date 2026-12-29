//! The summary that `trew report` prints above its rows: how many rules
//! there are and how many are in each state.

use std::fmt;

use schemars::JsonSchema;
use serde::Serialize;

use super::{ReportRow, State};

/// How many rules the report judged, and how many are in each state. The
/// text counts every rule, also those that the rows leave out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, JsonSchema)]
#[non_exhaustive]
pub struct ReportSummary {
    /// How many rules the report judged.
    pub rules: usize,
    /// The rules that pass, or whose review is in date.
    pub current: usize,
    /// The rules that a results file, a version pin or a word limit fails.
    pub failing: usize,
    /// The rules that could not be judged.
    pub not_readable: usize,
    /// The rules whose review is out of date, or that have none and no
    /// result.
    pub stale: usize,
    /// The rules of an adopted profile that nothing accounts for.
    pub not_reported: usize,
    /// The rules that `[[opt_out]]` names.
    pub opted_out: usize,
    /// The rules that `[[not_applicable]]` names, or whose profile no map
    /// adopts.
    pub not_applicable: usize,
}

impl ReportSummary {
    /// Returns the counts of `rows`.
    pub(crate) fn of(rows: &[ReportRow]) -> Self {
        let mut summary = Self {
            rules: rows.len(),
            ..Self::default()
        };
        for row in rows {
            *match row.state {
                State::Current => &mut summary.current,
                State::Failing => &mut summary.failing,
                State::NotReadable => &mut summary.not_readable,
                State::Stale => &mut summary.stale,
                State::NotReported => &mut summary.not_reported,
                State::OptedOut => &mut summary.opted_out,
                State::NotApplicable => &mut summary.not_applicable,
            } += 1;
        }
        summary
    }
}

/// Prints one line, such as `48 rules: 45 current, 2 failing, 1 not
/// reported`, which leaves out each state that no rule is in.
impl fmt::Display for ReportSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let noun = if self.rules == 1 { "rule" } else { "rules" };
        write!(f, "{} {noun}", self.rules)?;
        let counts = [
            (self.current, "current"),
            (self.failing, "failing"),
            (self.not_readable, "not readable"),
            (self.stale, "stale"),
            (self.not_reported, "not reported"),
            (self.opted_out, "opted out"),
            (self.not_applicable, "not applicable"),
        ];
        let mut separator = ": ";
        for (count, state) in counts.into_iter().filter(|(count, _)| *count > 0) {
            write!(f, "{separator}{count} {state}")?;
            separator = ", ";
        }
        Ok(())
    }
}
