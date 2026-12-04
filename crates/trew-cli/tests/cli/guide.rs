//! What docs/guide.md shows a team: its standards.toml example validates,
//! and examples/results.sh writes a results file that the results schema
//! and `trew report` accept. Each test has a twin that is refused or
//! fails.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

use crate::support::{assert_exit, json_of, repository, trew};

/// Returns the path of `relative` from the repository's root.
fn root_file(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relative)
}

/// Returns the text of `relative` from the repository's root.
fn root_text(relative: &str) -> String {
    std::fs::read_to_string(root_file(relative)).unwrap()
}

/// Returns the first fenced block of `language` in docs/guide.md.
fn guide_block(language: &str) -> String {
    let guide = root_text("docs/guide.md");
    let fence = format!("```{language}\n");
    let start = guide
        .find(&fence)
        .unwrap_or_else(|| panic!("docs/guide.md has no {fence:?} block"))
        + fence.len();
    let end = start + guide[start..].find("```").unwrap();
    guide[start..end].to_owned()
}

/// Runs examples/results.sh with `sh` in `dir` and returns what it printed.
fn run_script(dir: &Path) -> Value {
    let output = Command::new("/bin/sh")
        .arg(root_file("examples/results.sh"))
        .current_dir(dir)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .output()
        .unwrap();
    assert_exit(&output, 0);
    serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|error| panic!("{error}: {}", String::from_utf8_lossy(&output.stdout)))
}

/// Returns each way `document` breaks schemas/trew-results-v1.schema.json.
fn schema_problems(document: &Value) -> Vec<String> {
    let schema: Value =
        serde_json::from_str(&root_text("schemas/trew-results-v1.schema.json")).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    validator
        .iter_errors(document)
        .map(|error| format!("{error} at {}", error.instance_path()))
        .collect()
}

/// A repository with the guide's two scripted rules, and `files` besides.
fn scripted(files: &[(&str, &str)]) -> tempfile::TempDir {
    let mut all = vec![("standards.toml", GUIDE_RULES)];
    all.extend_from_slice(files);
    repository(&all)
}

/// The rules examples/results.sh checks, as the guide declares them.
const GUIDE_RULES: &str = "schema = \"trew/standards/v1\"\nrepository = \"acme/widgets\"\nset = \"acme/standards\"\n\n[[rule]]\nid = \"readme\"\ntext = \"The README says how to run the tests.\"\ncheck = \"examples/results.sh\"\n\n[[rule]]\nid = \"licence\"\ntext = \"The repository has a licence.\"\ncheck = \"examples/results.sh\"\n";

/// Returns the state of `rule` in the rows `trew report --json` printed.
fn state_of(rows: &Value, rule: &str) -> String {
    rows["data"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["rule"] == rule)
        .unwrap_or_else(|| panic!("no row {rule} in {rows:#}"))["state"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[test]
fn the_example_script_writes_results_that_the_schema_and_trew_report_accept() {
    let dir = scripted(&[
        ("README.md", "Run the tests with `cargo test`.\n"),
        ("LICENSE", "MIT\n"),
    ]);
    let document = run_script(dir.path());
    let problems = schema_problems(&document);
    assert!(problems.is_empty(), "{problems:#?}");
    std::fs::write(dir.path().join("results.json"), document.to_string()).unwrap();
    let output = trew(
        dir.path(),
        &["report", "--results", "results.json", "--json"],
    );
    assert_exit(&output, 0);
    let rows = json_of(&output);
    assert_eq!(state_of(&rows, "local/readme"), "current");
    assert_eq!(state_of(&rows, "local/licence"), "current");
}

#[test]
fn the_schema_refuses_the_scripts_output_with_a_result_it_does_not_know() {
    let dir = scripted(&[
        ("README.md", "Run the tests with `cargo test`.\n"),
        ("LICENSE", "MIT\n"),
    ]);
    let mut document = run_script(dir.path());
    document["rules"][0]["result"] = Value::from("skipped");
    assert!(!schema_problems(&document).is_empty());
}

#[test]
fn without_a_licence_the_script_reports_the_licence_rule_as_failing() {
    let dir = scripted(&[("README.md", "Run the tests with `cargo test`.\n")]);
    let document = run_script(dir.path());
    let problems = schema_problems(&document);
    assert!(problems.is_empty(), "{problems:#?}");
    std::fs::write(dir.path().join("results.json"), document.to_string()).unwrap();
    let output = trew(
        dir.path(),
        &["report", "--results", "results.json", "--json"],
    );
    assert_exit(&output, 0);
    let rows = json_of(&output);
    assert_eq!(state_of(&rows, "local/licence"), "failing");
    assert_eq!(state_of(&rows, "local/readme"), "current");
}

/// The files the guide's standards.toml example names: its layout folders
/// and the adopted file.
fn guide_repository(with_folders: bool) -> tempfile::TempDir {
    let standards = guide_block("toml");
    let adopted = root_text("rust-standards.toml");
    let mut files = vec![
        ("standards.toml", standards.as_str()),
        ("rust-standards.toml", adopted.as_str()),
        ("README.md", "Run the tests with `cargo test`.\n"),
    ];
    if with_folders {
        files.push(("docs/plans/README.md", "plans\n"));
        files.push(("docs/adr/README.md", "decisions\n"));
    }
    repository(&files)
}

#[test]
fn the_guides_standards_toml_example_validates() {
    let dir = guide_repository(true);
    let output = trew(dir.path(), &["validate"]);
    assert_exit(&output, 0);
}

#[test]
fn the_guides_example_without_its_layout_folders_is_refused() {
    let dir = guide_repository(false);
    let output = trew(dir.path(), &["validate"]);
    assert_exit(&output, 1);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("trew::standards::layout_missing"),
        "{stderr}"
    );
}
