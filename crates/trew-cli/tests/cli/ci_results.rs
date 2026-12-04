//! scripts/compliance-results.sh, which CI's `compliance` job runs to turn
//! each lane job's result into trew's own results file. Each refusal has an
//! admitted twin.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

use crate::support::{assert_exit, json_of, trew};

/// The lanes the script and trew's standards.toml both name.
const LANES: [&str; 3] = ["lane", "contract", "advisories"];

/// The repository's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Runs scripts/compliance-results.sh with `args` from the root.
fn run_script(args: &[&str]) -> Output {
    Command::new("/bin/sh")
        .arg(root().join("scripts/compliance-results.sh"))
        .args(args)
        .current_dir(root())
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .output()
        .unwrap()
}

/// Returns the document the script printed for `args`, after checking
/// that it exited with 0.
fn document_of(args: &[&str]) -> Value {
    let output = run_script(args);
    assert_exit(&output, 0);
    serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|error| panic!("{error}: {}", String::from_utf8_lossy(&output.stdout)))
}

/// Returns each way `document` breaks schemas/trew-results-v1.schema.json.
fn schema_problems(document: &Value) -> Vec<String> {
    let text = std::fs::read_to_string(root().join("schemas/trew-results-v1.schema.json")).unwrap();
    let schema: Value = serde_json::from_str(&text).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    validator
        .iter_errors(document)
        .map(|error| format!("{error} at {}", error.instance_path()))
        .collect()
}

/// Checks that the script refused `args`: exit 2, nothing on standard
/// output and a reason on standard error.
fn assert_refused(args: &[&str]) {
    let output = run_script(args);
    assert_exit(&output, 2);
    assert!(output.stdout.is_empty(), "{output:?}");
    assert!(!output.stderr.is_empty(), "{output:?}");
}

/// Returns the state of each row `trew report --json` printed, by rule.
fn states(report: &Value) -> Vec<(String, String)> {
    let mut states: Vec<(String, String)> = report["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["rule"].as_str().unwrap().to_owned(),
                row["state"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    states.sort();
    states
}

#[test]
fn the_script_writes_results_that_the_schema_and_trew_report_accept_for_every_result() {
    let document = document_of(&["lane=success", "contract=failure", "advisories=cancelled"]);
    let problems = schema_problems(&document);
    assert!(problems.is_empty(), "{problems:#?}");
    let skipped = document_of(&["lane=skipped", "contract=success", "advisories=success"]);
    let problems = schema_problems(&skipped);
    assert!(problems.is_empty(), "{problems:#?}");
    assert_eq!(skipped["rules"][0]["code"], "trew::lanes::skipped");

    let dir = tempfile::tempdir().unwrap();
    let results = dir.path().join("results.json");
    std::fs::write(&results, document.to_string()).unwrap();
    let output = trew(
        &root(),
        &["report", "--results", results.to_str().unwrap(), "--json"],
    );
    assert_exit(&output, 0);
    assert_eq!(
        states(&json_of(&output)),
        [
            ("local/advisories".to_owned(), "not_readable".to_owned()),
            ("local/contract".to_owned(), "failing".to_owned()),
            ("local/lane".to_owned(), "current".to_owned()),
        ]
    );
}

#[test]
fn the_schema_refuses_the_scripts_output_with_a_result_it_does_not_know() {
    let mut document = document_of(&["lane=success", "contract=success", "advisories=success"]);
    assert!(schema_problems(&document).is_empty());
    document["rules"][0]["result"] = Value::from("skipped");
    assert!(!schema_problems(&document).is_empty());
}

#[test]
fn the_script_refuses_an_unknown_lane_and_admits_its_known_twin() {
    assert_refused(&[
        "lane=success",
        "contract=success",
        "advisories=success",
        "semver=success",
    ]);
    document_of(&["lane=success", "contract=success", "advisories=success"]);
}

#[test]
fn the_script_refuses_an_unknown_result_and_admits_its_known_twin() {
    assert_refused(&["lane=passed", "contract=success", "advisories=success"]);
    document_of(&["lane=success", "contract=success", "advisories=success"]);
}

#[test]
fn the_script_refuses_a_missing_lane_and_admits_the_whole_set() {
    assert_refused(&["lane=success", "contract=success"]);
    assert_refused(&["lane=success", "contract=success", "advisories="]);
    document_of(&["lane=success", "contract=success", "advisories=success"]);
}

#[test]
fn the_script_refuses_a_repeated_lane_and_admits_each_lane_once() {
    assert_refused(&[
        "lane=success",
        "lane=failure",
        "contract=success",
        "advisories=success",
    ]);
    document_of(&["lane=success", "contract=success", "advisories=success"]);
}

#[test]
fn trews_standards_toml_declares_exactly_the_lanes_the_script_judges() {
    let output = trew(&root(), &["list", "--json"]);
    assert_exit(&output, 0);
    let mut declared: Vec<String> = json_of(&output)["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["rule"].as_str().unwrap().to_owned())
        .collect();
    declared.sort();
    let mut expected: Vec<String> = LANES.iter().map(|lane| format!("local/{lane}")).collect();
    expected.sort();
    assert_eq!(declared, expected);
    let document = document_of(&["lane=success", "contract=success", "advisories=success"]);
    let mut judged: Vec<String> = document["rules"]
        .as_array()
        .unwrap()
        .iter()
        .map(|rule| rule["id"].as_str().unwrap().to_owned())
        .collect();
    judged.sort();
    assert_eq!(judged, expected);
}
