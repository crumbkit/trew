//! What a program that already holds standards.toml's text and its
//! scripts' results can do with the library without writing a file: parse
//! the text, build or parse results, judge them and write the report bytes.

#![cfg(test)]
#![expect(
    clippy::disallowed_methods,
    reason = "the tests write their fixture repositories"
)]

use std::path::Path;

use jiff::civil::date;
use trew::{Found, Outcome, Reviewed, Supplied, Verdict};

/// The standards.toml every test parses: one adopted file, two local
/// rules, a `[[group]]` and two reviews of `local/readme`.
const STANDARDS: &str = r#"schema = "trew/standards/v1"
repository = "acme/widgets"
set = "acme/standards"

[[adopt]]
file = "example-standards.toml"

[[rule]]
id = "readme"
text = "There is a README."
check = "scripts/readme"
reviewed = { by = "a.person", on = 2026-01-01 }

[[rule]]
id = "licence"
text = "There is a licence."
check = "scripts/licence"

[[group]]
name = "scan"

[[review]]
rule = "local/readme"
by = "b.person"
on = 2026-11-01
max_age_days = 30
"#;

/// The adoption file that standards.toml adopts.
const ADOPTION: &str = "schema = \"example-standards/adoption/v1\"\n[[binding]]\nrule = \"BASE-3\"\nchecks = [\"$ true\"]\n";

/// Returns a directory that holds only the adopted file, so the
/// standards.toml text comes from the caller.
fn repository() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("example-standards.toml"), ADOPTION).unwrap();
    dir
}

#[test]
fn parse_reads_standards_from_text_with_its_adopted_files_and_every_review() {
    let dir = repository();
    let standards = trew::parse(dir.path(), STANDARDS).unwrap();
    assert_eq!(standards.adopted, [Path::new("example-standards.toml")]);
    let readme = standards.rule("local/readme").unwrap();
    let by: Vec<&str> = readme
        .reviews
        .iter()
        .map(|review| review.by.as_str())
        .collect();
    assert_eq!(by, ["a.person", "b.person"]);
    assert_eq!(readme.reviews.last().unwrap().max_age_days, Some(30));
    assert_eq!(readme.newest_review().unwrap().by, "b.person");
    assert_eq!(readme.review_max_age_days(), 30);
}

#[test]
fn parse_refuses_text_with_an_unknown_key_and_reads_its_twin() {
    let dir = repository();
    let error = trew::parse(dir.path(), &format!("{STANDARDS}colour = \"red\"\n")).unwrap_err();
    assert_eq!(error.code.as_str(), "trew::standards::invalid");
    assert!(trew::parse(dir.path(), STANDARDS).is_ok());
}

#[test]
fn results_built_in_memory_are_judged_without_a_file() {
    let dir = repository();
    let standards = trew::parse(dir.path(), STANDARDS).unwrap();
    let supplied = Supplied::new(vec![
        Found::new(
            "local",
            "licence",
            None,
            Outcome::Fail {
                output: "no LICENSE".to_owned(),
            },
        ),
        Found::new(
            "scan",
            "secrets",
            Some("No secret is committed.".to_owned()),
            Outcome::Pass,
        ),
    ]);
    let judged = trew::judge(&standards, &supplied, date(2026, 11, 10));
    let verdict = |name: &str| {
        judged
            .iter()
            .find(|rule| rule.name() == name)
            .unwrap()
            .verdict
    };
    assert_eq!(verdict("local/licence"), Verdict::Over);
    assert_eq!(verdict("scan/secrets"), Verdict::Within);
    assert_eq!(verdict("local/readme"), Verdict::Within);
    assert_eq!(verdict("example-standards/BASE-3"), Verdict::NoRun);
}

