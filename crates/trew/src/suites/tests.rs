use super::{Suite, SuiteOutcome, judge_suites};
use crate::{Code, Found, Outcome, Supplied};

/// Returns the outcome of a suite `gates` of the cases `a`, `b` and `c`
/// when a results file gives each of `results`, a case and its outcome.
fn outcome_of(results: &[(&str, Outcome)]) -> SuiteOutcome {
    let mut standards = crate::report::fixtures::standards();
    let cases = ["a", "b", "c"].map(str::to_owned).to_vec();
    standards.suites = vec![Suite::new("gates", vec!["scan".to_owned()], cases)];
    let mut found: Vec<Found> = results
        .iter()
        .map(|(case, outcome)| Found::new("gates", *case, None, outcome.clone()))
        .collect();
    // Another group's rule of the same id is no case of the suite.
    found.push(Found::new("scan", "a", None, fail()));
    let judged = judge_suites(&standards, &Supplied::new(found));
    assert_eq!(judged.len(), 1);
    judged.first().unwrap().outcome.clone()
}

/// Returns a failure with output.
fn fail() -> Outcome {
    Outcome::Fail {
        output: "a log".to_owned(),
    }
}

/// Returns the outcome of a case that did not run because of `reason`.
fn not_run(reason: &str) -> Outcome {
    Outcome::NotRun {
        code: code(reason),
        message: "it did not run".to_owned(),
    }
}

/// Returns the code `team::lanes::<reason>`.
fn code(reason: &str) -> Code {
    Code::new(format!("team::lanes::{reason}")).unwrap()
}

#[test]
fn a_suite_passes_only_when_every_case_passed() {
    use Outcome::Pass;
    assert_eq!(
        outcome_of(&[("a", Pass), ("b", Pass), ("c", Pass)]),
        SuiteOutcome::Pass
    );
    assert_eq!(
        outcome_of(&[("a", Pass), ("c", Pass)]),
        SuiteOutcome::NoRun { code: None }
    );
    assert_eq!(outcome_of(&[]), SuiteOutcome::NoRun { code: None });
}

#[test]
fn a_failed_case_wins_over_cases_that_did_not_run_and_failures_keep_the_suites_order() {
    assert_eq!(
        outcome_of(&[("c", fail()), ("a", fail()), ("b", not_run("skipped"))]),
        SuiteOutcome::Fail {
            failed: vec!["a".to_owned(), "c".to_owned()]
        }
    );
    assert_eq!(
        outcome_of(&[("b", fail())]),
        SuiteOutcome::Fail {
            failed: vec!["b".to_owned()]
        }
    );
}

#[test]
fn the_code_is_the_first_case_in_the_suites_order_that_did_not_run() {
    assert_eq!(
        outcome_of(&[("c", not_run("cancelled")), ("b", not_run("skipped"))]),
        SuiteOutcome::NoRun {
            code: Some(code("skipped"))
        }
    );
}

#[test]
fn a_suite_holds_its_groups_sorted_and_each_once() {
    let groups = ["testing", "errors", "testing"].map(str::to_owned).to_vec();
    assert_eq!(
        Suite::new("gates", groups, vec!["a".to_owned()]).groups,
        ["errors", "testing"]
    );
}
