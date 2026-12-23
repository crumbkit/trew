//! `trew results from-jobs`, which turns each job's result in GitHub's
//! `needs` into the results file that `trew report` reads.

use std::io::Write as _;
use std::process::Stdio;

use serde_json::{Value, json};

use crate::support::{assert_exit, assert_valid, command, json_of, report_rule, repository, trew};

/// A standards.toml whose `lane` job judges `local/lane` and `gates/lane`
/// and whose `docs` job judges `gates/docs`.
const STANDARDS: &str = r#"schema = "trew/standards/v3"
repository = "acme/widgets"
set = "acme/standards"

[[group]]
name = "testing"

[[rule]]
id = "lane"
text = "The lane passes."
check = "the lane job"

[[suite]]
name = "gates"
groups = ["testing"]
cases = ["lane", "docs"]

[[job]]
name = "lane"
judges = ["local/lane", "gates/lane"]

[[job]]
name = "docs"
judges = ["gates/docs"]
"#;

/// GitHub's `needs` with `lane` passed and `docs` cancelled.
const NEEDS: &str = r#"{"lane": {"result": "success", "outputs": {}}, "docs": {"result": "cancelled", "outputs": {}}}"#;

/// The results file that [`NEEDS`] gives.
fn expected() -> Value {
    json!({
        "schema": "trew/results/v1",
        "rules": [
            {"id": "local/lane", "result": "pass"},
            {"id": "gates/lane", "result": "pass"},
            {
                "id": "gates/docs",
                "result": "not_run",
                "code": "trew::lanes::cancelled",
                "message": "The docs job was cancelled, so this run did not judge it."
            }
        ]
    })
}

#[test]
fn from_jobs_prints_the_results_file_that_trew_report_reads() {
    let dir = repository(&[("standards.toml", STANDARDS), ("needs.json", NEEDS)]);
    let output = trew(
        dir.path(),
        &["results", "from-jobs", "--needs", "needs.json"],
    );
    assert_exit(&output, 0);
    let printed = json_of(&output);
    assert_eq!(printed, expected());
    assert_valid("trew-results-v1.schema.json", &printed);
    std::fs::write(dir.path().join("results.json"), &output.stdout).unwrap();
    let lane = report_rule(
        dir.path(),
        &["--results", "results.json"],
        "/rules/local/lane",
    );
    assert_eq!(lane["result"], "within", "{lane:#}");
}

#[test]
fn from_jobs_reads_needs_from_standard_input() {
    let dir = repository(&[("standards.toml", STANDARDS)]);
    let mut child = command(dir.path(), &["results", "from-jobs", "--needs", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(NEEDS.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert_exit(&output, 0);
    assert_eq!(json_of(&output), expected());
}

#[test]
fn json_output_holds_the_document_in_its_envelope() {
    let dir = repository(&[("standards.toml", STANDARDS), ("needs.json", NEEDS)]);
    let output = trew(
        dir.path(),
        &["results", "from-jobs", "--needs", "needs.json", "--json"],
    );
    assert_exit(&output, 0);
    let printed = json_of(&output);
    assert_eq!(printed["schema"], "trew/results-from-jobs/v1");
    assert_eq!(printed["data"], expected());
}

#[test]
fn a_refused_needs_document_exits_with_1_prints_nothing_and_names_its_code() {
    let unknown = r#"{"lane": {"result": "success"}, "docs": {"result": "success"}, "deploy": {"result": "success"}}"#;
    let missing = r#"{"lane": {"result": "success"}}"#;
    let twice = r#"{"lane": {"result": "success"}, "docs": {"result": "success"}, "lane": {"result": "success"}}"#;
    let result = r#"{"lane": {"result": "neutral"}, "docs": {"result": "success"}}"#;
    for (needs, code) in [
        (unknown, "trew::jobs::unknown_job"),
        (missing, "trew::jobs::missing_job"),
        (twice, "trew::jobs::duplicate_job"),
        (result, "trew::jobs::unknown_result"),
        ("[]", "trew::jobs::invalid"),
    ] {
        let dir = repository(&[("standards.toml", STANDARDS), ("needs.json", needs)]);
        let output = trew(
            dir.path(),
            &["results", "from-jobs", "--needs", "needs.json"],
        );
        assert_exit(&output, 1);
        assert!(output.stdout.is_empty(), "{code}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains(code), "{code}: {stderr}");
        assert!(stderr.contains("needs.json"), "{stderr}");
    }
    let dir = repository(&[("standards.toml", STANDARDS)]);
    let output = trew(
        dir.path(),
        &["results", "from-jobs", "--needs", "none.json"],
    );
    assert_exit(&output, 1);
    assert!(String::from_utf8_lossy(&output.stderr).contains("trew::jobs::unreadable"));
}

#[test]
fn a_missing_job_names_the_job_entry_to_fix() {
    let dir = repository(&[
        ("standards.toml", STANDARDS),
        ("needs.json", r#"{"lane": {"result": "success"}}"#),
    ]);
    let output = trew(
        dir.path(),
        &["results", "from-jobs", "--needs", "needs.json"],
    );
    assert_exit(&output, 1);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("\"docs\""), "{stderr}");
}

#[test]
fn validate_refuses_a_job_that_judges_an_undeclared_id() {
    let broken = STANDARDS.replace("judges = [\"gates/docs\"]", "judges = [\"gates/deploy\"]");
    let dir = repository(&[("standards.toml", &broken)]);
    let output = trew(dir.path(), &["validate"]);
    assert_exit(&output, 1);
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("trew::standards::unknown_rule"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let dir = repository(&[("standards.toml", STANDARDS)]);
    assert_exit(&trew(dir.path(), &["validate"]), 0);
}
