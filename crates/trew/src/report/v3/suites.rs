//! The report's `suites`, and how each group counts them.

use serde_json::{Value, json};

use super::{group_id, time};
use crate::{About, Code, JudgedSuite, SuiteOutcome};

/// The most hex digits that a suite run's `commit` holds in
/// `rules/report/v3`. A longer commit, of a SHA-256 repository, is
/// abbreviated to them.
const RUN_COMMIT_DIGITS: usize = 40;

/// Returns the report's row of `judged` in the run `about`. The suite is
/// `/suites/<repository>-<name>`, the form by which the compliance page
/// pairs the suites of several repositories.
pub(super) fn suite(about: &About, judged: &JudgedSuite) -> Value {
    let suite = &judged.suite;
    let repository = about
        .repository
        .rsplit_once('/')
        .map_or(about.repository.as_str(), |(_, name)| name);
    let id = format!("/suites/{repository}-{}", suite.name);
    let (run, code) = match &judged.outcome {
        SuiteOutcome::Pass => (run(about, &id, "pass", &[]), None),
        SuiteOutcome::Fail { failed } => (run(about, &id, "fail", failed), None),
        SuiteOutcome::NoRun { code } => (Value::Null, code.as_ref().map(Code::as_str)),
    };
    json!({
        "id": id,
        "cases": suite.cases.len(),
        "run": run,
        "code": code,
        "groups": suite.groups.iter().map(|name| group_id(name)).collect::<Vec<_>>(),
    })
}

/// Returns the run of the suite `id` that the run `about` reports, with
/// `outcome` and the cases that `failed`. It is a run of the report's own
/// commit, so no commit came since. No case has a note, because a note
/// would publish what a script printed.
fn run(about: &About, id: &str, outcome: &str, failed: &[String]) -> Value {
    let commit = about
        .commit
        .as_deref()
        .map(|commit| commit.get(..RUN_COMMIT_DIGITS).unwrap_or(commit));
    let why = commit
        .is_none()
        .then(|| Code::trew("suites", "no_commit").as_str().to_owned());
    json!({
        "id": format!("{id}/runs/{}", about.generated.strftime("%Y%m%dT%H%M%SZ")),
        "finished": time(about.generated),
        "commit": commit,
        "outcome": outcome,
        "failed": failed
            .iter()
            .map(|case| json!({ "case": case, "note": Value::Null }))
            .collect::<Vec<_>>(),
        "commits_since": commit.map(|_| 0),
        "commits_since_code": why,
    })
}

/// How many of a group's suites passed, failed and had no run.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Counts {
    /// The suites that passed.
    pub(super) pass: usize,
    /// The suites with a failed case.
    pub(super) fail: usize,
    /// The suites with no run.
    pub(super) no_run: usize,
}

impl Counts {
    /// Counts the suites of `judged` that the group `name` holds.
    pub(super) fn of(name: &str, judged: &[JudgedSuite]) -> Self {
        let mut counts = Self::default();
        for judged in judged {
            if !judged.suite.groups.iter().any(|group| group == name) {
                continue;
            }
            match judged.outcome {
                SuiteOutcome::Pass => counts.pass += 1,
                SuiteOutcome::Fail { .. } => counts.fail += 1,
                SuiteOutcome::NoRun { .. } => counts.no_run += 1,
            }
        }
        counts
    }

    /// Returns the counts as the report writes them.
    pub(super) fn value(self) -> Value {
        json!({ "pass": self.pass, "fail": self.fail, "no_run": self.no_run })
    }
}
