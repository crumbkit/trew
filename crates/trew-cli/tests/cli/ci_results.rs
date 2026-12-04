//! scripts/compliance-results.sh, which CI's `compliance` job runs to turn
//! each lane job's result into trew's own results file. Each refusal has an
//! admitted twin.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

use crate::support::{assert_exit, json_of, trew};

/// The lanes the script, trew's standards.toml and the `needs` of ci.yml's
/// `compliance` job all name.
const LANES: [&str; 2] = ["lane", "contract"];

/// The repository's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Runs scripts/compliance-results.sh with `args` from the root.
fn run_script(args: &[&str]) -> Output {
    run_script_with_env(args, &[])
}

/// Runs scripts/compliance-results.sh with `args` from the root, with
/// `env` in its environment beside PATH.
fn run_script_with_env(args: &[&str], env: &[(&str, &str)]) -> Output {
    Command::new("/bin/sh")
        .arg(root().join("scripts/compliance-results.sh"))
        .args(args)
        .current_dir(root())
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .envs(env.iter().copied())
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
    let document = document_of(&["lane=success", "contract=failure"]);
    let problems = schema_problems(&document);
    assert!(problems.is_empty(), "{problems:#?}");
    let skipped = document_of(&["lane=skipped", "contract=cancelled"]);
    let problems = schema_problems(&skipped);
    assert!(problems.is_empty(), "{problems:#?}");
    assert_eq!(skipped["rules"][0]["code"], "trew::lanes::skipped");
    assert_eq!(skipped["rules"][1]["code"], "trew::lanes::cancelled");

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
            ("local/contract".to_owned(), "failing".to_owned()),
            ("local/lane".to_owned(), "current".to_owned()),
        ]
    );

    std::fs::write(&results, skipped.to_string()).unwrap();
    let output = trew(
        &root(),
        &["report", "--results", results.to_str().unwrap(), "--json"],
    );
    assert_exit(&output, 0);
    assert_eq!(
        states(&json_of(&output)),
        [
            ("local/contract".to_owned(), "not_readable".to_owned()),
            ("local/lane".to_owned(), "not_readable".to_owned()),
        ]
    );
}

#[test]
fn the_schema_refuses_the_scripts_output_with_a_result_it_does_not_know() {
    let mut document = document_of(&["lane=success", "contract=success"]);
    assert!(schema_problems(&document).is_empty());
    document["rules"][0]["result"] = Value::from("skipped");
    assert!(!schema_problems(&document).is_empty());
}

#[test]
fn the_script_refuses_an_unknown_lane_and_admits_its_known_twin() {
    assert_refused(&["lane=success", "contract=success", "advisories=success"]);
    document_of(&["lane=success", "contract=success"]);
}

#[test]
fn the_script_refuses_an_unknown_result_and_admits_its_known_twin() {
    assert_refused(&["lane=passed", "contract=success"]);
    document_of(&["lane=success", "contract=success"]);
}

#[test]
fn the_script_refuses_a_missing_lane_and_admits_the_whole_set() {
    assert_refused(&["lane=success"]);
    assert_refused(&["lane=success", "contract="]);
    document_of(&["lane=success", "contract=success"]);
}

#[test]
fn the_script_refuses_a_repeated_lane_and_admits_each_lane_once() {
    assert_refused(&["lane=success", "lane=failure", "contract=success"]);
    document_of(&["lane=success", "contract=success"]);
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
    let document = document_of(&["lane=success", "contract=success"]);
    let mut judged: Vec<String> = document["rules"]
        .as_array()
        .unwrap()
        .iter()
        .map(|rule| rule["id"].as_str().unwrap().to_owned())
        .collect();
    judged.sort();
    assert_eq!(judged, expected);
}

#[test]
fn the_script_ignores_result_variables_it_inherits_and_admits_the_lanes_it_is_given() {
    // A result_<lane> from the environment neither counts as a repeat of the
    // lane nor stands in for a lane the arguments leave out.
    let document = {
        let output = run_script_with_env(
            &["lane=failure", "contract=success"],
            &[("result_lane", "success")],
        );
        assert_exit(&output, 0);
        serde_json::from_slice::<Value>(&output.stdout).unwrap()
    };
    assert_eq!(document["rules"][0]["result"], "fail");
    let output = run_script_with_env(
        &["lane=success"],
        &[("result_contract", "x\", \"injected\": \"y")],
    );
    assert_exit(&output, 2);
    assert!(output.stdout.is_empty(), "{output:?}");
}

