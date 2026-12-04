use serde_json::{Value, json};

use super::rules_report_v3;
use crate::judge;
use crate::report::fixtures::{about, standards, supplied};

/// Returns the document written for the fixture run on 3 December 2026.
fn document() -> Value {
    let standards = standards();
    let judged = judge(&standards, &supplied(), jiff::civil::date(2026, 12, 3));
    let bytes = rules_report_v3(&about(), &standards, &judged);
    assert_eq!(bytes.last(), Some(&b'\n'));
    serde_json::from_slice(&bytes).unwrap()
}

/// Returns the rule `id` of `document`.
fn rule<'a>(document: &'a Value, id: &str) -> &'a Value {
    document["rules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|rule| rule["id"] == id)
        .unwrap()
}

#[test]
fn the_report_carries_the_run_facts_compliance_site_reads() {
    let document = document();
    assert_eq!(document["$type"], "rules/report/v3");
    assert_eq!(document["generated"], "2026-12-03T10:00:00Z");
    assert_eq!(
        document["repository"],
        json!({
            "name": "acme/widgets",
            "commit": "0123456789abcdef0123456789abcdef01234567",
            "committed": "2026-12-02T09:00:00Z",
            "uncommitted": false,
        })
    );
    assert_eq!(
        document["board"],
        json!({"version": "trew 0.1.0", "rules_from": "acme/standards", "rules_commit": null})
    );
    assert_eq!(document["source_run"], Value::Null);
    assert_eq!(document["imposed"], json!({"root": "/rules"}));
    assert_eq!(document["suites"], json!([]));
    assert_eq!(
        document["drift"],
        json!({"extra": [], "differs": [], "not_reached": []})
    );
}

#[test]
fn each_verdict_writes_its_result_and_only_an_unreadable_rule_has_a_code() {
    let document = document();
    for (id, result, code) in [
        ("/rules/local/builds", "within", Value::Null),
        ("/rules/local/reviewed", "within", Value::Null),
        ("/rules/local/lints", "over", Value::Null),
        (
            "/rules/local/slow",
            "unreadable",
            json!("team::benches::timeout"),
        ),
        ("/rules/rust-standards/BASE-50", "stale", Value::Null),
        ("/rules/local/unreviewed", "no_run", Value::Null),
        ("/rules/scan/secrets", "within", Value::Null),
    ] {
        let rule = rule(&document, id);
        assert_eq!(rule["result"], result, "{id}");
        assert_eq!(rule["code"], code, "{id}");
    }
}

#[test]
fn each_rule_is_an_imposed_written_rule_in_its_group() {
    let document = document();
    let supplied = rule(&document, "/rules/scan/secrets");
    let rule = rule(&document, "/rules/rust-standards/BASE-50");
    assert_eq!(rule["source"], "imposed");
    assert_eq!(rule["kind"], "standing");
    assert_eq!(rule["show"], "failing");
    assert_eq!(rule["checker"], Value::Null);
    assert_eq!(rule["targets"], json!([]));
    assert_eq!(rule["requirement"], "BASE-50 holds.");
    assert_eq!(supplied["requirement"], "No secret is committed.");
    assert_eq!(supplied["groups"], json!(["/rules/groups/scan"]));
    assert_eq!(rule["groups"], json!(["/rules/groups/rust-standards"]));
    assert_eq!(rule["omitted"]["files"], 0);
}

#[test]
fn each_group_counts_its_members_and_rolls_up_their_state() {
    let document = document();
    let groups = document["groups"].as_array().unwrap();
    let ids: Vec<&Value> = groups.iter().map(|group| &group["id"]).collect();
    assert_eq!(
        ids,
        [
            "/rules/groups/rust-standards",
            "/rules/groups/scan",
            "/rules/groups/local"
        ]
    );
    let states: Vec<&Value> = groups.iter().map(|group| &group["state"]).collect();
    assert_eq!(states, ["stale", "passing", "failing"]);
    let titles: Vec<&Value> = groups.iter().map(|group| &group["title"]).collect();
    assert_eq!(titles, ["rust-standards", "Secret scan", "Local rules"]);
    let local = groups.get(2).unwrap();
    assert_eq!(local["counts"]["within"], 2);
    assert_eq!(local["counts"]["over"], 1);
    assert_eq!(local["counts"]["unreadable"], 1);
    assert_eq!(local["counts"]["no_run"], 1);
    assert_eq!(local["counts"].as_object().unwrap().len(), 14);
    assert_eq!(local["suites"], json!({"pass": 0, "fail": 0, "no_run": 0}));
}

#[test]
fn a_report_refuses_nothing_because_a_refused_input_writes_no_report() {
    assert_eq!(document()["refused"], json!([]));
}
