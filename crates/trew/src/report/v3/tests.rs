use serde_json::{Value, json};

use super::rules_report_v3;
use crate::judge;
use crate::report::fixtures::{about, standards, supplied};

/// Returns the document written for the fixture run on 3 December 2026.
fn document() -> Value {
    let standards = standards();
    let judged = judge(&standards, &supplied(), jiff::civil::date(2026, 12, 3));
    let bytes = rules_report_v3(&about(), &standards, &judged, &[]);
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
        ("/rules/example-standards/BASE-50", "stale", Value::Null),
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
    let rule = rule(&document, "/rules/example-standards/BASE-50");
    assert_eq!(rule["source"], "imposed");
    assert_eq!(rule["kind"], "standing");
    assert_eq!(rule["show"], "failing");
    assert_eq!(rule["checker"], Value::Null);
    assert_eq!(rule["targets"], json!([]));
    assert_eq!(rule["requirement"], "BASE-50 holds.");
    assert_eq!(supplied["requirement"], "No secret is committed.");
    assert_eq!(supplied["groups"], json!(["/rules/groups/scan"]));
    assert_eq!(rule["groups"], json!(["/rules/groups/example-standards"]));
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
            "/rules/groups/example-standards",
            "/rules/groups/scan",
            "/rules/groups/local"
        ]
    );
    let states: Vec<&Value> = groups.iter().map(|group| &group["state"]).collect();
    assert_eq!(states, ["stale", "passing", "failing"]);
    let titles: Vec<&Value> = groups.iter().map(|group| &group["title"]).collect();
    assert_eq!(titles, ["example-standards", "Secret scan", "Local rules"]);
    let local = groups.get(2).unwrap();
    assert_eq!(local["counts"]["within"], 2);
    assert_eq!(local["counts"]["over"], 1);
    assert_eq!(local["counts"]["unreadable"], 1);
    assert_eq!(local["counts"]["no_run"], 1);
    assert_eq!(local["counts"].as_object().unwrap().len(), 14);
    assert_eq!(local["suites"], json!({"pass": 0, "fail": 0, "no_run": 0}));
}

/// Returns the document of the fixture run when its standards hold the
/// suite `gates` of the group `scan`, whose one case passed, and `about`
/// the commit `commit`.
fn document_with_a_suite(commit: Option<&str>) -> Value {
    let mut standards = standards();
    standards.suites = vec![crate::Suite::new(
        "gates",
        vec!["scan".to_owned()],
        vec!["lane".to_owned()],
    )];
    standards.set_commit = Some("89abcdef0123456789abcdef0123456789abcdef".to_owned());
    let mut supplied = supplied();
    supplied.found.push(crate::Found::new(
        "gates",
        "lane",
        None,
        crate::Outcome::Pass,
    ));
    let judged = judge(&standards, &supplied, jiff::civil::date(2026, 12, 3));
    let suites = crate::judge_suites(&standards, &supplied);
    let mut about = about();
    about.commit = commit.map(str::to_owned);
    serde_json::from_slice(&rules_report_v3(&about, &standards, &judged, &suites)).unwrap()
}

#[test]
fn a_suite_is_named_after_the_repository_and_its_run_is_this_run() {
    let commit = "0123456789abcdef0123456789abcdef01234567";
    let document = document_with_a_suite(Some(commit));
    assert_eq!(
        document["suites"],
        json!([{
            "id": "/suites/widgets-gates",
            "cases": 1,
            "code": null,
            "groups": ["/rules/groups/scan"],
            "run": {
                "id": "/suites/widgets-gates/runs/20261203T100000Z",
                "finished": "2026-12-03T10:00:00Z",
                "commit": commit,
                "outcome": "pass",
                "failed": [],
                "commits_since": 0,
                "commits_since_code": null,
            },
        }])
    );
    assert_eq!(
        document["board"]["rules_commit"],
        "89abcdef0123456789abcdef0123456789abcdef"
    );
}

#[test]
fn a_suites_run_abbreviates_a_sha_256_commit_to_the_40_digits_its_field_holds() {
    let commit = "0123456789abcdef".repeat(4);
    let document = document_with_a_suite(Some(&commit));
    assert_eq!(document["repository"]["commit"], commit);
    let run = &document["suites"][0]["run"];
    assert_eq!(run["commit"], commit[..40]);
    assert_eq!(run["commits_since"], 0);
}

#[test]
fn a_report_refuses_nothing_because_a_refused_input_writes_no_report() {
    assert_eq!(document()["refused"], json!([]));
}

/// Returns the document written when `example-standards/BASE-50` names the
/// concern group `language-version`, which standards.toml also declares
/// with a supplied rule `language-version/go-version` that passes.
fn document_with_a_concern_group() -> Value {
    let mut standards = standards();
    for rule in &mut standards.rules {
        if rule.name() == "example-standards/BASE-50" {
            rule.concern = Some("language-version".to_owned());
        }
    }
    standards.groups.insert(
        1,
        crate::Group::new("language-version", "Language version", true),
    );
    let mut supplied = supplied();
    supplied.found.push(crate::Found {
        group: "language-version".to_owned(),
        id: "go-version".to_owned(),
        text: Some("Go is pinned.".to_owned()),
        outcome: crate::Outcome::Pass,
    });
    let judged = judge(&standards, &supplied, jiff::civil::date(2026, 12, 3));
    serde_json::from_slice(&rules_report_v3(&about(), &standards, &judged, &[])).unwrap()
}

#[test]
fn an_adopted_rule_names_its_standard_then_its_concern_group_and_a_supplied_twin_only_its_group() {
    let document = document_with_a_concern_group();
    assert_eq!(
        rule(&document, "/rules/example-standards/BASE-50")["groups"],
        json!([
            "/rules/groups/example-standards",
            "/rules/groups/language-version"
        ])
    );
    assert_eq!(
        rule(&document, "/rules/language-version/go-version")["groups"],
        json!(["/rules/groups/language-version"])
    );
}

#[test]
fn a_concern_group_counts_its_adopted_and_supplied_members() {
    let document = document_with_a_concern_group();
    let group = document["groups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|group| group["id"] == "/rules/groups/language-version")
        .unwrap();
    assert_eq!(group["title"], "Language version");
    assert_eq!(group["counts"]["stale"], 1);
    assert_eq!(group["counts"]["within"], 1);
    assert_eq!(group["state"], "stale");
    let standard = document["groups"].as_array().unwrap().first().unwrap();
    assert_eq!(standard["id"], "/rules/groups/example-standards");
    assert_eq!(standard["counts"]["stale"], 1);
    assert_eq!(standard["counts"]["within"], 0);
}
