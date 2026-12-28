//! The check of the report that CI's `needs-report` job uploads, which
//! trew's compliance.yml writes with the released trew from GitHub's
//! `needs`. tests/uploaded_report.rs runs it in CI on the uploaded report;
//! the tests here run it on reports the trew built here writes.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use serde_json::{Map, Value};

use crate::support::{assert_exit, command, json_file};

/// The repository's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Returns the entries of `needs` whose job a `[[job]]` of trew's own
/// standards.toml names, so that a job that only orders the checking job,
/// such as `needs-report`, is left out.
pub(crate) fn jobs_of(needs: &Value) -> Value {
    let standards = trew::read(&root()).unwrap();
    let kept: Map<String, Value> = needs
        .as_object()
        .unwrap_or_else(|| panic!("needs is not an object: {needs}"))
        .iter()
        .filter(|(job, _)| standards.jobs.iter().any(|entry| &entry.name == *job))
        .map(|(job, value)| (job.clone(), value.clone()))
        .collect();
    Value::Object(kept)
}

/// Returns the report that the trew built here writes for trew's own
/// checkout from `needs`, through `trew results from-jobs` and `trew
/// report`, as compliance.yml runs them.
pub(crate) fn report_from(needs: &Value) -> Value {
    let dir = tempfile::tempdir().unwrap();
    let mut child = command(&root(), &["results", "from-jobs", "--needs", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(needs.to_string().as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert_exit(&output, 0);
    let results = dir.path().join("results.json");
    std::fs::write(&results, &output.stdout).unwrap();
    let out = dir.path().join("compliance.json");
    let output = command(
        &root(),
        &[
            "report",
            "--results",
            results.to_str().unwrap(),
            "--out",
            out.to_str().unwrap(),
        ],
    )
    .output()
    .unwrap();
    assert_exit(&output, 0);
    json_file(&out)
}

/// Returns `(id, result, code)` of each rule of `report`, sorted.
fn rules(report: &Value) -> Vec<(String, Value, Value)> {
    let mut rows: Vec<(String, Value, Value)> = report["rules"]
        .as_array()
        .unwrap_or_else(|| panic!("the report has no rules: {report}"))
        .iter()
        .map(|rule| {
            (
                rule["id"].as_str().unwrap_or_default().to_owned(),
                rule["result"].clone(),
                rule["code"].clone(),
            )
        })
        .collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows
}

/// Returns `(id, code, outcome, failed)` of each suite of `report`, sorted.
fn suites(report: &Value) -> Vec<(String, Value, Value, Value)> {
    let mut rows: Vec<(String, Value, Value, Value)> = report["suites"]
        .as_array()
        .unwrap_or_else(|| panic!("the report has no suites: {report}"))
        .iter()
        .map(|suite| {
            (
                suite["id"].as_str().unwrap_or_default().to_owned(),
                suite["code"].clone(),
                suite["run"]["outcome"].clone(),
                suite["run"]["failed"].clone(),
            )
        })
        .collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows
}

/// Returns each way the `uploaded` report differs from the report the
/// trew built here writes from the same `needs`: a rule that a `[[job]]`
/// judges and the uploaded report lacks, a rule whose result or code
/// differs, and a suite whose run or code differs. The report's time and
/// run are not compared.
pub(crate) fn uploaded_problems(uploaded: &Value, needs: &Value) -> Vec<String> {
    let needs = jobs_of(needs);
    let expected = report_from(&needs);
    let standards = trew::read(&root()).unwrap();
    let cases: Vec<String> = standards
        .suites
        .iter()
        .flat_map(|suite| {
            suite
                .cases
                .iter()
                .map(move |case| format!("{}/{case}", suite.name))
        })
        .collect();
    let held = rules(uploaded);
    let mut problems: Vec<String> = standards
        .jobs
        .iter()
        .flat_map(|job| job.judges.iter().map(move |id| (job, id)))
        .filter(|(_, id)| !cases.contains(id))
        .filter(|(_, id)| !held.iter().any(|row| row.0 == format!("/rules/{id}")))
        .map(|(job, id)| {
            format!(
                "{id}: the uploaded report lacks the rule the {} job judges",
                job.name
            )
        })
        .collect();
    let want = rules(&expected);
    for row in &want {
        match held.iter().find(|other| other.0 == row.0) {
            Some(other) if other == row => {}
            Some(other) => problems.push(format!(
                "{}: the uploaded report holds {} {}, and the trew built here gives {} {}",
                row.0, other.1, other.2, row.1, row.2
            )),
            None => problems.push(format!("{}: the uploaded report lacks it", row.0)),
        }
    }
    for row in &held {
        if !want.iter().any(|other| other.0 == row.0) {
            problems.push(format!("{}: the trew built here gives no such rule", row.0));
        }
    }
    let (held, want) = (suites(uploaded), suites(&expected));
    if held != want {
        problems.push(format!(
            "the uploaded report's suites are {held:?}, and the trew built here gives {want:?}"
        ));
    }
    problems
}

/// GitHub's `needs` with `lane` passed, `contract` failed, `file-size`
/// passed and a job that no `[[job]]` names, as the checking job sees it.
const NEEDS: &str = r#"{"lane": {"result": "success", "outputs": {}}, "contract": {"result": "failure", "outputs": {}}, "file-size": {"result": "success", "outputs": {}}, "needs-report": {"result": "success", "outputs": {}}}"#;

/// Returns [`NEEDS`], parsed.
fn needs() -> Value {
    serde_json::from_str(NEEDS).unwrap()
}

/// Returns the rule `id` of `report`, for a twin to alter.
fn rule_mut<'a>(report: &'a mut Value, id: &str) -> &'a mut Value {
    report["rules"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|rule| rule["id"] == id)
        .unwrap_or_else(|| panic!("no rule {id}"))
}

#[test]
fn the_check_keeps_only_the_jobs_that_a_job_entry_names() {
    assert_eq!(
        jobs_of(&needs()),
        serde_json::json!({
            "lane": {"result": "success", "outputs": {}},
            "contract": {"result": "failure", "outputs": {}},
            "file-size": {"result": "success", "outputs": {}}
        })
    );
}

#[test]
fn the_check_admits_the_report_written_from_the_same_needs() {
    let report = report_from(&jobs_of(&needs()));
    assert_eq!(uploaded_problems(&report, &needs()), Vec::<String>::new());
}

#[test]
fn the_check_refuses_a_report_whose_judged_rule_has_another_result() {
    let mut report = report_from(&jobs_of(&needs()));
    rule_mut(&mut report, "/rules/crumbkit/KIT-2")["result"] = Value::from("over");
    let problems = uploaded_problems(&report, &needs());
    assert_eq!(problems.len(), 1, "{problems:#?}");
    assert!(
        problems[0].starts_with("/rules/crumbkit/KIT-2: the uploaded report holds \"over\""),
        "{problems:#?}"
    );
}

#[test]
fn the_check_refuses_a_report_that_lacks_a_judged_rule() {
    let mut report = report_from(&jobs_of(&needs()));
    report["rules"]
        .as_array_mut()
        .unwrap()
        .retain(|rule| rule["id"] != "/rules/local/contract");
    assert_eq!(
        uploaded_problems(&report, &needs()),
        [
            "local/contract: the uploaded report lacks the rule the contract job judges",
            "/rules/local/contract: the uploaded report lacks it",
        ]
    );
}

#[test]
fn the_check_refuses_a_report_written_from_other_results() {
    // A report written as if `contract` had passed hides the failure.
    let passed = serde_json::json!({
        "lane": {"result": "success", "outputs": {}},
        "contract": {"result": "success", "outputs": {}},
        "file-size": {"result": "success", "outputs": {}}
    });
    let report = report_from(&passed);
    let problems = uploaded_problems(&report, &needs());
    assert!(
        problems
            .iter()
            .any(|problem| problem.starts_with("/rules/local/contract:")),
        "{problems:#?}"
    );
    assert!(
        problems
            .iter()
            .any(|problem| problem.starts_with("the uploaded report's suites")),
        "{problems:#?}"
    );
}