#[test]
fn a_results_document_in_bytes_with_an_unknown_id_is_refused_and_its_twin_is_added() {
    let dir = repository();
    let standards = trew::parse(dir.path(), STANDARDS).unwrap();
    let document = |id: &str| {
        format!(r#"{{"schema": "trew/results/v1", "rules": [{{"id": "{id}", "result": "pass"}}]}}"#)
    };
    let mut supplied = Supplied::default();
    let error = supplied
        .add_document(
            Path::new("held.json"),
            document("local/nothing").as_bytes(),
            &standards,
        )
        .unwrap_err();
    assert_eq!(error.code.as_str(), "trew::results::unknown_id");
    assert!(supplied.found.is_empty());
    supplied
        .add_document(
            Path::new("held.json"),
            document("local/readme").as_bytes(),
            &standards,
        )
        .unwrap();
    assert_eq!(supplied.found.len(), 1);
}

#[test]
fn a_rule_in_a_second_document_in_bytes_is_refused_as_a_duplicate_and_a_new_rule_is_added() {
    let dir = repository();
    let standards = trew::parse(dir.path(), STANDARDS).unwrap();
    let document = |id: &str| {
        format!(r#"{{"schema": "trew/results/v1", "rules": [{{"id": "{id}", "result": "pass"}}]}}"#)
    };
    let mut supplied = Supplied::default();
    supplied
        .add_document(
            Path::new("a.json"),
            document("local/readme").as_bytes(),
            &standards,
        )
        .unwrap();
    let error = supplied
        .add_document(
            Path::new("b.json"),
            document("local/readme").as_bytes(),
            &standards,
        )
        .unwrap_err();
    assert_eq!(error.code.as_str(), "trew::results::duplicate_id");
    supplied
        .add_document(
            Path::new("b.json"),
            document("local/licence").as_bytes(),
            &standards,
        )
        .unwrap();
    assert_eq!(supplied.found.len(), 2);
}

#[test]
fn a_document_in_bytes_over_16_mib_is_refused_and_its_twin_at_the_limit_is_not_refused_for_size() {
    let dir = repository();
    let standards = trew::parse(dir.path(), STANDARDS).unwrap();
    let limit = usize::try_from(trew::RESULTS_MAX_BYTES).unwrap();
    let mut supplied = Supplied::default();
    let over = vec![b' '; limit + 1];
    let error = supplied
        .add_document(Path::new("big.json"), &over, &standards)
        .unwrap_err();
    assert_eq!(error.code.as_str(), "trew::results::too_large");
    let at = vec![b' '; limit];
    let error = supplied
        .add_document(Path::new("big.json"), &at, &standards)
        .unwrap_err();
    assert_eq!(error.code.as_str(), "trew::results::invalid");
}

#[test]
fn a_review_built_in_code_carries_its_own_maximum_age() {
    let mut review = Reviewed::new("a.person", date(2026, 11, 1));
    assert_eq!(review.max_age_days, None);
    review.max_age_days = Some(10);
    let mut rule = trew::Rule::new("local", "docs", "The docs hold.", "a person reads them");
    rule.reviews.push(review);
    assert_eq!(rule.review_max_age_days(), 10);
}

#[test]
fn the_report_bytes_are_trew_compliance_report_v1_json_and_the_deprecated_twin_writes_rules_report_v3()
 {
    let dir = repository();
    let standards = trew::parse(dir.path(), STANDARDS).unwrap();
    let today = date(2026, 11, 10);
    let judged = trew::judge(&standards, &Supplied::default(), today);
    let about = trew::About::new(
        "acme/widgets",
        "acme/standards",
        "2026-11-10T00:00:00Z".parse().unwrap(),
        "trew test",
    );
    let suites = trew::judge_suites(&standards, &Supplied::default());
    let bytes = trew::trew_compliance_report_v1(&about, &standards, &judged, &suites);
    let report: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(report["$type"], "trew/compliance-report/v1");
    assert_eq!(report["suites"], serde_json::json!([]));
    #[expect(deprecated, reason = "the test checks the deprecated writer")]
    let bytes = trew::rules_report_v3(&about, &standards, &judged, &suites);
    let report: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(report["$type"], "rules/report/v3");
}

#[test]
fn a_suite_is_judged_from_results_built_in_memory() {
    let dir = repository();
    let text = format!(
        "{STANDARDS}[[suite]]\nname = \"gates\"\ngroups = [\"scan\"]\ncases = [\"lane\"]\n"
    );
    let standards = trew::parse(dir.path(), &text).unwrap();
    assert_eq!(standards.suite("gates").unwrap().cases, ["lane"]);
    let supplied = Supplied::new(vec![Found::new("gates", "lane", None, Outcome::Pass)]);
    let suites = trew::judge_suites(&standards, &supplied);
    let outcomes: Vec<&trew::SuiteOutcome> = suites.iter().map(|suite| &suite.outcome).collect();
    assert_eq!(outcomes, [&trew::SuiteOutcome::Pass]);
}
