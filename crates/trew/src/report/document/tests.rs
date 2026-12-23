use serde_json::{Value, json};

use super::trew_compliance_report_v1;
use crate::report::fixtures::{about, standards, supplied};
use crate::{
    Declaration, DeclaredBy, Group, Judged, PinnedStandard, Stance, Standards, Unbound, judge,
};

/// Returns the document written for the fixture run on 3 December 2026.
fn document() -> Value {
    let standards = standards();
    let judged = judge(&standards, &supplied(), jiff::civil::date(2026, 12, 3));
    let bytes = trew_compliance_report_v1(&about(), &standards, &judged, &[]);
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
    assert_eq!(document["$type"], "trew/compliance-report/v1");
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
    assert_eq!(local["counts"].as_object().unwrap().len(), 18);
    assert_eq!(local["counts"]["lacking"], 0);
    assert_eq!(local["counts"]["not_reported"], 0);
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
    serde_json::from_slice(&trew_compliance_report_v1(
        &about, &standards, &judged, &suites,
    ))
    .unwrap()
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
fn the_report_lists_each_pinned_standard_and_its_rules_report_v3_twin_lists_none() {
    let mut standards = standards();
    standards.pinned = vec![PinnedStandard {
        standard: "example-standards".to_owned(),
        source: Some("acme/example-standards".to_owned()),
        version: None,
        commit: Some("9068676".to_owned()),
    }];
    let judged = judge(&standards, &supplied(), jiff::civil::date(2026, 12, 3));
    let new: Value = serde_json::from_slice(&v1(&judged, &standards)).unwrap();
    assert_eq!(
        new["standards"],
        json!([{
            "standard": "example-standards",
            "source": "acme/example-standards",
            "version": null,
            "commit": "9068676",
        }])
    );
    #[expect(deprecated, reason = "the test checks the deprecated writer")]
    let old = super::rules_report_v3(&about(), &standards, &judged, &[]);
    let old: Value = serde_json::from_slice(&old).unwrap();
    assert!(old.get("standards").is_none(), "{old:#}");
}

#[test]
fn a_report_of_a_repository_that_adopts_no_standard_lists_none() {
    assert_eq!(document()["standards"], json!([]));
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
    supplied.found.push(crate::Found::new(
        "language-version",
        "go-version",
        Some("Go is pinned.".to_owned()),
        crate::Outcome::Pass,
    ));
    let judged = judge(&standards, &supplied, jiff::civil::date(2026, 12, 3));
    serde_json::from_slice(&trew_compliance_report_v1(
        &about(),
        &standards,
        &judged,
        &[],
    ))
    .unwrap()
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

/// Returns the document of the fixture run with three rules of
/// example-standards that no binding measures: BASE-5, opted out in
/// standards.toml with a link; SVC-1, not applicable because the map adopts
/// no service profile; and BASE-21, which nothing accounts for. BASE-21 is
/// the one member of the concern group `size`, and SVC-1 of `interface`.
fn document_with_unbound_rules(format: fn(&[Judged], &Standards) -> Vec<u8>) -> Value {
    let mut standards = standards();
    let declared = |reason: &str, link: Option<&str>, by| Declaration {
        reason: reason.to_owned(),
        link: link.map(str::to_owned),
        by,
    };
    standards.unbound = vec![
        Unbound {
            group: "example-standards".to_owned(),
            id: "BASE-21".to_owned(),
            concern: Some("size".to_owned()),
            stance: Stance::NotReported,
        },
        Unbound {
            group: "example-standards".to_owned(),
            id: "BASE-5".to_owned(),
            concern: None,
            stance: Stance::OptedOut(declared(
                "The tool reads no configuration.",
                Some("https://github.com/acme/widgets/issues/7"),
                DeclaredBy::StandardsToml,
            )),
        },
        Unbound {
            group: "example-standards".to_owned(),
            id: "SVC-1".to_owned(),
            concern: Some("interface".to_owned()),
            stance: Stance::NotApplicable(declared(
                "The map adopts no service profile.",
                None,
                DeclaredBy::Profile,
            )),
        },
    ];
    standards
        .groups
        .push(Group::new("size", "Size limits", false));
    standards.groups.push(Group::new(
        "interface",
        "Interfaces and compatibility",
        false,
    ));
    let judged = judge(&standards, &supplied(), jiff::civil::date(2026, 12, 3));
    serde_json::from_slice(&format(&judged, &standards)).unwrap()
}

/// Writes `judged` as `trew/compliance-report/v1`.
fn v1(judged: &[Judged], standards: &Standards) -> Vec<u8> {
    trew_compliance_report_v1(&about(), standards, judged, &[])
}

#[test]
fn a_rule_no_binding_measures_writes_its_result_and_why_with_no_requirement() {
    let document = document_with_unbound_rules(v1);
    for (id, result, reason, link, by) in [
        (
            "/rules/example-standards/BASE-5",
            "opted_out",
            json!("The tool reads no configuration."),
            json!("https://github.com/acme/widgets/issues/7"),
            json!("standards.toml"),
        ),
        (
            "/rules/example-standards/SVC-1",
            "not_applicable",
            json!("The map adopts no service profile."),
            Value::Null,
            json!("profile"),
        ),
        (
            "/rules/example-standards/BASE-21",
            "not_reported",
            Value::Null,
            Value::Null,
            Value::Null,
        ),
    ] {
        let rule = rule(&document, id);
        assert_eq!(rule["result"], result, "{id}");
        assert_eq!(rule["reason"], reason, "{id}");
        assert_eq!(rule["link"], link, "{id}");
        assert_eq!(rule["declared_by"], by, "{id}");
        assert_eq!(rule["requirement"], Value::Null, "{id}");
        assert_eq!(rule["code"], Value::Null, "{id}");
    }
    let measured = rule(&document, "/rules/example-standards/BASE-50");
    assert_eq!(measured["requirement"], "BASE-50 holds.");
    for key in ["reason", "link", "declared_by"] {
        assert_eq!(measured[key], Value::Null, "{key}");
    }
    assert_eq!(
        rule(&document, "/rules/example-standards/BASE-21")["groups"],
        json!(["/rules/groups/example-standards", "/rules/groups/size"])
    );
}

#[test]
fn a_group_whose_measured_rules_pass_stays_passing_with_a_not_reported_member_which_it_still_lists()
{
    let mut standards = standards();
    standards.unbound = vec![Unbound {
        group: "example-standards".to_owned(),
        id: "BASE-30".to_owned(),
        concern: Some("scan".to_owned()),
        stance: Stance::NotReported,
    }];
    let judged = judge(&standards, &supplied(), jiff::civil::date(2026, 12, 3));
    let document: Value = serde_json::from_slice(&trew_compliance_report_v1(
        &about(),
        &standards,
        &judged,
        &[],
    ))
    .unwrap();
    let scan = document["groups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|group| group["id"] == "/rules/groups/scan")
        .unwrap();
    assert_eq!(scan["counts"]["within"], 1);
    assert_eq!(scan["counts"]["not_reported"], 1);
    assert_eq!(scan["state"], "passing");
    let listed = rule(&document, "/rules/example-standards/BASE-30");
    assert_eq!(listed["result"], "not_reported");
    assert_eq!(
        listed["groups"],
        json!(["/rules/groups/example-standards", "/rules/groups/scan"])
    );
}

#[test]
fn a_group_of_only_not_reported_or_only_not_applicable_rules_is_not_reached() {
    let document = document_with_unbound_rules(v1);
    let group = |id: &str| {
        document["groups"]
            .as_array()
            .unwrap()
            .iter()
            .find(|group| group["id"] == id)
            .unwrap()
            .clone()
    };
    let size = group("/rules/groups/size");
    assert_eq!(size["state"], "not_reached");
    assert_eq!(size["counts"]["not_reported"], 1);
    let interface = group("/rules/groups/interface");
    assert_eq!(interface["state"], "not_reached");
    assert_eq!(interface["counts"]["not_applicable"], 1);
    let standard = group("/rules/groups/example-standards");
    assert_eq!(standard["counts"]["opted_out"], 1);
    assert_eq!(standard["counts"]["not_applicable"], 1);
    assert_eq!(standard["counts"]["not_reported"], 1);
    assert_eq!(standard["counts"]["stale"], 1);
}

#[test]
fn rules_report_v3_leaves_out_each_rule_no_binding_measures_and_its_v1_twin_lists_it() {
    #[expect(deprecated, reason = "the test checks the deprecated writer")]
    fn v3(judged: &[Judged], standards: &Standards) -> Vec<u8> {
        super::rules_report_v3(&about(), standards, judged, &[])
    }
    let old = document_with_unbound_rules(v3);
    assert_eq!(old["$type"], "rules/report/v3");
    let ids: Vec<&Value> = old["rules"]
        .as_array()
        .unwrap()
        .iter()
        .map(|rule| &rule["id"])
        .collect();
    assert!(
        !ids.contains(&&json!("/rules/example-standards/BASE-21")),
        "{ids:?}"
    );
    assert!(
        ids.contains(&&json!("/rules/example-standards/BASE-50")),
        "{ids:?}"
    );
    let local = old["groups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|group| group["id"] == "/rules/groups/local")
        .unwrap();
    assert_eq!(local["counts"].as_object().unwrap().len(), 15);
    assert!(old["rules"][0].get("reason").is_none(), "{old:#}");
    let new = document_with_unbound_rules(v1);
    assert_eq!(
        new["rules"].as_array().unwrap().len(),
        old["rules"].as_array().unwrap().len() + 3
    );
}
