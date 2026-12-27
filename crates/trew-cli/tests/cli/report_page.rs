//! `trew report` pages its rows with `--limit` and `--all`: the text
//! prints at most 20 rows, failing rows first, and a count line names the
//! command that prints every one, while `--json` keeps every row.

use std::path::Path;
use std::process::Output;

use crate::support::{HEAD, assert_exit, json_of, repository, results, rule, trew};

/// Returns a repository with 25 rules, of which `results.json` fails the
/// last, `local/rule-24`, and says nothing of the other 24, which are
/// stale.
fn twenty_five_rules() -> tempfile::TempDir {
    let rules: String = (0..25).map(|n| rule(&format!("rule-{n:02}"))).collect();
    repository(&[
        ("standards.toml", &format!("{HEAD}{rules}")),
        (
            "results.json",
            &results("{\"id\": \"local/rule-24\", \"result\": \"fail\"}"),
        ),
    ])
}

/// Runs `trew report` with the results file and `extra` in `dir`.
fn report(dir: &Path, extra: &[&str]) -> Output {
    let mut words = vec!["report", "--results", "results.json"];
    words.extend_from_slice(extra);
    trew(dir, &words)
}

/// Returns the header and the rule rows that the run printed on standard
/// output, without the lines that a row prints under it, which are
/// indented.
fn printed(output: &Output) -> Vec<String> {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|line| !line.starts_with(' '))
        .map(str::to_owned)
        .collect()
}

/// Returns the first line that the run printed on standard error.
fn first_said(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr)
        .lines()
        .next()
        .unwrap_or_default()
        .to_owned()
}

#[test]
fn report_text_prints_the_failing_rule_first_and_20_rows_with_a_count_line_naming_all() {
    let dir = twenty_five_rules();
    let output = report(dir.path(), &[]);
    assert_exit(&output, 0);
    let lines = printed(&output);
    assert_eq!(lines.len(), 21, "a header and 20 rows: {lines:?}");
    assert!(lines[1].starts_with("failing"), "{lines:?}");
    assert!(lines[1].contains("local/rule-24"), "{lines:?}");
    assert_eq!(
        first_said(&output),
        "20 of 25 rules; `trew report --results results.json --all` prints every one"
    );
}

#[test]
fn report_with_all_prints_every_rule_and_no_count_line() {
    let dir = twenty_five_rules();
    let output = report(dir.path(), &["--all"]);
    assert_exit(&output, 0);
    assert_eq!(printed(&output).len(), 26);
    assert!(first_said(&output).starts_with("1 rule is failing and 24 are stale."));
}

#[test]
fn report_with_a_typed_limit_prints_that_many_rows() {
    let dir = twenty_five_rules();
    let output = report(dir.path(), &["--limit", "3"]);
    assert_exit(&output, 0);
    assert_eq!(printed(&output).len(), 4);
    assert_eq!(
        first_said(&output),
        "3 of 25 rules; `trew report --results results.json --all` prints every one"
    );
}

#[test]
fn report_json_keeps_every_rule_without_limit_or_all() {
    let dir = twenty_five_rules();
    let json = json_of(&report(dir.path(), &["--json"]));
    assert_eq!(json["data"].as_array().unwrap().len(), 25);
    assert_eq!(json["truncated"], false);
    assert_eq!(json["total"], 25);
}

#[test]
fn report_gate_exits_with_1_for_a_failing_rule_whatever_the_limit() {
    let dir = twenty_five_rules();
    assert_exit(&report(dir.path(), &["--gate", "--limit", "1"]), 1);
    assert_exit(&report(dir.path(), &["--gate"]), 1);
}
