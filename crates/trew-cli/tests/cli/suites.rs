//! `[[suite]]`: the suite and the group counts that `trew report --out`
//! writes for each outcome, the commit of the standards set it takes from
//! the indexes, and each refusal beside a twin that is admitted.

use std::path::Path;

use serde_json::{Value, json};

use crate::support::{
    assert_exit, assert_valid_report, json_file, json_of, repository, results, stamp, trew,
};

/// The commits of crumbkit/standards that the example indexes name.
const NEW: &str = "2222222222222222222222222222222222222222";
const OLD: &str = "3333333333333333333333333333333333333333";

/// The suite most tests declare: two cases in the group `testing`.
const GATES: &str =
    "[[suite]]\nname = \"gates\"\ngroups = [\"testing\"]\ncases = [\"lane\", \"contract\"]\n";

/// Results that pass both cases of [`GATES`].
const BOTH_PASS: &str =
    r#"{"id": "gates/lane", "result": "pass"}, {"id": "gates/contract", "result": "pass"}"#;

/// Returns an index of `standard` written from the crumbkit/standards
/// commit `groups_commit`, with EX-1 in `errors`, which the map binds, and
/// the title of `testing`, which only the suites name, so no rule of the
/// index is unbound.
fn index(standard: &str, groups_commit: &str) -> String {
    format!(
        "schema = \"trew/index/v3\"\nstandard = \"{standard}\"\nsource = \"acme/{standard}\"\ncommit = \"1111111111111111111111111111111111111111\"\ngroups_commit = \"{groups_commit}\"\n\n[groups]\n\"errors\" = \"Errors and failures\"\n\"testing\" = \"Tests\"\n\n[rules]\n\"EX-1\" = {{ group = \"errors\", profile = \"base\" }}\n"
    )
}

/// Returns an adoption map of `standard` that binds EX-1.
fn map(standard: &str) -> String {
    format!("schema = \"{standard}/adoption/v1\"\n[[binding]]\nrule = \"EX-1\"\n")
}

/// Returns a standards.toml of `set` that ends with `body`.
fn standards_of(set: &str, body: &str) -> String {
    format!(
        "schema = \"trew/standards/v1\"\nrepository = \"acme/widgets\"\nset = \"{set}\"\n{body}"
    )
}

/// Writes a repository that adopts the standard `example` with its index,
/// and whose standards.toml ends with `body` and results.json holds
/// `entries`.
fn example(body: &str, entries: &str) -> tempfile::TempDir {
    repository(&[
        (
            "standards.toml",
            &standards_of(
                "acme/standards",
                &format!("[[adopt]]\nfile = \"example.toml\"\nindex = \"index.toml\"\n{body}"),
            ),
        ),
        ("example.toml", &map("example")),
        ("index.toml", &index("example", NEW)),
        ("results.json", &results(entries)),
    ])
}

/// The words that write report.json from results.json.
const REPORT: [&str; 5] = [
    "report",
    "--results",
    "results.json",
    "--out",
    "report.json",
];

/// Returns the report written in `dir`, after checking it against the
/// trew/compliance-report/v1 schema.
fn report(dir: &Path) -> Value {
    assert_exit(&trew(dir, &REPORT), 0);
    let report = json_file(&dir.join("report.json"));
    assert_valid_report(&report);
    report
}

/// Returns the group `name` of `report`.
fn group<'a>(report: &'a Value, name: &str) -> &'a Value {
    let id = format!("/rules/groups/{name}");
    report["groups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|group| group["id"] == id)
        .unwrap_or_else(|| panic!("no group {id} in {report:#}"))
}

#[test]
fn a_suite_whose_cases_all_passed_is_a_passing_run_of_the_reports_commit() {
    let dir = example(GATES, BOTH_PASS);
    let report = report(dir.path());
    let generated = report["generated"].as_str().unwrap();
    assert_eq!(
        report["suites"],
        json!([{
            "id": "/suites/widgets-gates",
            "cases": 2,
            "code": null,
            "groups": ["/rules/groups/testing"],
            "run": {
                "id": format!("/suites/widgets-gates/runs/{}", stamp(generated)),
                "finished": generated,
                "commit": report["repository"]["commit"],
                "outcome": "pass",
                "failed": [],
                "commits_since": 0,
                "commits_since_code": null,
            },
        }])
    );
    assert!(report["repository"]["commit"].is_string(), "{report:#}");
}

