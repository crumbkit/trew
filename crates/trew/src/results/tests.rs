use std::path::{Path, PathBuf};

use super::{
    Found, Outcome, RESULTS_MAX_BYTES, RESULTS_WARN_BYTES, ResultsError, Supplied, read_results,
};
use crate::{Code, Group, Rule, Standards};

/// Returns standards with the rule `local/readme` and the group `scan`.
fn standards() -> Standards {
    Standards {
        repository: "acme/widgets".to_owned(),
        set: "acme/standards".to_owned(),
        adopted: Vec::new(),
        rules: vec![Rule::new(
            "local",
            "readme",
            "There is a README.",
            "scripts/readme",
        )],
        groups: vec![
            Group::new("scan", "scan", true),
            Group::new("local", "Local rules", false),
        ],
        suites: Vec::new(),
        set_commit: None,
        layout: None,
        warnings: Vec::new(),
    }
}

/// Writes each of `files`, a name and its bytes, into a new directory and
/// reads them in order.
fn read(files: &[(&str, &[u8])]) -> Result<Supplied, ResultsError> {
    let dir = tempfile::tempdir().unwrap();
    for (name, bytes) in files {
        #[expect(
            clippy::disallowed_methods,
            reason = "the test writes its fixture files"
        )]
        std::fs::write(dir.path().join(name), bytes).unwrap();
    }
    let names: Vec<PathBuf> = files.iter().map(|(name, _)| PathBuf::from(name)).collect();
    read_results(dir.path(), &names, &standards())
}

/// Returns a results document of `rules`, JSON entries.
fn document(rules: &str) -> Vec<u8> {
    format!("{{\"schema\": \"trew/results/v1\", \"rules\": [{rules}]}}").into_bytes()
}

/// Returns the code of the refusal of `files`.
fn refusal(files: &[(&str, &[u8])]) -> String {
    read(files).unwrap_err().code.as_str().to_owned()
}

/// A result for the declared rule `local/readme`.
const README_PASSES: &str = r#"{"id": "local/readme", "result": "pass"}"#;

/// A result for the rule `scan/secrets` of the group `scan`.
const SECRETS_FAIL: &str = r#"{"id": "scan/secrets", "text": "No secret is committed.", "result": "fail", "output": "a key in .env"}"#;

#[test]
fn a_file_gives_a_declared_rule_and_a_group_rule_their_outcomes() {
    let supplied = read(&[(
        "r.json",
        &document(&format!("{README_PASSES}, {SECRETS_FAIL}")),
    )])
    .unwrap();
    assert_eq!(
        supplied.found,
        [
            Found {
                group: "local".to_owned(),
                id: "readme".to_owned(),
                text: None,
                outcome: Outcome::Pass,
            },
            Found {
                group: "scan".to_owned(),
                id: "secrets".to_owned(),
                text: Some("No secret is committed.".to_owned()),
                outcome: Outcome::Fail {
                    output: "a key in .env".to_owned(),
                },
            },
        ]
    );
    assert!(supplied.large.is_empty());
}

#[test]
fn not_run_carries_its_code_and_message_or_trews_own() {
    let supplied = read(&[(
        "r.json",
        &document(
            r#"{"id": "local/readme", "result": "not_run", "code": "team::scans::timeout", "message": "slow"},
               {"id": "scan/secrets", "text": "t", "result": "not_run"}"#,
        ),
    )])
    .unwrap();
    let outcomes: Vec<&Outcome> = supplied.found.iter().map(|found| &found.outcome).collect();
    assert_eq!(
        outcomes,
        [
            &Outcome::NotRun {
                code: Code::new("team::scans::timeout").unwrap(),
                message: "slow".to_owned(),
            },
            &Outcome::NotRun {
                code: Code::new("trew::results::not_run").unwrap(),
                message: "the script could not judge the rule".to_owned(),
            },
        ]
    );
}

#[test]
fn a_file_that_is_not_json_is_refused_as_invalid_and_its_json_twin_is_read() {
    assert_eq!(refusal(&[("r.json", b"pass")]), "trew::results::invalid");
    assert!(read(&[("r.json", &document(README_PASSES))]).is_ok());
}

