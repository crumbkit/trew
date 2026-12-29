//! `trew ci cost`, which reads an export of GitHub Actions job records and
//! prints what each check cost and caught.

use std::io::Write as _;
use std::path::Path;
use std::process::Stdio;

use serde_json::{Value, json};

use crate::support::{assert_exit, command, golden, json_of, repository, trew};

/// The fixture's job records: `lint` alone fails commit a1 beside a `gate`
/// job that repeats it, and b2 passes it; `test (1/2)` fails b2 and its
/// rerun passes; main runs every check once, and `docs` is still running.
fn jobs() -> String {
    std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ci-cost/jobs.jsonl"),
    )
    .unwrap()
}

/// The rows of the fixture with `gate` left out.
fn expected() -> Value {
    json!([
        {"check": "test", "commits": 2, "failed": 1, "sole_catches": 0, "flaky": 1, "runner_hours": 3.5, "per_100_hours": 0.0},
        {"check": "lint", "commits": 2, "failed": 1, "sole_catches": 1, "flaky": 0, "runner_hours": 0.3, "per_100_hours": 333.33}
    ])
}

#[test]
fn ci_cost_prints_one_row_per_check_with_the_fewest_catches_per_hour_first() {
    let dir = repository(&[("jobs.jsonl", &jobs())]);
    let output = trew(
        dir.path(),
        &[
            "ci",
            "cost",
            "--jobs",
            "jobs.jsonl",
            "--exclude",
            "gate",
            "--json",
        ],
    );
    assert_exit(&output, 0);
    let document = json_of(&output);
    assert_eq!(document["schema"], "trew/ci-cost/v1");
    assert_eq!(document["data"], expected(), "{document:#}");
}

#[test]
fn a_gate_job_that_is_not_excluded_leaves_no_check_the_only_failure() {
    let dir = repository(&[("jobs.jsonl", &jobs())]);
    let output = trew(
        dir.path(),
        &["ci", "cost", "--jobs", "jobs.jsonl", "--json"],
    );
    assert_exit(&output, 0);
    let rows = json_of(&output)["data"].clone();
    let lint = rows
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["check"] == "lint")
        .unwrap();
    assert_eq!(lint["sole_catches"], 0, "{rows:#}");
}

#[test]
fn long_adds_main_runs_and_the_first_and_last_start() {
    let dir = repository(&[("jobs.jsonl", &jobs())]);
    let output = trew(
        dir.path(),
        &[
            "ci",
            "cost",
            "--jobs",
            "jobs.jsonl",
            "--exclude",
            "gate",
            "--json",
            "--long",
        ],
    );
    assert_exit(&output, 0);
    let lint = json_of(&output)["data"][1].clone();
    assert_eq!(lint["main_runs"], 1, "{lint:#}");
    assert_eq!(lint["first_seen"], "2026-12-01T00:00:00Z");
    assert_eq!(lint["last_seen"], "2026-12-01T03:20:00Z");
}

#[test]
fn another_main_branch_is_named_with_main() {
    let dir = repository(&[("jobs.jsonl", &jobs())]);
    let output = trew(
        dir.path(),
        &[
            "ci",
            "cost",
            "--jobs",
            "jobs.jsonl",
            "--exclude",
            "gate",
            "--main",
            "trunk",
            "--json",
            "--long",
        ],
    );
    assert_exit(&output, 0);
    let lint = json_of(&output)["data"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["check"] == "lint")
        .cloned()
        .unwrap();
    assert_eq!(lint["main_runs"], 0, "{lint:#}");
    assert_eq!(lint["commits"], 3, "{lint:#}");
}

#[test]
fn ci_cost_reads_job_records_from_standard_input() {
    let dir = repository(&[("standards.toml", "")]);
    let mut child = command(
        dir.path(),
        &["ci", "cost", "--jobs", "-", "--exclude", "gate", "--json"],
    )
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(jobs().as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert_exit(&output, 0);
    assert_eq!(json_of(&output)["data"], expected());
}

#[test]
fn the_text_lists_the_checks_and_its_notes_end_with_the_running_jobs_and_the_warning() {
    let dir = repository(&[("jobs.jsonl", &jobs())]);
    let output = trew(
        dir.path(),
        &["ci", "cost", "--jobs", "jobs.jsonl", "--exclude", "gate"],
    );
    assert_exit(&output, 0);
    let text = String::from_utf8(output.stdout).unwrap();
    golden("tests/golden/ci-cost/text.txt", &text);
    let notes = String::from_utf8(output.stderr).unwrap();
    assert!(
        notes.contains("1 job was still running and is not counted."),
        "{notes}"
    );
    assert!(
        notes.ends_with(
            "may still prevent mistakes; these counts give no verdict on keeping or dropping one.\n"
        ),
        "{notes}"
    );
}

#[test]
fn a_malformed_line_exits_with_1_and_names_its_line() {
    let text = format!("{}{{\"name\": \"lint\"}}\n", jobs());
    let dir = repository(&[("jobs.jsonl", &text)]);
    let output = trew(
        dir.path(),
        &["ci", "cost", "--jobs", "jobs.jsonl", "--json"],
    );
    assert_exit(&output, 1);
    let failure = json_of(&output);
    assert_eq!(failure["code"], "trew::ci::invalid", "{failure:#}");
    assert_eq!(failure["fields"]["line"], 15, "{failure:#}");
    assert_eq!(failure["fields"]["file"], "jobs.jsonl", "{failure:#}");
    let recovery = failure.to_string();
    assert!(recovery.contains("gh recipe"), "{failure:#}");
}

#[test]
fn job_records_past_64_mib_are_refused_before_they_are_read() {
    let dir = repository(&[("standards.toml", "")]);
    let file = std::fs::File::create(dir.path().join("jobs.jsonl")).unwrap();
    file.set_len(64 * 1024 * 1024 + 1).unwrap();
    let output = trew(
        dir.path(),
        &["ci", "cost", "--jobs", "jobs.jsonl", "--json"],
    );
    assert_exit(&output, 1);
    let failure = json_of(&output);
    assert_eq!(failure["code"], "trew::ci::too_large", "{failure:#}");
    assert!(
        failure.to_string().contains("shorter window"),
        "{failure:#}"
    );
}

#[test]
fn a_missing_file_is_unreadable() {
    let dir = repository(&[("standards.toml", "")]);
    let output = trew(
        dir.path(),
        &["ci", "cost", "--jobs", "absent.jsonl", "--json"],
    );
    assert_exit(&output, 1);
    assert_eq!(json_of(&output)["code"], "trew::ci::unreadable");
}
