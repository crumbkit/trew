//! [`judge`], which gives each rule its [`Verdict`]: from a results file
//! when one names the rule, otherwise from the rule's newest review, and
//! for a rule no binding measures from what accounts for it.

use jiff::civil::Date;

use crate::{Code, Counted, Declaration, Outcome, Reviewed, Stance, Standards, Supplied};

#[cfg(test)]
mod tests;

/// The days left on a review at which a row warns. The next step is a new
/// review.
pub const REVIEW_WARN_DAYS: i64 = 14;

/// What the report says about one rule. The verdicts a results file or a
/// review gives come first, worst first, and the verdicts of a rule that no
/// binding measures come after them, in the order they were added. A later
/// release may add a verdict at the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Verdict {
    /// A results file says the rule fails.
    Over,
    /// A results file says the rule could not be judged.
    Unreadable,
    /// No results file names the rule, and its newest review is older than
    /// its maximum age.
    Stale,
    /// No results file names the rule, and nobody has reviewed it.
    NoRun,
    /// A results file says the rule passes, or its newest review is in
    /// date.
    Within,
    /// standards.toml's `[[opt_out]]` names the rule.
    OptedOut,
    /// standards.toml's `[[not_applicable]]` names the rule, or it is in a
    /// profile that the map does not adopt.
    NotApplicable,
    /// The rule is in a profile that the map adopts, and no binding, opt-out
    /// or not-applicable entry names it.
    NotReported,
}

/// What a verdict rests on.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Basis {
    /// A results file named the rule.
    Result(Outcome),
    /// No results file named the rule, so its newest review decides.
    Review {
        /// The newest review, or `None` when nobody has reviewed the rule.
        reviewed: Option<Reviewed>,
        /// The most days the review stays in date.
        max_age_days: u32,
        /// The days until the review goes out of date, for a review in
        /// date.
        days_left: Option<i64>,
        /// Whether the review is dated after the day of the judgement,
        /// which is most likely a typing mistake and keeps it in date too
        /// long. The rule is judged as the date says, and the row warns.
        after_today: bool,
    },
    /// No binding measures the rule, and a declaration says why: an entry
    /// of standards.toml, or a profile that the map does not adopt.
    Declared(Declaration),
    /// No binding measures the rule, and nothing accounts for it.
    Unaccounted,
}

/// One rule with its verdict.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Judged {
    /// The rule's group.
    pub group: String,
    /// The rule's id within its group.
    pub id: String,
    /// The concern group the rule also belongs to, as [`crate::Rule`]'s
    /// `concern` says; `None` for a rule a results file supplies.
    pub concern: Option<String>,
    /// What the rule requires, or empty for a rule that no binding
    /// measures, whose text trew does not hold.
    pub text: String,
    /// How the rule is checked, as standards.toml says, or `None` for a
    /// rule of a `[[group]]` and a rule that no binding measures.
    pub check: Option<String>,
    /// What the report says.
    pub verdict: Verdict,
    /// What the verdict rests on.
    pub basis: Basis,
    /// The files that the rule's word limit counted, or `None` for a rule
    /// without a limit.
    pub counted: Option<Counted>,
    /// The lines of a failure's output that trew wrote itself, as
    /// [`crate::Found`]'s `lines` says.
    pub lines: Vec<String>,
}

impl Verdict {
    /// Returns the `result` that a `trew/compliance-report/v1` rule holds.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Over => "over",
            Self::Unreadable => "unreadable",
            Self::Stale => "stale",
            Self::NotReported => "not_reported",
            Self::NoRun => "no_run",
            Self::Within => "within",
            Self::OptedOut => "opted_out",
            Self::NotApplicable => "not_applicable",
        }
    }

    /// Returns true for a verdict of a rule that no binding measures:
    /// `NotReported`, `OptedOut` and `NotApplicable`, which
    /// `rules/report/v3` cannot write.
    #[must_use]
    pub const fn is_unbound(self) -> bool {
        matches!(
            self,
            Self::NotReported | Self::OptedOut | Self::NotApplicable
        )
    }
}

impl Judged {
    /// Returns the rule's full name, `<group>/<id>`.
    #[must_use]
    pub fn name(&self) -> String {
        format!("{}/{}", self.group, self.id)
    }

    /// Returns the failure code of a rule that could not be judged.
    #[must_use]
    pub const fn code(&self) -> Option<&Code> {
        match &self.basis {
            Basis::Result(Outcome::NotRun { code, .. }) => Some(code),
            Basis::Result(Outcome::Pass | Outcome::Fail { .. })
            | Basis::Review { .. }
            | Basis::Declared(_)
            | Basis::Unaccounted => None,
        }
    }