#[test]
fn a_failed_case_fails_the_suite_by_name_and_publishes_no_output() {
    let body = GATES.replace("\"contract\"]", "\"contract\", \"docs\", \"ui\"]");
    let dir = example(
        &body,
        r#"{"id": "gates/contract", "result": "fail", "output": "a long private log"},
           {"id": "gates/lane", "result": "fail"},
           {"id": "gates/docs", "result": "not_run", "code": "team::lanes::skipped"}"#,
    );
    let report = report(dir.path());
    let suite = &report["suites"][0];
    assert_eq!(suite["run"]["outcome"], "fail");
    assert_eq!(
        suite["run"]["failed"],
        json!([{"case": "lane", "note": null}, {"case": "contract", "note": null}])
    );
    assert_eq!(suite["code"], Value::Null);
    assert_eq!(suite["cases"], 4);
    assert!(!report.to_string().contains("a long private log"));
}

#[test]
fn a_case_that_did_not_run_leaves_no_run_and_its_code_and_one_with_no_result_no_code() {
    let passes = r#"{"id": "gates/lane", "result": "pass"}"#;
    let skipped = r#"{"id": "gates/contract", "result": "not_run", "code": "team::lanes::skipped", "message": "it was skipped"}"#;
    for (entries, code) in [
        (
            format!("{passes}, {skipped}"),
            json!("team::lanes::skipped"),
        ),
        // `lane` has no result, and `contract` still says why it did not run.
        (skipped.to_owned(), json!("team::lanes::skipped")),
        (passes.to_owned(), Value::Null),
        (String::new(), Value::Null),
    ] {
        let dir = example(GATES, &entries);
        let report = report(dir.path());
        let suite = &report["suites"][0];
        assert_eq!(suite["run"], Value::Null, "{entries}");
        assert_eq!(suite["code"], code, "{entries}");
        assert_eq!(
            group(&report, "testing")["suites"],
            json!({"pass": 0, "fail": 0, "no_run": 1}),
            "{entries}"
        );
    }
}

#[test]
fn a_suite_outside_git_has_a_run_with_no_commit_and_says_why() {
    let dir = tempfile::tempdir().unwrap();
    for (name, text) in [
        (
            "standards.toml",
            standards_of(
                "acme/standards",
                &format!("[[group]]\nname = \"testing\"\n{GATES}"),
            ),
        ),
        ("results.json", results(BOTH_PASS)),
    ] {
        std::fs::write(dir.path().join(name), text).unwrap();
    }
    let report = report(dir.path());
    let run = &report["suites"][0]["run"];
    assert_eq!(run["outcome"], "pass");
    assert_eq!(run["commit"], Value::Null);
    assert_eq!(run["commits_since"], Value::Null);
    assert_eq!(run["commits_since_code"], "trew::suites::no_commit");
}

