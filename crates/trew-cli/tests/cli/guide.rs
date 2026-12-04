//! What docs/guide.md shows a team: its standards.toml example validates,
//! and examples/results.sh writes a results file that the results schema
//! and `trew report` accept. Each test has a twin that is refused or
//! fails.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

use crate::support::{assert_exit, clone_of, json_of, repository, trew};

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

/// Returns each fenced block of `language` in docs/guide.md, in order.
fn guide_blocks(language: &str) -> Vec<String> {
    let guide = root_text("docs/guide.md");
    let fence = format!("```{language}\n");
    let mut blocks = Vec::new();
    let mut rest = guide.as_str();
    while let Some(found) = rest.find(&fence) {
        let start = found + fence.len();
        let end = start + rest[start..].find("```").unwrap();
        blocks.push(rest[start..end].to_owned());
        rest = &rest[end + 3..];
    }
    blocks
}

/// Returns the first fenced block of `language` in docs/guide.md that
/// starts with `first_line`.
fn guide_block(language: &str, first_line: &str) -> String {
    guide_blocks(language)
        .into_iter()
        .find(|block| block.starts_with(first_line))
        .unwrap_or_else(|| {
            panic!("docs/guide.md has no {language} block that starts with {first_line:?}")
        })
}

/// The guide's standards.toml example.
fn guide_standards() -> String {
    guide_block("toml", "schema = \"trew/standards/v1\"")
}

/// The smallest adoption map, as the guide shows it.
fn guide_adoption_map() -> String {
    guide_block("toml", "schema = \"acme-standards/adoption/v1\"")
}

/// The smallest index, as the guide shows it.
fn guide_index() -> String {
    guide_block("toml", "schema = \"trew/index/v2\"")
}

/// The `[[adopt]]` table of the guide's example, which a team that adopts
/// no standard drops.
const GUIDE_ADOPT: &str =
    "[[adopt]]\nfile = \"acme-standards.toml\"\nindex = \"standards/acme-standards.toml\"\n\n";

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

/// A repository that holds the guide's standards.toml example, its layout
/// folders and the adoption map the guide shows, and `files` besides.
fn scripted(files: &[(&str, &str)]) -> tempfile::TempDir {
    let standards = guide_standards();
    let map = guide_adoption_map();
    let index = guide_index();
    let mut all = vec![
        ("standards.toml", standards.as_str()),
        ("acme-standards.toml", map.as_str()),
        ("standards/acme-standards.toml", index.as_str()),
        ("docs/plans/README.md", "plans\n"),
        ("docs/adr/README.md", "decisions\n"),
    ];
    all.extend_from_slice(files);
    repository(&all)
}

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

/// A repository with the guide's standards.toml example, the adoption map
/// and index the guide shows, and the layout folders when `with_folders`
/// is true.
fn guide_repository(with_folders: bool) -> tempfile::TempDir {
    let standards = guide_standards();
    let map = guide_adoption_map();
    let index = guide_index();
    let mut files = vec![
        ("standards.toml", standards.as_str()),
        ("acme-standards.toml", map.as_str()),
        ("standards/acme-standards.toml", index.as_str()),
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

#[test]
fn a_fresh_clone_keeps_layout_folders_that_hold_a_file_and_validates() {
    let dir = guide_repository(true);
    let clone = clone_of(dir.path());
    let output = trew(clone.path(), &["validate"]);
    assert_exit(&output, 0);
}

#[test]
fn a_fresh_clone_loses_empty_layout_folders_and_is_refused() {
    let dir = guide_repository(false);
    std::fs::create_dir_all(dir.path().join("docs/plans")).unwrap();
    std::fs::create_dir_all(dir.path().join("docs/adr")).unwrap();
    let output = trew(dir.path(), &["validate"]);
    assert_exit(&output, 0);
    let clone = clone_of(dir.path());
    let output = trew(clone.path(), &["validate"]);
    assert_exit(&output, 1);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("trew::standards::layout_missing"),
        "{stderr}"
    );
}

#[test]
fn the_guides_example_without_its_adopt_table_validates_with_no_adoption_map() {
    let example = guide_standards();
    assert!(example.contains(GUIDE_ADOPT), "{example}");
    let standards = example.replace(GUIDE_ADOPT, "");
    let dir = repository(&[
        ("standards.toml", standards.as_str()),
        ("docs/plans/README.md", "plans\n"),
        ("docs/adr/README.md", "decisions\n"),
    ]);
    let output = trew(dir.path(), &["validate"]);
    assert_exit(&output, 0);
}

#[test]
fn the_guides_example_without_the_adoption_map_is_refused() {
    let standards = guide_standards();
    let dir = repository(&[
        ("standards.toml", standards.as_str()),
        ("docs/plans/README.md", "plans\n"),
        ("docs/adr/README.md", "decisions\n"),
    ]);
    let output = trew(dir.path(), &["validate"]);
    assert_exit(&output, 1);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("trew::standards::adopted_missing"),
        "{stderr}"
    );
}

#[test]
fn without_a_readme_the_script_reports_the_readme_rule_as_failing() {
    let dir = scripted(&[("LICENSE", "MIT\n")]);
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
    assert_eq!(state_of(&rows, "local/readme"), "failing");
    assert_eq!(state_of(&rows, "local/licence"), "current");
}
