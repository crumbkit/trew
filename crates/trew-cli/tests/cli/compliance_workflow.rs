//! The `needs` input of the reusable .github/workflows/compliance.yml. The
//! tests run the workflow's own `results from jobs` and `report` steps, as
//! GitHub's bash runs them, with the trew built here in place of the
//! release the workflow downloads, which has no `results from-jobs` until
//! trew 0.8.0.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

use crate::support::{assert_exit, assert_valid_report, json_file, repository};

/// Returns compliance.yml, parsed.
fn workflow() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/compliance.yml");
    serde_saphyr::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// Returns the step of the `compliance` job named `name`.
fn step(workflow: &Value, name: &str) -> Value {
    workflow["jobs"]["compliance"]["steps"]
        .as_array()
        .unwrap()
        .iter()
        .find(|step| step["name"] == name)
        .unwrap_or_else(|| panic!("compliance.yml has no step {name}"))
        .clone()
}

/// A standards.toml whose `lane` job judges `local/lane` and the case
/// `gates/lane`.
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
cases = ["lane"]

[[job]]
name = "lane"
judges = ["local/lane", "gates/lane"]
"#;

/// A shell command that, if any shell ran it, would leave a file named
/// `ran` in the run's directory.
const PAYLOAD: &str = "$(touch ran)`touch ran`'\"; touch ran; echo \"";

/// Runs the step `name`'s `run` script as GitHub's bash runs it, in `dir`,
/// with `env` and RUNNER_TEMP set to `temp`, which holds the trew built
/// here at trew/trew as the workflow's download step leaves it.
fn run_step(name: &str, dir: &Path, temp: &Path, env: &[(&str, &str)]) -> Output {
    let script = step(&workflow(), name)["run"].as_str().unwrap().to_owned();
    let mut command = Command::new("bash");
    command
        .args(["--noprofile", "--norc", "-eo", "pipefail", "-c", &script])
        .current_dir(dir)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", dir)
        .env("TREW_USAGE_LOG", "off")
        .env("RUNNER_TEMP", temp);
    for (key, value) in env {
        command.env(key, value);
    }
    command.output().unwrap()
}

/// Returns a RUNNER_TEMP folder that holds the trew built here at
/// trew/trew.
fn runner_temp() -> tempfile::TempDir {
    let temp = tempfile::tempdir().unwrap();
    std::fs::create_dir(temp.path().join("trew")).unwrap();
    std::fs::copy(env!("CARGO_BIN_EXE_trew"), temp.path().join("trew/trew")).unwrap();
    temp
}

#[test]
fn the_needs_input_reaches_the_shell_only_through_the_environment() {
    let workflow = workflow();
    let input = &workflow["on"]["workflow_call"]["inputs"]["needs"];
    assert_eq!(input["type"], "string");
    assert_eq!(input["default"], "");
    let step = step(&workflow, "results from jobs");
    assert_eq!(step["if"], "inputs.needs != ''");
    assert_eq!(step["env"]["NEEDS"], "${{ inputs.needs }}");
    // No `run` of the job interpolates an expression, so no input, `needs`
    // among them, becomes shell text.
    for step in workflow["jobs"]["compliance"]["steps"].as_array().unwrap() {
        if let Some(run) = step["run"].as_str() {
            assert!(!run.contains("${{"), "a step interpolates: {run}");
        }
    }
}

#[test]
fn the_steps_turn_needs_into_a_report_and_run_none_of_its_text() {
    let dir = repository(&[("standards.toml", STANDARDS)]);
    let temp = runner_temp();
    let needs = serde_json::json!({
        "lane": {"result": "failure", "outputs": {"note": PAYLOAD}}
    })
    .to_string();
    let output = run_step(
        "results from jobs",
        dir.path(),
        temp.path(),
        &[("NEEDS", &needs)],
    );
    assert_exit(&output, 0);
    let results: PathBuf = temp.path().join("jobs/results.json");
    let document = json_file(&results);
    assert_eq!(document["rules"][0]["id"], "local/lane");
    assert_eq!(document["rules"][0]["result"], "fail");
    let report = run_step("report", dir.path(), temp.path(), &[("GATE", "false")]);
    assert_exit(&report, 0);
    let report = json_file(&dir.path().join("compliance.json"));
    assert_valid_report(&report);
    let lane = report["rules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|rule| rule["id"] == "/rules/local/lane")
        .unwrap();
    assert_eq!(lane["result"], "over", "{lane:#}");
    assert!(!dir.path().join("ran").exists());
}

#[test]
fn the_step_fails_on_a_needs_document_trew_refuses_and_runs_none_of_its_text() {
    let dir = repository(&[("standards.toml", STANDARDS)]);
    for needs in [
        serde_json::json!({ PAYLOAD: {"result": "success"} }).to_string(),
        serde_json::json!({"lane": {"result": PAYLOAD}}).to_string(),
        PAYLOAD.to_owned(),
    ] {
        let temp = runner_temp();
        let output = run_step(
            "results from jobs",
            dir.path(),
            temp.path(),
            &[("NEEDS", &needs)],
        );
        assert_exit(&output, 1);
        assert!(!dir.path().join("ran").exists(), "{needs}");
    }
}
