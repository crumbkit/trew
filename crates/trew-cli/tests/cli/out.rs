//! `trew report --out`: the report it writes, that a write that fails
//! leaves the earlier report, and that trew stops quietly when its
//! standard output closes.

use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::process::Stdio;

use serde_json::Value;

use crate::support::{
    HEAD, assert_exit, command, fixture_repository, golden, json_file, normalized, repository,
    results, rule, standards, trew,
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
    let dir = fixture_repository();
    assert_exit(
        &trew(
            dir.path(),
            &[
                "report",
                "--results",
                "results.json",
                "--out",
                "report.json",
            ],
        ),
        0,
    );
    let report = json_file(&dir.path().join("report.json"));
    let mut schema = json_file(Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../schemas/rules-report-v3.schema.json"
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
fn a_write_that_fails_leaves_the_earlier_report_and_exits_with_1_and_its_writable_twin_replaces_it()
{
    let dir = repository(&[
        ("standards.toml", &format!("{HEAD}{}", rule("readme"))),
        ("out/report.json", "the earlier report\n"),
    ]);
    let out = dir.path().join("out");
    std::fs::set_permissions(&out, std::fs::Permissions::from_mode(0o555)).unwrap();
    let output = trew(dir.path(), &["report", "--out", "out/report.json"]);
    std::fs::set_permissions(&out, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_exit(&output, 1);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("trew::reports::out_failed"), "{stderr}");
    assert_eq!(
        std::fs::read_to_string(out.join("report.json")).unwrap(),
        "the earlier report\n"
    );
    assert_exit(
        &trew(dir.path(), &["report", "--out", "out/report.json"]),
        0,
    );
    assert_eq!(
        json_file(&out.join("report.json"))["$type"],
        "rules/report/v3"
    );
}

#[test]
fn a_run_outside_git_writes_a_report_whose_commit_is_null() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("standards.toml"),
        format!("{HEAD}{}", rule("readme")),
    )
    .unwrap();
    assert_exit(&trew(dir.path(), &["report", "--out", "report.json"]), 0);
    let report = json_file(&dir.path().join("report.json"));
    assert_eq!(report["repository"]["name"], "acme/widgets");
    assert!(report["repository"]["commit"].is_null(), "{report:#}");
    assert!(report["repository"]["committed"].is_null(), "{report:#}");
}

#[test]
fn a_run_inside_git_writes_a_report_with_its_commit() {
    let dir = standards(&rule("readme"));
    assert_exit(&trew(dir.path(), &["report", "--out", "report.json"]), 0);
    let report = json_file(&dir.path().join("report.json"));
    assert!(report["repository"]["commit"].is_string(), "{report:#}");
    assert!(report["repository"]["committed"].is_string(), "{report:#}");
}

#[test]
fn the_report_of_the_fixture_repository_matches_its_golden_file() {
    let dir = fixture_repository();
    let output = trew(
        dir.path(),
        &[
            "report",
            "--results",
            "results.json",
            "--out",
            "report.json",
        ],
    );
    assert_exit(&output, 0);
    let report = normalized(json_file(&dir.path().join("report.json")));
    golden(
        "tests/golden/report.json",
        &format!("{}\n", serde_json::to_string_pretty(&report).unwrap()),
    );
}

#[test]
fn trew_stops_quietly_with_0_when_its_standard_output_closes_and_its_twin_that_is_read_prints_every_row()
 {
    let rules: String = (0..2_000).map(|id| rule(&format!("rule-{id}"))).collect();
    let dir = standards(&rules);
    let mut child = command(dir.path(), &["report"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Closing the only reader before trew writes its more than 64 KiB of
    // rows makes every write after the pipe fills fail with a broken pipe.
    drop(child.stdout.take());
    let output = child.wait_with_output().unwrap();
    assert_exit(&output, 0);
    assert!(
        output.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let read = trew(dir.path(), &["report"]);
    assert_exit(&read, 0);
    assert!(read.stdout.len() > 64 * 1024, "{}", read.stdout.len());
}

#[test]
fn results_supplies_the_rows_of_a_group() {
    let dir = repository(&[
        (
            "standards.toml",
            &format!("{HEAD}[[group]]\nname = \"scan\"\n"),
        ),
        (
            "results.json",
            &results(
                r#"{"id": "scan/secrets", "text": "No secret is committed.", "result": "fail", "output": "a key in .env"}"#,
            ),
        ),
    ]);
    let output = trew(dir.path(), &["report", "--results", "results.json"]);
    assert_exit(&output, 0);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("scan/secrets"), "{stdout}");
    assert!(stdout.contains("a key in .env"), "{stdout}");
}
