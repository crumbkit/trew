//! One test for each result and review state, each with a twin: the
//! result the report writes, and that `trew report` exits with 0 once the
//! report is written, whatever the rules say.

use serde_json::Value;

use crate::support::{
    HEAD, assert_exit, json_of, report_rule, repository, results, rule, standards, trew,
};

/// Returns a repository with the rule `local/lints` and `results.json`
/// holding `entry`.
fn lints_with(entry: &str) -> tempfile::TempDir {
    repository(&[
        ("standards.toml", &format!("{HEAD}{}", rule("lints"))),
        ("results.json", &results(entry)),
    ])
}

/// The arguments that read `results.json`.
const RESULTS: &[&str] = &["--results", "results.json"];

#[test]
fn pass_is_within_and_its_failing_twin_is_over() {
    let dir = lints_with(r#"{"id": "local/lints", "result": "pass"}"#);
    let row = report_rule(dir.path(), RESULTS, "/rules/local/lints");
    assert_eq!(row["result"], "within");
    assert_eq!(row["code"], Value::Null);
    let twin = lints_with(r#"{"id": "local/lints", "result": "fail", "output": "error: x"}"#);
    let row = report_rule(twin.path(), RESULTS, "/rules/local/lints");
    assert_eq!(row["result"], "over");
    assert_eq!(row["code"], Value::Null);
}

#[test]
fn not_run_is_unreadable_with_its_code_and_its_passing_twin_is_within() {
    let dir = lints_with(
        r#"{"id": "local/lints", "result": "not_run", "code": "team::lints::timeout", "message": "slow"}"#,
    );
    let row = report_rule(dir.path(), RESULTS, "/rules/local/lints");
    assert_eq!(row["result"], "unreadable");
    assert_eq!(row["code"], "team::lints::timeout");
    let twin = lints_with(r#"{"id": "local/lints", "result": "pass"}"#);
    assert_eq!(
        report_rule(twin.path(), RESULTS, "/rules/local/lints")["result"],
        "within"
    );
}

/// Returns the day `days` days before today, as standards.toml writes it,
/// so a review written with it is in date or stale whatever day the test
/// runs.
fn days_ago(days: i64) -> String {
    let today = jiff::Timestamp::now()
        .to_zoned_datetime(jiff::tz::TimeZone::UTC)
        .date();
    today
        .checked_sub(jiff::Span::new().days(days))
        .unwrap()
        .to_string()
}

/// Returns a standards.toml body with the rule `local/docs`, reviewed on
/// `on` if given, which stays in date for `days`.
fn docs_reviewed(on: Option<&str>, days: u32) -> String {
    let mut body = format!("{}max_age_days = {days}\n", rule("docs"));
    if let Some(on) = on {
        body.push_str(&format!(
            "[[review]]\nrule = \"local/docs\"\nby = \"a.person\"\non = {on}\n"
        ));
    }
    body
}

#[test]
fn a_review_in_date_is_within_and_its_stale_twin_is_stale() {
    let dir = standards(&docs_reviewed(Some(&days_ago(10)), 90));
    assert_eq!(
        report_rule(dir.path(), &[], "/rules/local/docs")["result"],
        "within"
    );
    let twin = standards(&docs_reviewed(Some(&days_ago(100)), 90));
    assert_eq!(
        report_rule(twin.path(), &[], "/rules/local/docs")["result"],
        "stale"
    );
}

#[test]
fn a_rule_never_reviewed_and_never_given_a_result_is_no_run_and_its_reviewed_twin_is_within() {
    let dir = standards(&docs_reviewed(None, 90));
    assert_eq!(
        report_rule(dir.path(), &[], "/rules/local/docs")["result"],
        "no_run"
    );
    let twin = standards(&docs_reviewed(Some(&days_ago(10)), 90));
    assert_eq!(
        report_rule(twin.path(), &[], "/rules/local/docs")["result"],
        "within"
    );
}

#[test]
fn a_result_wins_over_a_stale_review() {
    let dir = repository(&[
        (
            "standards.toml",
            &format!("{HEAD}{}", docs_reviewed(Some(&days_ago(100)), 90)),
        ),
        (
            "results.json",
            &results(r#"{"id": "local/docs", "result": "pass"}"#),
        ),
    ]);
    assert_eq!(
        report_rule(dir.path(), RESULTS, "/rules/local/docs")["result"],
        "within"
    );
}

#[test]
fn a_rule_of_a_group_takes_its_text_from_the_results_file() {
    let dir = repository(&[
        (
            "standards.toml",
            &format!("{HEAD}[[group]]\nname = \"scan\"\ntitle = \"Secret scan\"\n"),
        ),
        (
            "results.json",
            &results(
                r#"{"id": "scan/secrets", "text": "No secret is committed.", "result": "pass"}"#,
            ),
        ),
    ]);
    let row = report_rule(dir.path(), RESULTS, "/rules/scan/secrets");
    assert_eq!(row["result"], "within");
    assert_eq!(row["requirement"], "No secret is committed.");
    assert_eq!(row["groups"], serde_json::json!(["/rules/groups/scan"]));
}

/// Returns the row of `local/docs` that `trew report --json` prints for a
/// review `days` days before today that stays in date for 90 days.
fn docs_row(days: i64) -> Value {
    let dir = standards(&docs_reviewed(Some(&days_ago(days)), 90));
    let output = trew(dir.path(), &["report", "--json"]);
    assert_exit(&output, 0);
    json_of(&output)["data"][0].clone()
}

#[test]
fn a_review_with_14_days_left_warns_on_its_row_and_its_twin_with_15_days_left_does_not() {
    let soon = docs_row(76);
    assert_eq!(soon["state"], "current");
    assert_eq!(soon["days_left"], 14);
    assert!(
        soon["detail"].as_str().unwrap().contains("14 days left"),
        "{soon}"
    );
    let later = docs_row(75);
    assert_eq!(later["days_left"], 15);
    assert_eq!(later["detail"], "");
}

#[test]
fn the_summary_counts_failing_and_stale_rules_by_state_and_its_passing_twin_counts_one_current() {
    let dir = repository(&[
        (
            "standards.toml",
            &format!("{HEAD}{}{}", rule("lints"), rule("docs")),
        ),
        (
            "results.json",
            &results(r#"{"id": "local/lints", "result": "fail", "output": "error: x"}"#),
        ),
    ]);
    let output = trew(dir.path(), &["report", "--results", "results.json"]);
    assert_exit(&output, 0);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.starts_with("2 rules: 1 failing, 1 stale\n"),
        "{stdout}"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stderr.contains("report a warning"), "{stderr}");
    let twin = repository(&[
        ("standards.toml", &format!("{HEAD}{}", rule("lints"))),
        (
            "results.json",
            &results(r#"{"id": "local/lints", "result": "pass"}"#),
        ),
    ]);
    let output = trew(twin.path(), &["report", "--results", "results.json"]);
    assert_exit(&output, 0);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout, "1 rule: 1 current\n");
}

#[test]
fn two_reviews_give_the_same_state_in_either_order() {
    let older = format!(
        "[[review]]\nrule = \"local/docs\"\nby = \"a\"\non = {}\nmax_age_days = 3650\n",
        days_ago(200)
    );
    let newer = format!(
        "[[review]]\nrule = \"local/docs\"\nby = \"b\"\non = {}\n",
        days_ago(100)
    );
    for body in [
        format!("{}{older}{newer}", rule("docs")),
        format!("{}{newer}{older}", rule("docs")),
    ] {
        let dir = standards(&body);
        assert_eq!(
            report_rule(dir.path(), &[], "/rules/local/docs")["result"],
            "stale"
        );
    }
}

#[test]
fn two_reviews_on_one_day_with_one_age_name_the_same_reviewer_in_either_order() {
    let on = days_ago(100);
    let review =
        |by: &str| format!("[[review]]\nrule = \"local/docs\"\nby = \"{by}\"\non = {on}\n");
    let (first, second) = (review("b.person"), review("a.person"));
    for body in [
        format!("{}{first}{second}", rule("docs")),
        format!("{}{second}{first}", rule("docs")),
    ] {
        let dir = standards(&body);
        let output = trew(dir.path(), &["report", "--json"]);
        assert_exit(&output, 0);
        let row = json_of(&output)["data"][0].clone();
        assert_eq!(row["state"], "stale", "{row}");
        assert!(
            row["detail"]
                .as_str()
                .unwrap()
                .starts_with(&format!("reviewed by a.person on {on}")),
            "{row}"
        );
    }
}
