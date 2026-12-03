//! [`Results`], what a run found for each rule and each import.

use crate::{Code, Outcome, Review};

/// What one run found.
#[derive(Clone, Debug, PartialEq, Default)]
#[non_exhaustive]
pub struct Results {
    /// Each rule that ran, in the order of its group, then its id.
    pub rules: Vec<RuleResult>,
    /// Each import that could not supply its rules.
    pub refused: Vec<Refusal>,
    /// Each group, in the order standards.toml names them: each adopted
    /// standard, each import, then `local`.
    pub groups: Vec<Group>,
}

/// What a run found for one rule.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RuleResult {
    /// The rule's group.
    pub group: String,
    /// The rule's id within its group.
    pub id: String,
    /// What the rule requires.
    pub text: String,
    /// The worst outcome of the rule's checks.
    pub outcome: Outcome,
    /// What each check runs, as `trew list` prints it.
    pub checks: Vec<String>,
    /// The rule's review, for a rule that a person reviews, which says the
    /// lines a stale row asks for.
    pub review: Option<Review>,
}

/// An import that could not supply its rules.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Refusal {
    /// The import's name.
    pub import: String,
    /// Why, as a failure code such as `trew::imports::failed`.
    pub code: Code,
    /// What happened, as one sentence.
    pub message: String,
}

/// One group of rules.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Group {
    /// The group's name, which its rules' names start with.
    pub name: String,
    /// The group's title.
    pub title: String,
}

impl RuleResult {
    /// Returns the rule's full name, `<group>/<id>`.
    #[must_use]
    pub fn name(&self) -> String {
        format!("{}/{}", self.group, self.id)
    }
}

impl Group {
    /// Returns the group `name` with `title`.
    #[must_use]
    pub fn new(name: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            title: title.into(),
        }
    }
}