/// Returns the events of the `on:` block of a workflow's `text`.
///
/// This reads the workflow as lines because trew has no YAML parser among
/// its dependencies: it handles a block `on:` whose events are keys
/// indented by two spaces, as ci.yml writes them, and misses the inline
/// forms `on: push` and `on: [push]`. A YAML dev-dependency replaces it
/// once a test needs more of the file.
fn workflow_events(text: &str) -> Vec<String> {
    text.lines()
        .skip_while(|line| *line != "on:")
        .skip(1)
        .take_while(|line| line.is_empty() || line.starts_with(' '))
        .filter_map(|line| line.strip_prefix("  "))
        .filter(|line| !line.starts_with(' ') && !line.starts_with('#'))
        .filter_map(|line| line.split(':').next())
        .filter(|event| !event.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Returns the `needs` of the job `job` in a workflow's `text`.
///
/// Like [`workflow_events`], this reads lines: it handles a job key indented
/// by two spaces whose `needs` is a flow list on one line, as ci.yml writes
/// it, and misses a block list. A YAML dev-dependency replaces it once a
/// test needs more of the file.
fn job_needs(text: &str, job: &str) -> Vec<String> {
    let line = job_lines(text, job)
        .into_iter()
        .find_map(|line| line.trim().strip_prefix("needs:"))
        .unwrap_or_else(|| panic!("the job {job} has no needs line"));
    line.trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .map(|need| need.trim().to_owned())
        .collect()
}

/// Returns the lines of the job `job` in a workflow's `text`: the lines
/// after its key, indented by two spaces, up to the next line indented by
/// less than four. Like [`workflow_events`], this reads lines, not YAML.
fn job_lines<'a>(text: &'a str, job: &str) -> Vec<&'a str> {
    let key = format!("  {job}:");
    text.lines()
        .skip_while(|line| *line != key)
        .skip(1)
        .take_while(|line| line.is_empty() || line.starts_with("    "))
        .collect()
}

/// Returns each piece of the results step's wiring that the job `job` of a
/// workflow's `text` lacks for a name in [`LANES`]: the `needs.<lane>.result`
/// that reads the lane job's result into env, and the `<lane>=$` argument
/// that passes it to scripts/compliance-results.sh.
fn missing_lane_wiring(text: &str, job: &str) -> Vec<String> {
    let body = job_lines(text, job).join("\n");
    LANES
        .iter()
        .flat_map(|lane| [format!("needs.{lane}.result"), format!("\"{lane}=$")])
        .filter(|wiring| !body.contains(wiring.as_str()))
        .collect()
}

/// Returns the text of the workflow `.github/workflows/<name>`.
fn workflow(name: &str) -> String {
    std::fs::read_to_string(root().join(".github/workflows").join(name)).unwrap()
}

#[test]
fn ci_yml_runs_only_on_pull_requests_pushes_and_manual_runs() {
    // compliance-site reads the newest finished run of ci.yml on main, so
    // a scheduled run there, which uploads no report, would hide trew's.
    assert_eq!(
        workflow_events(&workflow("ci.yml")),
        ["pull_request", "push", "workflow_dispatch"]
    );
    assert_eq!(
        workflow_events(&workflow("advisories.yml")),
        ["push", "schedule", "workflow_dispatch"]
    );
}

#[test]
fn the_compliance_job_needs_exactly_the_lanes_the_script_judges() {
    assert_eq!(job_needs(&workflow("ci.yml"), "compliance"), LANES);
}

#[test]
fn the_compliance_jobs_results_step_passes_every_lane_the_script_judges() {
    // A lane in `needs` but missing from the results step makes the script
    // refuse a missing lane in CI, so the job uploads no report.
    let text = workflow("ci.yml");
    assert_eq!(
        missing_lane_wiring(&text, "compliance"),
        Vec::<String>::new()
    );
    let without_contract = text
        .lines()
        .filter(|line| !line.contains("needs.contract.result"))
        .map(|line| line.replace(" \"contract=$CONTRACT\"", ""))
        .collect::<Vec<_>>()
        .join("\n");
    assert_eq!(
        missing_lane_wiring(&without_contract, "compliance"),
        ["needs.contract.result", "\"contract=$"]
    );
}
