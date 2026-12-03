//! `trew check --out`: the report it writes, the writer `--format` picks,
//! and the earlier file a killed run leaves.

use std::time::{Duration, Instant};

use serde_json::Value;

use crate::support::{
    assert_exit, command, fixture_repository, golden, json_file, normalized, rule, standards, trew,
};

/// Fails with every place where `document` breaks `schema`.
fn assert_valid(schema: &Value, document: &Value) {
    let validator = jsonschema::validator_for(schema).unwrap();
    let problems: Vec<String> = validator
        .iter_errors(document)
        .map(|error| format!("{error} at {}", error.instance_path()))
        .collect();
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn the_report_matches_boards_rules_report_v3_schema_but_for_the_program_name() {
    let body = format!(
        "{}{}{}",
        rule("builds", "\"true\""),
        rule("lints", "\"false\""),
        rule("docs", "\"review\"")
    );
    let dir = standards(&body);
    assert_exit(&trew(dir.path(), &["check", "--out", "report.json"]), 1);
    let report = json_file(&dir.path().join("report.json"));
    let mut schema = json_file(std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/rules-report-v3.schema.json"
    )));
    // Board's schema asks for a bare version number; trew writes
    // `trew <version>`, which compliance-site shows as it is.
    schema["$defs"]["BoardRead"]["properties"]["version"]["pattern"] =
        Value::from("^trew [0-9]+(\\.[0-9]+)*$");
    assert_valid(&schema, &report);
    assert_eq!(report["repository"]["name"], "acme/widgets");
    assert!(report["repository"]["commit"].is_string());
    assert_eq!(report["board"]["rules_from"], "acme/standards");
}

#[test]
fn format_picks_another_writer() {
    let dir = standards(&rule("builds", "\"true\""));
    let output = trew(
        dir.path(),
        &["check", "--out", "rows.json", "--format", "trew/rows/v1"],
    );
    assert_exit(&output, 0);
    let rows = json_file(&dir.path().join("rows.json"));
    assert_eq!(rows[0]["rule"], "local/builds");
    assert_eq!(rows[0]["state"], "current");
}

#[test]
fn a_run_killed_before_the_rename_leaves_the_earlier_report() {
    let dir = standards(&rule("waits", "\"touch started; sleep 30\""));
    let report = dir.path().join("report.json");
    std::fs::write(&report, "the earlier report\n").unwrap();
    let mut child = command(dir.path(), &["check", "--out", "report.json"])
        .spawn()
        .unwrap();
    let started = dir.path().join("started");
    let deadline = Instant::now() + Duration::from_secs(30);
    while !started.exists() {
        assert!(Instant::now() < deadline, "the check never started");
        std::thread::sleep(Duration::from_millis(20));
    }
    child.kill().unwrap();
    child.wait().unwrap();
    assert_eq!(
        std::fs::read_to_string(&report).unwrap(),
        "the earlier report\n"
    );
    let leftovers: Vec<String> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".tmp"))
        .collect();
    assert!(leftovers.is_empty(), "{leftovers:?}");
}

#[test]
fn a_finished_run_replaces_the_earlier_report() {
    let dir = standards(&rule("builds", "\"true\""));
    let report = dir.path().join("report.json");
    std::fs::write(&report, "the earlier report\n").unwrap();
    assert_exit(&trew(dir.path(), &["check", "--out", "report.json"]), 0);
    assert_eq!(json_file(&report)["$type"], "rules/report/v3");
}

#[test]
fn the_report_of_the_fixture_repository_matches_its_golden_file() {
    let dir = fixture_repository();
    let output = trew(dir.path(), &["check", "--out", "report.json"]);
    assert_exit(&output, 1);
    let report = normalized(json_file(&dir.path().join("report.json")));
    golden(
        "tests/golden/report.json",
        &format!("{}\n", serde_json::to_string_pretty(&report).unwrap()),
    );
}
