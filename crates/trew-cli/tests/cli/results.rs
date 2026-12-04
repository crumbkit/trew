//! The refusals of results files, each beside an admitted twin, and that a
//! refused input leaves the earlier report.

use crate::support::{HEAD, assert_exit, repository, results, rule, trew};

/// Returns a repository with the rule `local/lints` and `results.json`
/// holding `text`, and the earlier report `report.json`.
fn with_results(text: &str) -> tempfile::TempDir {
    repository(&[
        ("standards.toml", &format!("{HEAD}{}", rule("lints"))),
        ("results.json", text),
        ("report.json", "the earlier report\n"),
    ])
}

/// Runs `trew report --results results.json --out report.json` in `dir`
/// and checks that it exits with 1, names `code` and leaves the earlier
/// report.
fn assert_refused(dir: &std::path::Path, code: &str) {
    let output = trew(
        dir,
        &[
            "report",
            "--results",
            "results.json",
            "--out",
            "report.json",
        ],
    );
    assert_exit(&output, 1);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains(code), "{stderr}");
    assert_eq!(
        std::fs::read_to_string(dir.join("report.json")).unwrap(),
        "the earlier report\n"
    );
}

/// Runs the same report in `dir` and checks that it exits with 0 and
/// replaces the earlier report.
fn assert_admitted(dir: &std::path::Path) {
    let output = trew(
        dir,
        &[
            "report",
            "--results",
            "results.json",
            "--out",
            "report.json",
        ],
    );
    assert_exit(&output, 0);
    assert_ne!(
        std::fs::read_to_string(dir.join("report.json")).unwrap(),
        "the earlier report\n"
    );
}

/// A results file that passes `local/lints`.
fn passing() -> String {
    results(r#"{"id": "local/lints", "result": "pass"}"#)
}

#[test]
fn invalid_json_is_refused_and_leaves_the_earlier_report_and_its_valid_twin_replaces_it() {
    let dir = with_results("{\"schema\": \"trew/results/v1\", \"rules\": [");
    assert_refused(dir.path(), "trew::results::invalid");
    let twin = with_results(&passing());
    assert_admitted(twin.path());
}

#[test]
fn an_unknown_id_is_refused_and_its_declared_twin_is_admitted() {
    let dir = with_results(&results(r#"{"id": "local/licence", "result": "pass"}"#));
    assert_refused(dir.path(), "trew::results::unknown_id");
    let twin = with_results(&passing());
    assert_admitted(twin.path());
}

#[test]
fn a_duplicate_id_is_refused_and_its_twin_with_one_result_is_admitted() {
    let entry = r#"{"id": "local/lints", "result": "pass"}"#;
    let dir = with_results(&results(&format!("{entry}, {entry}")));
    assert_refused(dir.path(), "trew::results::duplicate_id");
    let twin = with_results(&results(entry));
    assert_admitted(twin.path());
}

/// Returns a passing results file padded with spaces to `bytes` bytes.
fn padded(bytes: u64) -> String {
    let mut text = passing();
    text.push_str(&" ".repeat(usize::try_from(bytes).unwrap() - text.len()));
    text
}

#[test]
fn a_file_over_16_mib_is_refused_and_its_twin_past_8_mib_is_admitted_with_a_warning() {
    let dir = with_results(&padded(trew::RESULTS_MAX_BYTES + 1));
    assert_refused(dir.path(), "trew::results::too_large");
    let twin = with_results(&padded(trew::RESULTS_WARN_BYTES + 1));
    let output = trew(
        twin.path(),
        &[
            "report",
            "--results",
            "results.json",
            "--out",
            "report.json",
        ],
    );
    assert_exit(&output, 0);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("warning: results.json holds 8388609 bytes"),
        "{stderr}"
    );
    assert!(
        stderr.contains("write one results file per group"),
        "{stderr}"
    );
}

/// Returns the problems the results schema finds in a results file whose
/// one entry is `entry`.
fn schema_problems(entry: &str) -> Vec<String> {
    let schema = trew::results_schema();
    let validator = jsonschema::validator_for(&schema).unwrap();
    let document: serde_json::Value = serde_json::from_str(&results(entry)).unwrap();
    validator
        .iter_errors(&document)
        .map(|error| format!("{error} at {}", error.instance_path()))
        .collect()
}

#[test]
fn the_results_schema_refuses_a_field_its_result_does_not_take_and_admits_its_twins() {
    for refused in [
        r#"{"id": "local/lints", "result": "pass", "output": "x"}"#,
        r#"{"id": "local/lints", "result": "pass", "code": "team::scans::timeout"}"#,
        r#"{"id": "local/lints", "result": "fail", "message": "slow"}"#,
        r#"{"id": "local/lints", "result": "not_run", "output": "x"}"#,
        r#"{"id": "local/lints", "result": "pass", "output": "\u0085"}"#,
        r#"{"id": "local/lints", "result": "pass", "output": "\ufeff"}"#,
    ] {
        assert!(!schema_problems(refused).is_empty(), "{refused}");
        assert_refused(
            with_results(&results(refused)).path(),
            "trew::results::invalid",
        );
    }
    for admitted in [
        r#"{"id": "local/lints", "result": "pass"}"#,
        r#"{"id": "local/lints", "result": "pass", "output": "", "code": " ", "message": ""}"#,
        r#"{"id": "local/lints", "result": "pass", "output": " \t\r\n"}"#,
        r#"{"id": "local/lints", "text": "", "result": "pass"}"#,
        r#"{"id": "local/lints", "text": null, "result": "pass", "output": null, "code": null, "message": null}"#,
        r#"{"id": "local/lints", "result": "fail", "output": null}"#,
        r#"{"id": "local/lints", "result": "not_run", "code": null, "message": null}"#,
        r#"{"id": "local/lints", "result": "fail", "output": "x"}"#,
        r#"{"id": "local/lints", "result": "not_run", "code": "team::scans::timeout", "message": "slow"}"#,
    ] {
        assert_eq!(
            schema_problems(admitted),
            Vec::<String>::new(),
            "{admitted}"
        );
        assert_admitted(with_results(&results(admitted)).path());
    }
}
