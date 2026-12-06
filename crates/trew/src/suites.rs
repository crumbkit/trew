//! [`Suite`], the cases that standards.toml declares together, and
//! [`judge_suites`], which gives each suite its [`SuiteOutcome`] from the
//! results files.

use std::collections::BTreeSet;

use crate::{Code, Outcome, Standards, Supplied};

#[cfg(test)]
mod tests;

/// One `[[suite]]` of standards.toml: cases that a results file judges,
/// such as the jobs of a workflow, which the report shows as one result.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Suite {
    /// The suite's name, which its cases' names start with, such as
    /// `gates` for `gates/lane`.
    pub name: String,
    /// The concern groups and `[[group]]`s that count the suite, sorted,
    /// each once.
    pub groups: Vec<String>,
    /// The id of each case, in the order standards.toml lists them.
    pub cases: Vec<String>,
}

/// What the results files say about a suite.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SuiteOutcome {
    /// Every case passed.
    Pass,
    /// At least one case failed, whatever the others did.
    Fail {
        /// The id of each case that failed, in the suite's order. The
        /// output a script gave for it is left out.
        failed: Vec<String>,
    },
    /// No case failed, and at least one did not run or has no result.
    NoRun {
        /// The code of the suite's first `not_run` case, or `None` when the
        /// suite only lacks results.
        code: Option<Code>,
    },
}

/// One suite with its outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct JudgedSuite {
    /// The suite, as standards.toml declares it.
    pub suite: Suite,
    /// What the results files say about it.
    pub outcome: SuiteOutcome,
}

impl Suite {
    /// Returns the suite `name` of `cases`, which each of `groups` counts.
    #[must_use]
    pub fn new(name: impl Into<String>, groups: Vec<String>, cases: Vec<String>) -> Self {
        let groups: BTreeSet<String> = groups.into_iter().collect();
        Self {
            name: name.into(),
            groups: groups.into_iter().collect(),
            cases,
        }
    }
}

/// Returns each suite of `standards`, in the order standards.toml declares
/// them, with the outcome that the results in `supplied` give it.
#[must_use]
pub fn judge_suites(standards: &Standards, supplied: &Supplied) -> Vec<JudgedSuite> {
    standards
        .suites
        .iter()
        .map(|suite| JudgedSuite {
            suite: suite.clone(),
            outcome: outcome(suite, supplied),
        })
        .collect()
}

/// Returns the outcome that the results in `supplied` give `suite`.
fn outcome(suite: &Suite, supplied: &Supplied) -> SuiteOutcome {
    let mut failed = Vec::new();
    let mut code = None;
    let mut missing = false;
    for case in &suite.cases {
        let found = supplied
            .found
            .iter()
            .find(|found| found.group == suite.name && found.id == *case);
        match found.map(|found| &found.outcome) {
            Some(Outcome::Pass) => {}
            Some(Outcome::Fail { .. }) => failed.push(case.clone()),
            Some(Outcome::NotRun { code: why, .. }) => {
                code.get_or_insert_with(|| why.clone());
            }
            None => missing = true,
        }
    }
    if !failed.is_empty() {
        SuiteOutcome::Fail { failed }
    } else if missing || code.is_some() {
        SuiteOutcome::NoRun { code }
    } else {
        SuiteOutcome::Pass
    }
}
