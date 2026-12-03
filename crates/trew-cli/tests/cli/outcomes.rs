//! One test for each row of the outcome table, each with a passing twin:
//! the result the report writes and the exit code of `trew check`.

use serde_json::Value;

use crate::support::{report_rule, rule, standards};

#[test]
fn a_passing_command_is_within_and_exits_with_0() {
    let dir = standards(&rule("builds", "\"true\""));
    let row = report_rule(dir.path(), 0, "/rules/local/builds");
    assert_eq!(row["result"], "within");
    assert_eq!(row["code"], Value::Null);
}

#[test]
fn a_review_in_date_is_within_and_exits_with_0() {
    let body = format!(
        "{}max_age_days = 100000\nreviewed = {{ by = \"a.person\", on = 2020-01-01 }}\n",
        rule("docs", "\"review\"")
    );
    let dir = standards(&body);
    assert_eq!(
        report_rule(dir.path(), 0, "/rules/local/docs")["result"],
        "within"
    );
}

#[test]
fn a_failing_command_is_over_and_exits_with_1_and_its_passing_twin_is_within() {
    let dir = standards(&rule("lints", "\"echo bad; exit 1\""));
    let row = report_rule(dir.path(), 1, "/rules/local/lints");
    assert_eq!(row["result"], "over");
    assert_eq!(row["code"], Value::Null);
    let twin = standards(&rule("lints", "\"echo fine; exit 0\""));
    assert_eq!(
        report_rule(twin.path(), 0, "/rules/local/lints")["result"],
        "within"
    );
}

#[test]
fn a_command_that_times_out_is_unreadable_with_its_code_and_exits_with_1_and_its_twin_in_time_is_within()
 {
    let dir = standards(&rule(
        "slow",
        "{ kind = \"command\", command = \"sleep 5\", timeout_s = 1 }",
    ));
    let row = report_rule(dir.path(), 1, "/rules/local/slow");
    assert_eq!(row["result"], "unreadable");
    assert_eq!(row["code"], "trew::checks::timeout");
    let twin = standards(&rule(
        "slow",
        "{ kind = \"command\", command = \"sleep 0\", timeout_s = 30 }",
    ));
    assert_eq!(
        report_rule(twin.path(), 0, "/rules/local/slow")["result"],
        "within"
    );
}

#[test]
fn a_command_that_cannot_start_is_unreadable_and_the_other_rules_still_run() {
    let body = format!(
        "{}{}",
        rule("missing", "\"/no/such/program\""),
        rule("builds", "\"true\"")
    );
    let dir = standards(&body);
    let missing = report_rule(dir.path(), 1, "/rules/local/missing");
    assert_eq!(missing["result"], "unreadable");
    assert_eq!(missing["code"], "trew::checks::not_started");
    let builds = report_rule(dir.path(), 1, "/rules/local/builds");
    assert_eq!(builds["result"], "within");
}

#[test]
fn a_stale_review_is_stale_and_exits_with_0_and_its_twin_in_date_is_within() {
    let stale = format!(
        "{}reviewed = {{ by = \"a.person\", on = 2020-01-01 }}\n",
        rule("docs", "\"review\"")
    );
    let dir = standards(&stale);
    assert_eq!(
        report_rule(dir.path(), 0, "/rules/local/docs")["result"],
        "stale"
    );
    let twin = format!(
        "{}max_age_days = 100000\nreviewed = {{ by = \"a.person\", on = 2020-01-01 }}\n",
        rule("docs", "\"review\"")
    );
    let twin = standards(&twin);
    assert_eq!(
        report_rule(twin.path(), 0, "/rules/local/docs")["result"],
        "within"
    );
}

#[test]
fn a_rule_never_reviewed_is_no_run_and_exits_with_0_and_its_reviewed_twin_is_within() {
    let dir = standards(&rule("docs", "\"review\""));
    assert_eq!(
        report_rule(dir.path(), 0, "/rules/local/docs")["result"],
        "no_run"
    );
    let twin = format!(
        "{}max_age_days = 100000\nreviewed = {{ by = \"a.person\", on = 2020-01-01 }}\n",
        rule("docs", "\"review\"")
    );
    let twin = standards(&twin);
    assert_eq!(
        report_rule(twin.path(), 0, "/rules/local/docs")["result"],
        "within"
    );
}