#[test]
fn a_group_that_only_a_suite_names_is_listed_with_its_index_title_and_the_suites_state() {
    for (entries, state, counts) in [
        (
            BOTH_PASS,
            "passing",
            json!({"pass": 1, "fail": 0, "no_run": 0}),
        ),
        (
            r#"{"id": "gates/lane", "result": "fail"}"#,
            "failing",
            json!({"pass": 0, "fail": 1, "no_run": 0}),
        ),
        ("", "stale", json!({"pass": 0, "fail": 0, "no_run": 1})),
    ] {
        let dir = example(GATES, entries);
        let report = report(dir.path());
        let testing = group(&report, "testing");
        assert_eq!(testing["title"], "Tests");
        assert_eq!(testing["state"], state, "{entries}");
        assert_eq!(testing["suites"], counts, "{entries}");
    }
    let dir = example("", "");
    let ids: Vec<Value> = report(dir.path())["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|group| group["id"].clone())
        .collect();
    assert!(!ids.contains(&json!("/rules/groups/testing")), "{ids:?}");
}

#[test]
fn a_suite_with_no_run_makes_its_group_stale_unless_a_rule_or_suite_is_worse() {
    let body = "[[suite]]\nname = \"gates\"\ngroups = [\"errors\"]\ncases = [\"lane\"]\n[[suite]]\nname = \"soak\"\ngroups = [\"errors\"]\ncases = [\"night\"]\n";
    let lane = |result: &str| format!(r#"{{"id": "gates/lane", "result": "{result}"}}"#);
    let rule = |result: &str| format!(r#"{{"id": "example/EX-1", "result": "{result}"}}"#);
    for (entries, state) in [
        (format!("{}, {}", lane("pass"), rule("pass")), "stale"),
        (
            format!("{}, {}", lane("pass"), rule("not_run")),
            "unreadable",
        ),
        (format!("{}, {}", lane("pass"), rule("fail")), "failing"),
        (format!("{}, {}", lane("fail"), rule("not_run")), "failing"),
    ] {
        let dir = example(body, &entries);
        let report = report(dir.path());
        assert_eq!(group(&report, "errors")["state"], state, "{entries}");
    }
}

#[test]
fn a_suite_in_two_groups_is_counted_in_each_and_names_them_sorted() {
    let body = GATES.replace("[\"testing\"]", "[\"testing\", \"errors\"]");
    let dir = example(&body, BOTH_PASS);
    let report = report(dir.path());
    assert_eq!(
        report["suites"][0]["groups"],
        json!(["/rules/groups/errors", "/rules/groups/testing"])
    );
    for name in ["errors", "testing"] {
        assert_eq!(group(&report, name)["suites"]["pass"], 1, "{name}");
    }
    assert_eq!(group(&report, "local")["suites"]["pass"], 0);
}

#[test]
fn a_suites_cases_add_no_row_to_the_printed_report_or_list() {
    let dir = example(GATES, BOTH_PASS);
    for args in [
        &["report", "--results", "results.json", "--json"][..],
        &["list", "--json"][..],
    ] {
        let output = trew(dir.path(), args);
        assert_exit(&output, 0);
        let rows: Vec<Value> = json_of(&output)["data"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["rule"].clone())
            .collect();
        assert_eq!(rows, ["example/EX-1"], "{args:?}");
    }
}

/// Checks that `trew validate` and `trew report` refuse a standards.toml
/// that ends with `body`, naming `code`, and write no report.
fn assert_refused(body: &str, code: &str) {
    let dir = example(body, "");
    for args in [&["validate"][..], &REPORT[..]] {
        let output = trew(dir.path(), args);
        assert_exit(&output, 1);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains(code), "{body}\n{stderr}");
    }
    assert!(!dir.path().join("report.json").exists());
}

#[test]
fn a_malformed_suite_is_refused_as_invalid_and_its_twin_is_admitted() {
    for (from, to) in [
        ("\"gates\"", "\"the gates\""),
        ("\"lane\"", "\"lane one\""),
        ("[\"testing\"]", "[]"),
        ("[\"lane\", \"contract\"]", "[]"),
        ("\"contract\"", "\"lane\""),
        ("[[suite]]\n", "[[suite]]\ntitle = \"Gates\"\n"),
    ] {
        assert!(GATES.contains(from), "{from}");
        assert_refused(&GATES.replace(from, to), "trew::standards::invalid");
    }
    report(example(GATES, "").path());
}

#[test]
fn a_suite_whose_name_is_taken_is_refused_as_a_duplicate_and_its_twin_is_admitted() {
    let scan = "[[group]]\nname = \"scan\"\n";
    // The names of a standard, a `[[group]]`, two concern groups of the
    // index, and the two that trew keeps.
    for name in ["example", "scan", "errors", "testing", "local", "groups"] {
        assert_refused(
            &format!(
                "{scan}{}",
                GATES.replace("\"gates\"", &format!("\"{name}\""))
            ),
            "trew::standards::duplicate_id",
        );
    }
    assert_refused(&format!("{GATES}{GATES}"), "trew::standards::duplicate_id");
    let other = GATES.replace("\"gates\"", "\"nightly\"");
    let dir = example(&format!("{scan}{GATES}{other}"), "");
    assert_eq!(report(dir.path())["suites"].as_array().unwrap().len(), 2);
}

#[test]
fn a_suite_in_a_group_nothing_titles_is_refused_and_its_declared_twin_is_admitted() {
    let body = GATES.replace("\"testing\"", "\"scan\"");
    assert_refused(&body, "trew::standards::unknown_group");
    // A standard and `local` are no concern groups.
    for name in ["example", "local"] {
        assert_refused(
            &GATES.replace("\"testing\"", &format!("\"{name}\"")),
            "trew::standards::unknown_group",
        );
    }
    let dir = example(&format!("{body}[[group]]\nname = \"scan\"\n"), BOTH_PASS);
    assert_eq!(group(&report(dir.path()), "scan")["suites"]["pass"], 1);
}

#[test]
fn a_results_file_that_misnames_a_case_is_refused_and_its_twin_is_admitted() {
    let lane = r#"{"id": "gates/lane", "result": "pass"}"#;
    for (entries, code) in [
        (
            r#"{"id": "gates/ui", "result": "pass"}"#.to_owned(),
            "trew::results::unknown_id",
        ),
        (format!("{lane}, {lane}"), "trew::results::duplicate_id"),
        (
            r#"{"id": "gates/lane", "result": "pass", "text": "The lane passes."}"#.to_owned(),
            "trew::results::invalid",
        ),
    ] {
        let dir = example(GATES, &entries);
        let output = trew(dir.path(), &REPORT);
        assert_exit(&output, 1);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains(code), "{entries}\n{stderr}");
        assert!(!dir.path().join("report.json").exists());
    }
    report(example(GATES, lane).path());
}

/// Writes a repository of `set` that adopts the standards `one` and `two`,
/// each with the index that `commits` gives it, if any.
fn two_standards(set: &str, commits: [Option<&str>; 2]) -> tempfile::TempDir {
    let mut body = String::new();
    let mut files = vec![("results.json".to_owned(), results(""))];
    for (standard, commit) in ["one", "two"].into_iter().zip(commits) {
        body.push_str(&format!("[[adopt]]\nfile = \"{standard}.toml\"\n"));
        files.push((format!("{standard}.toml"), map(standard)));
        if let Some(commit) = commit {
            let path = format!("{standard}-index.toml");
            body.push_str(&format!("index = \"{path}\"\n"));
            files.push((path, index(standard, commit)));
        }
    }
    files.push(("standards.toml".to_owned(), standards_of(set, &body)));
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    repository(&files)
}

/// Returns the messages of the `mixed_commits` warnings that
/// `trew validate` gives in `dir`.
fn mixed_commits(dir: &Path) -> Vec<String> {
    let output = trew(dir, &["validate", "--json"]);
    assert_exit(&output, 0);
    json_of(&output)["data"]["group_warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|warning| warning["code"] == "trew::standards::mixed_commits")
        .map(|warning| warning["message"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn the_report_names_the_standards_commit_that_every_index_names() {
    for (set, commits, expected) in [
        (
            "crumbkit/standards",
            [Some(NEW), Some(NEW)],
            Value::from(NEW),
        ),
        // A map with no index names no commit, so the other index decides.
        ("crumbkit/standards", [Some(NEW), None], Value::from(NEW)),
        ("crumbkit/standards", [None, None], Value::Null),
        // The indexes name commits of crumbkit/standards, not of this set.
        ("acme/standards", [Some(NEW), Some(NEW)], Value::Null),
        ("acme/standards", [Some(NEW), Some(OLD)], Value::Null),
    ] {
        let dir = two_standards(set, commits);
        assert_eq!(
            report(dir.path())["board"]["rules_commit"],
            expected,
            "{set} {commits:?}"
        );
        assert_eq!(
            mixed_commits(dir.path()),
            Vec::<String>::new(),
            "{set} {commits:?}"
        );
    }
}

#[test]
fn indexes_of_different_standards_commits_name_none_and_warn_with_each_index_and_commit() {
    let dir = two_standards("crumbkit/standards", [Some(NEW), Some(OLD)]);
    assert_eq!(report(dir.path())["board"]["rules_commit"], Value::Null);
    let warnings = mixed_commits(dir.path());
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    for part in ["one-index.toml", NEW, "two-index.toml", OLD] {
        assert!(warnings[0].contains(part), "{part}: {warnings:?}");
    }
    let output = trew(dir.path(), &["report"]);
    assert_exit(&output, 0);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("two-index.toml"), "{stderr}");
}
