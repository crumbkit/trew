use super::results_from_needs;
use crate::{Found, Outcome, Standards};

/// A standards.toml with two jobs: `lane` judges the rule `local/lane`,
/// the case `gates/lane` and the shared rule `local/shared`, and `app`
/// judges `local/shared` and `gates/app`.
const STANDARDS: &str = r#"schema = "trew/standards/v3"
repository = "acme/widgets"
set = "acme/standards"

[[group]]
name = "testing"

[[rule]]
id = "lane"
text = "The lane passes."
check = "the lane job"

[[rule]]
id = "shared"
text = "Both jobs pass."
check = "the lane and app jobs"

[[suite]]
name = "gates"
groups = ["testing"]
cases = ["lane", "app"]

[[job]]
name = "lane"
judges = ["local/lane", "gates/lane", "local/shared"]

[[job]]
name = "app"
judges = ["local/shared", "gates/app"]
"#;

/// Returns the standards of [`STANDARDS`].
fn standards() -> Standards {
    let dir = tempfile::tempdir().unwrap();
    crate::parse(dir.path(), STANDARDS).unwrap()
}

/// Returns the needs document of `lane` and `app` with these results.
fn needs(lane: &str, app: &str) -> String {
    format!(
        r#"{{"lane": {{"result": "{lane}", "outputs": {{}}}}, "app": {{"result": "{app}", "outputs": {{}}}}}}"#
    )
}

/// Returns each result's full name and outcome for `needs`.
fn results(needs: &str) -> Vec<(String, Outcome)> {
    results_from_needs(&standards(), needs.as_bytes())
        .unwrap()
        .into_iter()
        .map(|found: Found| (found.name(), found.outcome))
        .collect()
}

/// Returns the outcome of `id` for `needs`.
fn outcome_of(needs: &str, id: &str) -> Outcome {
    results(needs)
        .into_iter()
        .find(|(name, _)| name == id)
        .unwrap()
        .1
}

/// Returns the code of the refusal of `needs`.
fn refusal(needs: &str) -> String {
    results_from_needs(&standards(), needs.as_bytes())
        .unwrap_err()
        .code
        .as_str()
        .to_owned()
}

/// The `not_run` outcome the job `job` gives with `result`.
fn not_run(job: &str, result: &str) -> Outcome {
    Outcome::NotRun {
        code: crate::Code::new(format!("trew::lanes::{result}")).unwrap(),
        message: format!("The {job} job was {result}, so this run did not judge it."),
    }
}

/// The `fail` outcome the job `job` gives.
fn fail(job: &str) -> Outcome {
    Outcome::Fail {
        output: format!("the {job} job failed; its log in this workflow run says why"),
    }
}

#[test]
fn each_judged_id_has_one_result_in_the_order_of_the_jobs() {
    let names: Vec<String> = results(&needs("success", "success"))
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(
        names,
        ["local/lane", "gates/lane", "local/shared", "gates/app"]
    );
}

#[test]
fn success_passes_failure_fails_and_the_rest_did_not_run() {
    assert_eq!(
        outcome_of(&needs("success", "success"), "local/lane"),
        Outcome::Pass
    );
    assert_eq!(
        outcome_of(&needs("failure", "success"), "local/lane"),
        fail("lane")
    );
    for result in ["cancelled", "skipped"] {
        assert_eq!(
            outcome_of(&needs(result, "success"), "gates/lane"),
            not_run("lane", result)
        );
    }
}

#[test]
fn abandoned_is_not_run_with_its_own_code() {
    assert_eq!(
        outcome_of(&needs("abandoned", "success"), "local/lane"),
        not_run("lane", "abandoned")
    );
}

#[test]
fn a_rule_two_jobs_judge_passes_only_when_both_pass() {
    let shared = |lane: &str, app: &str| outcome_of(&needs(lane, app), "local/shared");
    assert_eq!(shared("success", "success"), Outcome::Pass);
    assert_eq!(shared("success", "failure"), fail("app"));
    assert_eq!(shared("failure", "failure"), fail("lane"));
    // A failure decides over a job that did not run, whichever comes first.
    assert_eq!(shared("cancelled", "failure"), fail("app"));
    assert_eq!(shared("failure", "skipped"), fail("lane"));
    // Without a failure, the first job that did not pass decides.
    assert_eq!(shared("skipped", "cancelled"), not_run("lane", "skipped"));
    assert_eq!(shared("success", "cancelled"), not_run("app", "cancelled"));
}

#[test]
fn a_job_without_a_job_entry_is_refused_and_its_twin_is_read() {
    let extra = r#"{"lane": {"result": "success"}, "app": {"result": "success"}, "docs": {"result": "success"}}"#;
    assert_eq!(refusal(extra), "trew::jobs::unknown_job");
    assert!(results_from_needs(&standards(), needs("success", "success").as_bytes()).is_ok());
}

#[test]
fn a_job_entry_that_needs_does_not_name_is_refused() {
    assert_eq!(
        refusal(r#"{"lane": {"result": "success"}}"#),
        "trew::jobs::missing_job"
    );
}

#[test]
fn a_job_named_twice_is_refused() {
    let twice = r#"{"lane": {"result": "success"}, "app": {"result": "success"}, "lane": {"result": "failure"}}"#;
    assert_eq!(refusal(twice), "trew::jobs::duplicate_job");
}

#[test]
fn an_unknown_result_is_refused() {
    assert_eq!(
        refusal(&needs("success", "pending")),
        "trew::jobs::unknown_result"
    );
}

#[test]
fn a_document_that_is_not_needs_is_refused_as_invalid() {
    for text in [
        "",
        "[]",
        r#"{"lane": "success"}"#,
        r#"{"lane": {"outputs": {}}}"#,
        r#"{"lane": {"result": 1}}"#,
    ] {
        assert_eq!(refusal(text), "trew::jobs::invalid", "{text:?}");
    }
}

#[test]
fn a_document_past_the_size_limit_is_refused_as_invalid() {
    let padding = " ".repeat(usize::try_from(crate::RESULTS_MAX_BYTES).unwrap());
    assert_eq!(
        refusal(&format!("{}{padding}", needs("success", "success"))),
        "trew::jobs::invalid"
    );
}