    /// Returns true when the rule's review is in date with at most
    /// [`REVIEW_WARN_DAYS`] days left.
    #[must_use]
    pub fn review_ends_soon(&self) -> bool {
        matches!(
            self.basis,
            Basis::Review { days_left: Some(days), .. } if days <= REVIEW_WARN_DAYS
        )
    }

    /// Returns true when the rule's newest review is dated after the day
    /// of the judgement.
    #[must_use]
    pub const fn review_after_today(&self) -> bool {
        matches!(
            self.basis,
            Basis::Review {
                after_today: true,
                ..
            }
        )
    }
}

/// Returns each rule of `standards`, each rule that `supplied` adds to a
/// `[[group]]`, and each rule of `standards` that no binding measures, with
/// its verdict on `today`, in the order of the groups. A results file that
/// names a rule no binding measures does not change its verdict.
#[must_use]
pub fn judge(standards: &Standards, supplied: &Supplied, today: Date) -> Vec<Judged> {
    let mut judged = Vec::new();
    for group in &standards.groups {
        for rule in standards
            .rules
            .iter()
            .filter(|rule| rule.group == group.name)
        {
            let name = rule.name();
            let found = supplied.found.iter().find(|found| found.name() == name);
            let (verdict, basis) = match found {
                Some(found) => from_result(&found.outcome),
                None => from_review(rule.newest_review(), rule.review_max_age_days(), today),
            };
            judged.push(Judged {
                group: rule.group.clone(),
                id: rule.id.clone(),
                concern: rule.concern.clone(),
                text: rule.text.clone(),
                check: Some(rule.check.clone()),
                verdict,
                basis,
                counted: found.and_then(|found| found.counted.clone()),
                lines: found.map(|found| found.lines.clone()).unwrap_or_default(),
            });
        }
        for found in supplied.found.iter().filter(|found| {
            found.group == group.name && group.supplied && standards.rule(&found.name()).is_none()
        }) {
            let (verdict, basis) = from_result(&found.outcome);
            judged.push(Judged {
                group: found.group.clone(),
                id: found.id.clone(),
                concern: None,
                text: found.text.clone().unwrap_or_default(),
                check: None,
                verdict,
                basis,
                counted: None,
                lines: Vec::new(),
            });
        }
        for rule in standards
            .unbound
            .iter()
            .filter(|rule| rule.group == group.name)
        {
            let (verdict, basis) = match &rule.stance {
                Stance::OptedOut(declaration) => {
                    (Verdict::OptedOut, Basis::Declared(declaration.clone()))
                }
                Stance::NotApplicable(declaration) => {
                    (Verdict::NotApplicable, Basis::Declared(declaration.clone()))
                }
                Stance::NotReported => (Verdict::NotReported, Basis::Unaccounted),
            };
            judged.push(Judged {
                group: rule.group.clone(),
                id: rule.id.clone(),
                concern: rule.concern.clone(),
                text: String::new(),
                check: None,
                verdict,
                basis,
                counted: None,
                lines: Vec::new(),
            });
        }
    }
    judged
}

/// Returns the verdict of a results file's `outcome`.
fn from_result(outcome: &Outcome) -> (Verdict, Basis) {
    let verdict = match outcome {
        Outcome::Pass => Verdict::Within,
        Outcome::Fail { .. } => Verdict::Over,
        Outcome::NotRun { .. } => Verdict::Unreadable,
    };
    (verdict, Basis::Result(outcome.clone()))
}

/// Returns the verdict of a rule whose newest review is `reviewed`, which
/// stays in date for `max_age_days` days, on `today`.
fn from_review(reviewed: Option<&Reviewed>, max_age_days: u32, today: Date) -> (Verdict, Basis) {
    let basis = |days_left| Basis::Review {
        reviewed: reviewed.cloned(),
        max_age_days,
        days_left,
        after_today: reviewed.is_some_and(|review| review.on > today),
    };
    let Some(review) = reviewed else {
        return (Verdict::NoRun, basis(None));
    };
    // A maximum age that runs past the last date jiff holds never ends.
    // standards.toml caps the age at MAX_AGE_DAYS_CAP, so only a Rule built
    // in code with a larger age reaches this.
    let Ok(ends) = jiff::Span::new()
        .try_days(i64::from(max_age_days))
        .and_then(|span| review.on.checked_add(span))
    else {
        return (Verdict::Within, basis(None));
    };
    if today > ends {
        return (Verdict::Stale, basis(None));
    }
    let days_left = today
        .until(ends)
        .map_or(i64::MAX, |span| i64::from(span.get_days()));
    (Verdict::Within, basis(Some(days_left)))
}
