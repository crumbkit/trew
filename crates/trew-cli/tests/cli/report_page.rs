//! `trew report` opens its text with a summary of every rule by state and
//! lists only the rules that need attention, at most 17 without `--limit`
//! or `--all`, and a count line names the command that prints every rule,
//! while `--json` keeps up to 1,000 rows and the summary.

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
fn report_text_of_25_rules_that_need_attention_prints_the_summary_and_17_of_them_with_a_count_line_naming_all()
 {
    let dir = twenty_five_rules();
    let output = report(dir.path(), &[]);
    assert_exit(&output, 0);
    let lines = printed(&output);
    assert_eq!(lines[0], "25 rules: 1 failing, 24 stale");
    assert_eq!(
        lines.len(),
        19,
        "a summary, a header and 17 rows: {lines:?}"
    );
    assert!(lines[2].starts_with("failing"), "{lines:?}");
    assert!(lines[2].contains("local/rule-24"), "{lines:?}");
    assert_eq!(
        first_said(&output),
        "17 of 25 rules; `trew report --results results.json --all` prints every one"
    );
}

#[test]
fn report_with_all_prints_the_summary_and_every_rule_and_no_count_line() {
    let dir = twenty_five_rules();
    let output = report(dir.path(), &["--all"]);
    assert_exit(&output, 0);
    assert_eq!(printed(&output).len(), 27);
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

#[test]
fn report_with_a_typed_limit_prints_that_many_rows() {
    let dir = twenty_five_rules();
    let output = report(dir.path(), &["--limit", "3"]);
    assert_exit(&output, 0);
    assert_eq!(printed(&output).len(), 5);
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

#[test]
fn report_text_of_30_failing_rules_prints_17_of_them() {
    let rules: String = (0..30).map(|n| rule(&format!("rule-{n:02}"))).collect();
    let entries: Vec<String> = (0..30)
        .map(|n| format!("{{\"id\": \"local/rule-{n:02}\", \"result\": \"fail\"}}"))
        .collect();
    let dir = repository(&[
        ("standards.toml", &format!("{HEAD}{rules}")),
        ("results.json", &results(&entries.join(", "))),
    ]);
    let output = report(dir.path(), &[]);
    assert_exit(&output, 0);
    let lines = printed(&output);
    assert_eq!(lines[0], "30 rules: 30 failing");
    assert_eq!(lines.len(), 19, "{lines:?}");
    assert_eq!(
        first_said(&output),
        "17 of 30 rules; `trew report --results results.json --all` prints every one"
    );
}

#[test]
fn report_text_with_a_typed_limit_of_1000_prints_17_rows_as_its_default_does() {
    let dir = twenty_five_rules();
    let output = report(dir.path(), &["--limit", "1000"]);
    assert_exit(&output, 0);
    assert_eq!(printed(&output).len(), 19);
    let output = report(dir.path(), &["--limit", "999"]);
    assert_eq!(printed(&output).len(), 27);
}

#[test]
fn report_text_of_current_rules_prints_the_summary_alone_and_a_count_line_of_0() {
    let dir = repository(&[
        (
            "standards.toml",
            &format!("{HEAD}{}{}", rule("lints"), rule("docs")),
        ),
        (
            "results.json",
            &results(
                r#"{"id": "local/lints", "result": "pass"}, {"id": "local/docs", "result": "pass"}"#,
            ),
        ),
    ]);
    let output = report(dir.path(), &[]);
    assert_exit(&output, 0);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "2 rules: 2 current\n"
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "0 of 2 rules; `trew report --results results.json --all` prints every one\n"
    );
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
fn report_text_opens_with_the_summary_and_lists_only_the_rules_that_need_attention() {
    let dir = mixed_rules();
    let all = every_rule(dir.path());
    assert_eq!(all.len(), 26, "{all:?}");
    let attention: Vec<&String> = all
        .iter()
        .filter(|(_, state)| !matches!(state.as_str(), "current" | "opted_out" | "not_applicable"))
        .map(|(rule, _)| rule)
        .collect();
    let output = report(dir.path(), &[]);
    assert_exit(&output, 0);
    let lines = printed(&output);
    assert_eq!(
        lines[0],
        "26 rules: 21 current, 2 failing, 1 stale, 2 not reported"
    );
    assert!(lines[1].starts_with("STATE"), "{lines:?}");
    let shown: Vec<(String, String)> = lines[2..]
        .iter()
        .map(|line| {
            let mut words = line.split_whitespace();
            let state = words.next().unwrap().to_owned();
            (state, words.next().unwrap().to_owned())
        })
        .collect();
    assert_eq!(shown.len(), attention.len(), "{shown:?}");
    assert_eq!(shown[0].0, "failing");
    assert_eq!(shown[1].0, "failing");
    assert!(
        shown.iter().all(|(state, _)| state != "current"),
        "{shown:?}"
    );
    for rule in attention {
        assert!(
            shown.iter().any(|(_, name)| name == rule),
            "{rule} is not shown: {shown:?}"
        );
    }
    let said: Vec<String> = String::from_utf8_lossy(&output.stderr)
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(
        said,
        [
            "5 of 26 rules; `trew report --results results.json --all` prints every one",
            "Bind each not_reported rule in its adoption map, or name it in [[opt_out]] or [[not_applicable]] in standards.toml with a reason.",
        ]
    );
}

#[test]
fn report_with_limit_1_says_the_count_line_first() {
    let dir = mixed_rules();
    let output = report(dir.path(), &["--limit", "1"]);
    assert_exit(&output, 0);
    assert_eq!(printed(&output).len(), 3);
    assert_eq!(
        first_said(&output),
        "1 of 26 rules; `trew report --results results.json --all` prints every one"
    );
}

#[test]
fn report_json_holds_the_summary_counts_and_every_rule_as_trew_report_v3() {
    let dir = mixed_rules();
    let json = json_of(&report(dir.path(), &["--json"]));
    assert_eq!(json["schema"], "trew/report/v3");
    assert_eq!(json["data"].as_array().unwrap().len(), 26);
    assert_eq!(
        json["summary"],
        serde_json::json!({
            "rules": 26,
            "current": 21,
            "failing": 2,
            "not_readable": 0,
            "stale": 1,
            "not_reported": 2,
            "opted_out": 0,
            "not_applicable": 0,
        })
    );
}

#[test]
fn report_gate_and_out_read_every_rule_when_the_text_shows_one() {
    let dir = mixed_rules();
    let gated = report(dir.path(), &["--gate", "--limit", "1", "--out", "one.json"]);
    assert_exit(&gated, 1);
    let summary = String::from_utf8_lossy(&gated.stdout);
    assert!(
        summary.starts_with("26 rules: 21 current, 2 failing,"),
        "{summary}"
    );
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
