//! standards.toml's `[[opt_out]]` and `[[not_applicable]]`, and the rules
//! of an adopted profile that nothing accounts for, through `trew report`
//! and `trew validate`.

use serde_json::Value;

use crate::support::{assert_exit, assert_valid_report, json_file, json_of, repository, trew};

/// The head of a standards.toml that declares.
const HEAD: &str = "schema = \"trew/standards/v2\"\nrepository = \"acme/widgets\"\nset = \"acme/standards\"\n[[adopt]]\nfile = \"example.toml\"\nindex = \"index.toml\"\n";

/// A map that adopts the profile `base` and binds EX-1.
const MAP: &str = "schema = \"example-standards/adoption/v1\"\nprofiles = [\"base\"]\n[[binding]]\nrule = \"EX-1\"\nchecks = [\"review\"]\n";

/// The index: EX-1, EX-2 and EX-3 in the profile `base`, SVC-1 in
/// `service`.
const INDEX: &str = "schema = \"trew/index/v3\"\nstandard = \"example-standards\"\nsource = \"acme/example-standards\"\ncommit = \"1111111111111111111111111111111111111111\"\ngroups_commit = \"2222222222222222222222222222222222222222\"\n\n[groups]\n\"testing\" = \"Tests\"\n\n[rules]\n\"EX-1\" = { group = \"testing\", profile = \"base\" }\n\"EX-2\" = { group = \"testing\", profile = \"base\" }\n\"EX-3\" = { group = \"testing\", profile = \"base\" }\n\"SVC-1\" = { group = \"testing\", profile = \"service\" }\n";

/// EX-2 opted out with a link.
const OPT_OUT: &str = "[[opt_out]]\nrule = \"example-standards/EX-2\"\nreason = \"The tool keeps no state.\"\nlink = \"https://github.com/acme/widgets/issues/3\"\n";

/// Returns a repository whose standards.toml is [`HEAD`] and `body`.
fn with(body: &str) -> tempfile::TempDir {
    repository(&[
        ("standards.toml", &format!("{HEAD}{body}")),
        ("example.toml", MAP),
        ("index.toml", INDEX),
    ])
}

/// Returns each row's rule, state and detail from `trew report --json`.
fn rows(dir: &std::path::Path) -> Vec<(String, String, String)> {
    let output = trew(dir, &["report", "--json"]);
    assert_exit(&output, 0);
    json_of(&output)["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["rule"].as_str().unwrap().to_owned(),
                row["state"].as_str().unwrap().to_owned(),
                row["detail"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn trew_report_prints_an_opted_out_a_not_applicable_and_a_not_reported_row_with_why() {
    let dir = with(OPT_OUT);
    let rows = rows(dir.path());
    for expected in [
        (
            "example-standards/EX-3",
            "not_reported",
            "no binding, [[opt_out]] or [[not_applicable]] entry names it",
        ),
        (
            "example-standards/EX-2",
            "opted_out",
            "The tool keeps no state.",
        ),
        (
            "example-standards/SVC-1",
            "not_applicable",
            "The map adopts no service profile.",
        ),
    ] {
        assert!(
            rows.iter().any(|(rule, state, detail)| (
                rule.as_str(),
                state.as_str(),
                detail.as_str()
            ) == expected),
            "{expected:?} is not in {rows:#?}"
        );
    }
}

#[test]
fn the_report_gives_each_rule_of_the_index_a_result_and_passes_the_trew_compliance_report_v1_schema()
 {
    let dir = with(OPT_OUT);
    let output = trew(dir.path(), &["report", "--out", "report.json"]);
    assert_exit(&output, 0);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Wrote trew/compliance-report/v1 to report.json."),
        "{stderr}"
    );
    assert!(stderr.contains("1 is not_reported"), "{stderr}");
    let report = json_file(&dir.path().join("report.json"));
    assert_valid_report(&report);
    let results: Vec<(&str, &str, &Value)> = report["rules"]
        .as_array()
        .unwrap()
        .iter()
        .map(|rule| {
            (
                rule["id"].as_str().unwrap(),
                rule["result"].as_str().unwrap(),
                &rule["declared_by"],
            )
        })
        .collect();
    assert_eq!(
        results,
        [
            ("/rules/example-standards/EX-1", "no_run", &Value::Null),
            (
                "/rules/example-standards/EX-2",
                "opted_out",
                &Value::from("standards.toml")
            ),
            (
                "/rules/example-standards/EX-3",
                "not_reported",
                &Value::Null
            ),
            (
                "/rules/example-standards/SVC-1",
                "not_applicable",
                &Value::from("profile")
            ),
        ]
    );
}

#[test]
fn a_refused_declaration_fails_validate_and_report_with_its_code_and_line_and_its_twin_passes() {
    for (body, code) in [
        (
            OPT_OUT.replace("EX-2", "SVC-1"),
            "trew::standards::unknown_rule",
        ),
        (
            OPT_OUT.replace("https://", "http://"),
            "trew::standards::invalid",
        ),
        (
            OPT_OUT.replace("EX-2", "EX-1"),
            "trew::standards::declared_twice",
        ),
    ] {
        let dir = with(&body);
        for command in ["validate", "report"] {
            let output = trew(dir.path(), &[command]);
            assert_exit(&output, 1);
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert!(stderr.contains(code), "{command}: {stderr}");
            assert!(stderr.contains("standards.toml:7"), "{command}: {stderr}");
        }
    }
    assert_exit(&trew(with(OPT_OUT).path(), &["validate"]), 0);
}
