//! `trew report` pages its rows with `--limit` and `--all`: the text
//! prints at most 20 rows, failing rows first, and a count line names the
//! command that prints every one, while `--json` keeps up to 1,000 rows.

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
fn report_json_keeps_all_25_rules_without_limit_or_all_as_its_page_holds_1000() {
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

/// The head of a standards.toml that adopts the example standard, whose
/// rules EX-2 and EX-3 no binding names, so they are `not_reported`.
const ADOPTING: &str = "schema = \"trew/standards/v2\"\nrepository = \"acme/widgets\"\nset = \"acme/standards\"\n[[adopt]]\nfile = \"example.toml\"\nindex = \"index.toml\"\n";

/// A map that adopts the profile `base` and binds EX-1 to a review.
const MAP: &str = "schema = \"example-standards/adoption/v1\"\nprofiles = [\"base\"]\n[[binding]]\nrule = \"EX-1\"\nchecks = [\"review\"]\n";

/// The index: EX-1, EX-2 and EX-3 in the profile `base`.
const INDEX: &str = "schema = \"trew/index/v3\"\nstandard = \"example-standards\"\nsource = \"acme/example-standards\"\ncommit = \"1111111111111111111111111111111111111111\"\ngroups_commit = \"2222222222222222222222222222222222222222\"\n\n[groups]\n\"testing\" = \"Tests\"\n\n[rules]\n\"EX-1\" = { group = \"testing\", profile = \"base\" }\n\"EX-2\" = { group = \"testing\", profile = \"base\" }\n\"EX-3\" = { group = \"testing\", profile = \"base\" }\n";

/// Returns a repository with 21 passing rules declared first, then two
/// failing ones, `local/z-fail-a` and `local/z-fail-b`, and the example
/// standard's three rules, which are stale or not_reported.
fn mixed_rules() -> tempfile::TempDir {
    let mut rules: String = (0..21).map(|n| rule(&format!("pass-{n:02}"))).collect();
    rules.push_str(&rule("z-fail-a"));
    rules.push_str(&rule("z-fail-b"));
    let mut entries: Vec<String> = (0..21)
        .map(|n| format!("{{\"id\": \"local/pass-{n:02}\", \"result\": \"pass\"}}"))
        .collect();
    entries.push("{\"id\": \"local/z-fail-a\", \"result\": \"fail\"}".to_owned());
    entries.push("{\"id\": \"local/z-fail-b\", \"result\": \"fail\"}".to_owned());
    repository(&[
        ("standards.toml", &format!("{ADOPTING}{rules}")),
        ("results.json", &results(&entries.join(", "))),
        ("example.toml", MAP),
        ("index.toml", INDEX),
    ])
}

/// Returns each rule and its state, as `trew report --all --json` prints
/// them.
fn every_rule(dir: &Path) -> Vec<(String, String)> {
    json_of(&report(dir, &["--all", "--json"]))["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["rule"].as_str().unwrap().to_owned(),
                row["state"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn report_text_cut_to_20_rules_shows_failing_rules_then_every_other_rule_that_needs_attention_before_current_ones()
 {
    let dir = mixed_rules();
    let all = every_rule(dir.path());
    assert_eq!(all.len(), 26, "{all:?}");
    let attention: Vec<&String> = all
        .iter()
        .filter(|(_, state)| !matches!(state.as_str(), "current" | "opted_out" | "not_applicable"))
        .map(|(rule, _)| rule)
        .collect();
    assert!(
        all.iter().any(|(_, state)| state == "not_reported"),
        "{all:?}"
    );
    let output = report(dir.path(), &[]);
    assert_exit(&output, 0);
    let shown: Vec<(String, String)> = printed(&output)[1..]
        .iter()
        .map(|line| {
            let mut words = line.split_whitespace();
            let state = words.next().unwrap().to_owned();
            (state, words.next().unwrap().to_owned())
        })
        .collect();
    assert_eq!(shown.len(), 20, "{shown:?}");
    assert_eq!(shown[0].0, "failing");
    assert_eq!(shown[1].0, "failing");
    let first_current = shown
        .iter()
        .position(|(state, _)| state == "current")
        .unwrap();
    assert_eq!(first_current, attention.len(), "{shown:?}");
    for rule in attention {
        assert!(
            shown[..first_current].iter().any(|(_, name)| name == rule),
            "{rule} is not shown before the current rules: {shown:?}"
        );
    }
    assert_eq!(
        first_said(&output),
        "20 of 26 rules; `trew report --results results.json --all` prints every one"
    );
}

#[test]
fn report_gate_and_out_read_every_rule_when_the_text_shows_one() {
    let dir = mixed_rules();
    let gated = report(dir.path(), &["--gate", "--limit", "1", "--out", "one.json"]);
    assert_exit(&gated, 1);
    let said = String::from_utf8_lossy(&gated.stderr);
    assert!(said.contains("2 of the rules"), "{said}");
    assert_exit(&report(dir.path(), &["--all", "--out", "all.json"]), 0);
    let ids = |file: &str| -> Vec<String> {
        crate::support::json_file(&dir.path().join(file))["rules"]
            .as_array()
            .unwrap()
            .iter()
            .map(|rule| rule["id"].as_str().unwrap_or_default().to_owned())
            .collect()
    };
    assert_eq!(ids("one.json"), ids("all.json"));
    assert!(ids("one.json").len() >= 26, "{:?}", ids("one.json"));
}
