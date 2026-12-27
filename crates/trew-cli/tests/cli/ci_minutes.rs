//! `trew ci minutes`, which reads an export of GitHub Actions job records
//! and prints each pull request commit's test minutes and their median.

use std::io::Write as _;
use std::path::Path;
use std::process::Stdio;

use serde_json::{Value, json};

use crate::support::{assert_exit, command, golden, json_of, repository, trew};

/// The job records of `trew ci cost`'s fixture: on commit a1 both parts of
/// `test` pass in 30 minutes each and `lint` fails; on b2 `test (1/2)`
/// fails its first attempt and its rerun passes; main runs every check.
fn jobs() -> String {
    std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ci-cost/jobs.jsonl"),
    )
    .unwrap()
}

/// The rows of the fixture with `test` as the one test check.
fn expected() -> Value {
    json!([
        {"commit": "b2", "branch": "feature", "minutes": 60.0, "rerun_minutes": 30.0, "counted": false},
        {"commit": "a1", "branch": "feature", "minutes": 60.0, "rerun_minutes": 0.0, "counted": true}
    ])
}

#[test]
fn ci_minutes_prints_each_commit_newest_first_and_the_median_of_the_counted_ones() {
    let dir = repository(&[("jobs.jsonl", &jobs())]);
    let output = trew(
        dir.path(),
        &[
            "ci",
            "minutes",
            "--jobs",
            "jobs.jsonl",
            "--check",
            "test",
            "--json",
        ],
    );
    assert_exit(&output, 0);
    let document = json_of(&output);
    assert_eq!(document["schema"], "trew/ci-minutes/v1");
    assert_eq!(document["data"], expected(), "{document:#}");
    assert_eq!(
        document["summary"],
        json!({"median_minutes": 60.0, "commits": 1}),
        "{document:#}"
    );
}

#[test]
fn a_commit_counts_only_when_every_named_check_passed_its_first_attempt() {
    let dir = repository(&[("jobs.jsonl", &jobs())]);
    let output = trew(
        dir.path(),
        &[
            "ci",
            "minutes",
            "--jobs",
            "jobs.jsonl",
            "--check",
            "test",
            "--check",
            "lint",
            "--json",
        ],
    );
    assert_exit(&output, 0);
    let document = json_of(&output);
    assert_eq!(document["data"][1]["minutes"], 66.0, "{document:#}");
    assert_eq!(document["data"][1]["counted"], false, "{document:#}");
    assert_eq!(
        document["summary"],
        json!({"median_minutes": null, "commits": 0}),
        "{document:#}"
    );
}

#[test]
fn long_adds_when_each_commit_started() {
    let dir = repository(&[("jobs.jsonl", &jobs())]);
    let output = trew(
        dir.path(),
        &[
            "ci",
            "minutes",
            "--jobs",
            "jobs.jsonl",
            "--check",
            "test",
            "--json",
            "--long",
        ],
    );
    assert_exit(&output, 0);
    let a1 = json_of(&output)["data"][1].clone();
    assert_eq!(a1["started"], "2026-12-01T00:00:00Z", "{a1:#}");
}

#[test]
fn ci_minutes_reads_job_records_from_standard_input() {
    let dir = repository(&[("standards.toml", "")]);
    let mut child = command(
        dir.path(),
        &["ci", "minutes", "--jobs", "-", "--check", "test", "--json"],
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
fn the_text_starts_with_the_median_and_lists_the_commits() {
    let dir = repository(&[("jobs.jsonl", &jobs())]);
    let output = trew(
        dir.path(),
        &["ci", "minutes", "--jobs", "jobs.jsonl", "--check", "test"],
    );
    assert_exit(&output, 0);
    let text = String::from_utf8(output.stdout).unwrap();
    golden("tests/golden/ci-minutes/text.txt", &text);
    assert!(
        text.starts_with("median: 60.0 minutes over 1 commit\n"),
        "{text}"
    );
}

#[test]
fn a_malformed_line_exits_with_1_and_names_its_line() {
    let text = format!("{}{{\"name\": \"test\"}}\n", jobs());
    let dir = repository(&[("jobs.jsonl", &text)]);
    let output = trew(
        dir.path(),
        &[
            "ci",
            "minutes",
            "--jobs",
            "jobs.jsonl",
            "--check",
            "test",
            "--json",
        ],
    );
    assert_exit(&output, 1);
    let failure = json_of(&output);
    assert_eq!(failure["code"], "trew::ci::invalid", "{failure:#}");
    assert_eq!(failure["fields"]["line"], 15, "{failure:#}");
    assert_eq!(failure["fields"]["file"], "jobs.jsonl", "{failure:#}");
}

#[test]
fn a_check_must_be_named() {
    let dir = repository(&[("jobs.jsonl", &jobs())]);
    let output = trew(dir.path(), &["ci", "minutes", "--jobs", "jobs.jsonl"]);
    assert_exit(&output, 2);
}

#[test]
fn a_median_over_several_commits_says_commits() {
    // `lint` passes its first attempt on b2 alone; a copy of b2 as c3
    // makes a second counted commit.
    let c3: String = jobs()
        .lines()
        .filter(|line| line.contains(r#""head_sha": "b2""#))
        .map(|line| line.replace(r#""head_sha": "b2""#, r#""head_sha": "c3""#) + "\n")
        .collect();
    let dir = repository(&[("jobs.jsonl", &format!("{}{c3}", jobs()))]);
    let output = trew(
        dir.path(),
        &["ci", "minutes", "--jobs", "jobs.jsonl", "--check", "lint"],
    );
    assert_exit(&output, 0);
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(
        text.starts_with("median: 6.0 minutes over 2 commits\n"),
        "{text}"
    );
}