#[test]
fn another_schema_or_an_unknown_key_or_result_is_refused_as_invalid() {
    for bytes in [
        br#"{"schema": "trew/results/v2", "rules": []}"#.to_vec(),
        br#"{"schema": "trew/results/v1", "rules": [], "extra": 1}"#.to_vec(),
        document(r#"{"id": "local/readme", "result": "stale"}"#),
        document(r#"{"id": "readme", "result": "pass"}"#),
        document(r#"{"id": "local/readme", "result": "not_run", "code": "Bad Code"}"#),
    ] {
        assert_eq!(refusal(&[("r.json", &bytes)]), "trew::results::invalid");
    }
}

#[test]
fn an_unknown_id_is_refused_and_its_declared_twin_is_read() {
    assert_eq!(
        refusal(&[(
            "r.json",
            &document(r#"{"id": "local/licence", "result": "pass"}"#)
        )]),
        "trew::results::unknown_id"
    );
    assert_eq!(
        refusal(&[(
            "r.json",
            &document(r#"{"id": "audit/x", "text": "t", "result": "pass"}"#)
        )]),
        "trew::results::unknown_id"
    );
    assert!(read(&[("r.json", &document(README_PASSES))]).is_ok());
}

#[test]
fn a_duplicate_id_in_one_file_is_refused_and_its_twin_with_one_is_read() {
    assert_eq!(
        refusal(&[(
            "r.json",
            &document(&format!("{README_PASSES}, {README_PASSES}"))
        )]),
        "trew::results::duplicate_id"
    );
    assert!(read(&[("r.json", &document(README_PASSES))]).is_ok());
}

#[test]
fn a_duplicate_id_across_two_files_is_refused_and_its_twin_with_other_ids_is_read() {
    assert_eq!(
        refusal(&[
            ("a.json", &document(README_PASSES)),
            ("b.json", &document(README_PASSES)),
        ]),
        "trew::results::duplicate_id"
    );
    let supplied = read(&[
        ("a.json", &document(README_PASSES)),
        ("b.json", &document(SECRETS_FAIL)),
    ])
    .unwrap();
    assert_eq!(supplied.found.len(), 2);
}

#[test]
fn a_group_rule_without_text_and_a_declared_rule_with_text_are_refused() {
    assert_eq!(
        refusal(&[(
            "r.json",
            &document(r#"{"id": "scan/secrets", "result": "pass"}"#)
        )]),
        "trew::results::invalid"
    );
    assert_eq!(
        refusal(&[(
            "r.json",
            &document(r#"{"id": "local/readme", "text": "t", "result": "pass"}"#)
        )]),
        "trew::results::invalid"
    );
}

#[test]
fn a_blank_text_on_a_declared_rule_is_read_as_absent_and_its_twin_with_text_is_refused() {
    for blank in ["", "  ", " \t\r\n"] {
        let entry = format!(
            r#"{{"id": "local/readme", "text": {}, "result": "pass"}}"#,
            serde_json::to_string(blank).unwrap()
        );
        let supplied = read(&[("r.json", &document(&entry))]).unwrap();
        let found = supplied.found.first().unwrap();
        assert_eq!(found.outcome, Outcome::Pass, "{entry}");
        assert_eq!(found.text, None, "{entry}");
    }
    assert_eq!(
        refusal(&[(
            "r.json",
            &document(r#"{"id": "local/readme", "text": "t", "result": "pass"}"#)
        )]),
        "trew::results::invalid"
    );
}

#[test]
fn only_spaces_tabs_and_line_breaks_are_blank_and_other_whitespace_is_refused() {
    for other in [r"\u0085", r"\ufeff", r"\u00a0"] {
        let entry = format!(r#"{{"id": "local/readme", "result": "pass", "output": "{other}"}}"#);
        assert_eq!(
            refusal(&[("r.json", &document(&entry))]),
            "trew::results::invalid",
            "{entry}"
        );
    }
    let blank = r#"{"id": "local/readme", "result": "pass", "output": " \t\r\n"}"#;
    assert!(read(&[("r.json", &document(blank))]).is_ok());
}

/// Returns a results document padded with spaces to `bytes` bytes.
fn padded(bytes: u64) -> Vec<u8> {
    let mut document = document(README_PASSES);
    let size = usize::try_from(bytes).unwrap();
    document.resize(size, b' ');
    document
}

#[test]
fn a_file_over_16_mib_is_refused_as_too_large_and_its_twin_at_16_mib_is_read_with_a_warning() {
    let error = read(&[("r.json", &padded(RESULTS_MAX_BYTES + 1))]).unwrap_err();
    assert_eq!(error.code.as_str(), "trew::results::too_large");
    assert_eq!(error.file, Path::new("r.json"));
    let supplied = read(&[("r.json", &padded(RESULTS_MAX_BYTES))]).unwrap();
    assert_eq!(supplied.large.len(), 1);
    assert_eq!(supplied.large.first().unwrap().bytes, RESULTS_MAX_BYTES);
}

#[test]
fn a_file_past_8_mib_warns_and_its_twin_at_8_mib_does_not() {
    let large = read(&[("r.json", &padded(RESULTS_WARN_BYTES + 1))]).unwrap();
    assert_eq!(large.large.len(), 1);
    let at_limit = read(&[("r.json", &padded(RESULTS_WARN_BYTES))]).unwrap();
    assert!(at_limit.large.is_empty());
}

#[test]
fn a_missing_file_is_refused_as_unreadable() {
    let dir = tempfile::tempdir().unwrap();
    let error = read_results(dir.path(), &[PathBuf::from("none.json")], &standards()).unwrap_err();
    assert_eq!(error.code.as_str(), "trew::results::unreadable");
    assert!(error.to_string().starts_with("none.json: "), "{error}");
}

#[test]
fn a_field_that_does_not_belong_to_its_result_is_refused_as_invalid() {
    for (entry, field) in [
        (
            r#"{"id": "local/readme", "result": "pass", "code": "team::scans::timeout"}"#,
            "`code`",
        ),
        (
            r#"{"id": "local/readme", "result": "pass", "message": "slow"}"#,
            "`message`",
        ),
        (
            r#"{"id": "local/readme", "result": "pass", "output": "ignored"}"#,
            "`output`",
        ),
        (
            r#"{"id": "local/readme", "result": "fail", "code": "team::scans::timeout"}"#,
            "`code`",
        ),
        (
            r#"{"id": "local/readme", "result": "fail", "message": "slow"}"#,
            "`message`",
        ),
        (
            r#"{"id": "local/readme", "result": "not_run", "output": "ignored"}"#,
            "`output`",
        ),
    ] {
        let error = read(&[("r.json", &document(entry))]).unwrap_err();
        assert_eq!(error.code.as_str(), "trew::results::invalid", "{entry}");
        assert!(error.message.contains("local/readme"), "{}", error.message);
        assert!(error.message.contains(field), "{field}: {}", error.message);
    }
}

#[test]
fn a_blank_field_is_read_as_absent_and_its_twin_with_text_is_refused() {
    for blank in ["\"\"", "\"  \"", "\" \\t\\r\\n\""] {
        let pass = format!(
            r#"{{"id": "local/readme", "result": "pass", "output": {blank}, "code": {blank}, "message": {blank}}}"#
        );
        let supplied = read(&[("r.json", &document(&pass))]).unwrap();
        assert_eq!(supplied.found.first().unwrap().outcome, Outcome::Pass);
        let not_run = format!(
            r#"{{"id": "local/readme", "result": "not_run", "output": {blank}, "code": {blank}, "message": {blank}}}"#
        );
        let supplied = read(&[("r.json", &document(&not_run))]).unwrap();
        assert_eq!(
            supplied.found.first().unwrap().outcome,
            Outcome::NotRun {
                code: Code::trew("results", "not_run"),
                message: "the script could not judge the rule".to_owned(),
            }
        );
        let fail = format!(
            r#"{{"id": "local/readme", "result": "fail", "output": {blank}, "code": {blank}, "message": {blank}}}"#
        );
        let supplied = read(&[("r.json", &document(&fail))]).unwrap();
        assert_eq!(
            supplied.found.first().unwrap().outcome,
            Outcome::Fail {
                output: String::new()
            }
        );
    }
    let given = r#"{"id": "local/readme", "result": "pass", "output": "x"}"#;
    assert_eq!(
        refusal(&[("r.json", &document(given))]),
        "trew::results::invalid"
    );
}

#[test]
fn each_field_given_with_the_result_it_belongs_to_is_read() {
    for entry in [
        r#"{"id": "local/readme", "result": "pass"}"#,
        r#"{"id": "local/readme", "result": "fail", "output": "error: unused import"}"#,
        r#"{"id": "local/readme", "result": "not_run", "code": "team::scans::timeout", "message": "slow"}"#,
    ] {
        assert!(read(&[("r.json", &document(entry))]).is_ok(), "{entry}");
    }
}
