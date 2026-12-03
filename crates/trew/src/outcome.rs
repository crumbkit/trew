//! [`Outcome`], what one check found, and [`State`], how a rule shows.

use crate::Code;

#[cfg(test)]
mod tests;

/// What one check, or one rule, found.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Outcome {
    /// The check passed.
    Pass,
    /// The check failed; `output` is what it printed, if anything.
    Fail {
        /// The last lines the check printed.
        output: String,
    },
    /// The check could not run, such as a command that timed out.
    NotRun {
        /// Why, as a failure code such as `trew::checks::timeout`.
        code: Code,
        /// What happened, as one sentence.
        message: String,
    },
    /// The rule is met by a person's review, which is in date, out of date
    /// or missing.
    Review(ReviewState),
}

/// The state of a rule that a person reviews.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviewState {
    /// The newest review is within the rule's maximum age.
    Current,
    /// The newest review is older than the rule's maximum age.
    Stale,
    /// No review is recorded.
    Never,
}

/// How a rule shows: the worst first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize)]
#[cfg_attr(feature = "cli", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// A check failed.
    Failing,
    /// A check could not run.
    NotReadable,
    /// A review is out of date or missing.
    Stale,
    /// Every check passed and every review is in date.
    Current,
}

impl Outcome {
    /// Returns how badly the outcome fails, from 0 for a pass or a current
    /// review to 4 for a failure.
    const fn severity(&self) -> u8 {
        match self {
            Self::Pass | Self::Review(ReviewState::Current) => 0,
            Self::Review(ReviewState::Stale) => 1,
            Self::Review(ReviewState::Never) => 2,
            Self::NotRun { .. } => 3,
            Self::Fail { .. } => 4,
        }
    }

    /// Returns the worse of `self` and `other`, and `self` when they are
    /// as bad as each other. A rule's outcome is the worst of its checks'.
    #[must_use]
    pub fn worse(self, other: Self) -> Self {
        if other.severity() > self.severity() {
            other
        } else {
            self
        }
    }

    /// Returns how the outcome shows.
    #[must_use]
    pub const fn state(&self) -> State {
        match self {
            Self::Pass | Self::Review(ReviewState::Current) => State::Current,
            Self::Fail { .. } => State::Failing,
            Self::NotRun { .. } => State::NotReadable,
            Self::Review(ReviewState::Stale | ReviewState::Never) => State::Stale,
        }
    }

    /// Returns the `result` that a `rules/report/v3` rule holds for the
    /// outcome.
    #[must_use]
    pub const fn report_result(&self) -> &'static str {
        match self {
            Self::Pass | Self::Review(ReviewState::Current) => "within",
            Self::Fail { .. } => "over",
            Self::NotRun { .. } => "unreadable",
            Self::Review(ReviewState::Stale) => "stale",
            Self::Review(ReviewState::Never) => "no_run",
        }
    }
}

impl State {
    /// Returns the state's word, as rows print it.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Failing => "failing",
            Self::NotReadable => "not_readable",
            Self::Stale => "stale",
            Self::Current => "current",
        }
    }

    /// Returns true when the state makes `trew check` exit with 1: a failed
    /// check or one that could not run. A stale or missing review only
    /// warns.
    #[must_use]
    pub const fn fails(self) -> bool {
        matches!(self, Self::Failing | Self::NotReadable)
    }
}
