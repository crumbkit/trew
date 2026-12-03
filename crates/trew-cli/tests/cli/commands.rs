//! `trew list`, `trew validate`, and the refusals of declarations that
//! cannot be read.

use crate::support::{assert_exit, json_of, repository, rule, standards, trew};

#[test]
fn list_prints_each_rule_and_its_check_and_runs_nothing() {
    let dir = standards(&rule("marks", "\"touch ran\""));
    let output = trew(dir.path(), &["list", "--json"]);
    assert_exit(&output, 0);
    let document = json_of(&output);
    assert_eq!(document["data"][0]["rule"], "local/marks");
    assert_eq!(document["data"][0]["check"], "touch ran");
    assert!(!dir.path().join("ran").exists());
}

#[test]
fn validate_reads_the_declarations_runs_nothing_and_exits_with_0() {
    let dir = standards(&rule("marks", "\"touch ran\""));
    let output = trew(dir.path(), &["validate"]);
    assert_exit(&output, 0);
    assert!(!dir.path().join("ran").exists());
}

#[test]
fn declarations_that_cannot_be_read_exit_with_2_and_write_no_report() {
    let dir = standards(&format!("colour = \"red\"\n{}", rule("x", "\"true\"")));
    for args in [
        &["check", "--out", "report.json"][..],
        &["list"][..],
        &["validate"][..],
    ] {
        let output = trew(dir.path(), args);
        assert_exit(&output, 2);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("trew::standards::invalid"), "{stderr}");
        assert!(stderr.contains("standards.toml:4"), "{stderr}");
    }
    assert!(!dir.path().join("report.json").exists());
}

#[test]
fn an_unknown_check_kind_exits_with_2_and_names_the_kinds_this_trew_knows() {
    let dir = standards(&rule("x", "{ kind = \"scanner\" }"));
    let output = trew(dir.path(), &["validate"]);
    assert_exit(&output, 2);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("trew::standards::unknown_kind"), "{stderr}");
    assert!(stderr.contains("command, review"), "{stderr}");
}

#[test]
fn a_missing_standards_toml_exits_with_2_and_prints_a_starter_file() {
    let dir = repository(&[("README.md", "hi")]);
    let output = trew(dir.path(), &["check"]);
    assert_exit(&output, 2);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("trew::standards::missing"), "{stderr}");
    assert!(
        stderr.contains("schema = \"trew/standards/v1\""),
        "{stderr}"
    );
}

#[test]
fn an_unknown_format_is_refused_and_writes_nothing() {
    let dir = standards(&rule("x", "\"true\""));
    let output = trew(dir.path(), &["check", "--out", "x.json", "--format", "csv"]);
    assert_exit(&output, 1);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("trew::reports::unknown_format"), "{stderr}");
    assert!(stderr.contains("rules/report/v3"), "{stderr}");
    assert!(!dir.path().join("x.json").exists());
}
