//! `trew check`: its rows, its exit codes, `--rule` and imports.

use serde_json::Value;

use crate::support::{HEAD, assert_exit, json_file, json_of, repository, rule, standards, trew};

/// Returns the state and rule of each row that `trew check --json` printed.
fn states(document: &Value) -> Vec<(String, String)> {
    document["data"]
        .as_array()
        .unwrap_or_else(|| panic!("no rows in {document:#}"))
        .iter()
        .map(|row| {
            (
                row["state"].as_str().unwrap().to_owned(),
                row["rule"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

#[test]
fn check_prints_one_row_per_rule_failing_rows_first_and_exits_with_1() {
    let body = format!(
        "{}{}{}",
        rule("a-builds", "\"true\""),
        rule("b-docs", "\"review\""),
        rule("c-lints", "\"seq 1 30; exit 2\"")
    );
    let dir = standards(&body);
    let output = trew(dir.path(), &["check", "--json"]);
    assert_exit(&output, 1);
    assert_eq!(
        states(&json_of(&output)),
        [
            ("failing".to_owned(), "local/c-lints".to_owned()),
            ("stale".to_owned(), "local/b-docs".to_owned()),
            ("current".to_owned(), "local/a-builds".to_owned()),
        ]
    );
}

#[test]
fn a_failing_row_prints_its_last_20_lines_and_a_passing_row_none() {
    let body = format!(
        "{}{}",
        rule("builds", "\"echo quiet\""),
        rule("lints", "\"seq 1 30; exit 2\"")
    );
    let dir = standards(&body);
    let output = trew(dir.path(), &["check"]);
    assert_exit(&output, 1);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("the command exited with 2"), "{stdout}");
    assert!(stdout.contains("30"), "{stdout}");
    assert!(!stdout.lines().any(|line| line.trim() == "10"), "{stdout}");
    assert!(!stdout.contains("quiet"), "{stdout}");
    let failing = stdout.find("local/lints").unwrap();
    let passing = stdout.find("local/builds").unwrap();
    assert!(failing < passing, "{stdout}");
}

#[test]
fn a_run_whose_checks_all_pass_exits_with_0() {
    let dir = standards(&rule("builds", "\"true\""));
    assert_exit(&trew(dir.path(), &["check"]), 0);
}

#[test]
fn a_stale_row_prints_the_lines_to_add_and_only_warns() {
    let body = format!(
        "{}reviewed = {{ by = \"a.person\", on = 2020-01-01 }}\n",
        rule("docs", "\"review\"")
    );
    let dir = standards(&body);
    let output = trew(dir.path(), &["check"]);
    assert_exit(&output, 0);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("reviewed = { by = \"<your name>\", on = "),
        "{stdout}"
    );
}

#[test]
fn rule_runs_only_the_named_rule_and_an_unknown_name_is_refused() {
    let body = format!(
        "{}{}",
        rule("lints", "\"false\""),
        rule("builds", "\"true\"")
    );
    let dir = standards(&body);
    let output = trew(dir.path(), &["check", "--rule", "local/builds", "--json"]);
    assert_exit(&output, 0);
    assert_eq!(
        states(&json_of(&output)),
        [("current".to_owned(), "local/builds".to_owned())]
    );
    let unknown = trew(dir.path(), &["check", "--rule", "local/nope"]);
    assert_exit(&unknown, 1);
    assert!(
        String::from_utf8_lossy(&unknown.stderr).contains("trew::checks::unknown_rule"),
        "{}",
        String::from_utf8_lossy(&unknown.stderr)
    );
}

#[test]
fn an_import_with_valid_results_adds_its_rules_in_its_own_group() {
    let scan = "#!/bin/sh\necho '{\"schema\":\"trew/results/v1\",\"rules\":[{\"id\":\"secrets\",\"text\":\"No secret is committed.\",\"result\":\"pass\"}]}'\n";
    let dir = repository(&[
        (
            "standards.toml",
            &format!("{HEAD}[[import]]\nname = \"scan\"\ncommand = \"sh scan.sh\"\n"),
        ),
        ("scan.sh", scan),
    ]);
    let output = trew(dir.path(), &["check", "--out", "report.json"]);
    assert_exit(&output, 0);
    let report = json_file(&dir.path().join("report.json"));
    assert_eq!(report["rules"][0]["id"], "/rules/scan/secrets");
    assert_eq!(report["rules"][0]["groups"][0], "/rules/groups/scan");
    assert_eq!(report["refused"], serde_json::json!([]));
}

#[test]
fn an_import_that_fails_is_refused_with_its_rules_absent_and_exits_with_1() {
    let dir = repository(&[(
        "standards.toml",
        &format!(
            "{HEAD}[[import]]\nname = \"scan\"\ncommand = \"echo broken >&2; exit 3\"\n{}",
            rule("builds", "\"true\"")
        ),
    )]);
    let output = trew(dir.path(), &["check", "--out", "report.json"]);
    assert_exit(&output, 1);
    let report = json_file(&dir.path().join("report.json"));
    let ids: Vec<&Value> = report["rules"]
        .as_array()
        .unwrap()
        .iter()
        .map(|rule| &rule["id"])
        .collect();
    assert_eq!(ids, ["/rules/local/builds"]);
    assert_eq!(report["refused"][0]["code"], "trew::imports::failed");
    assert!(
        report["refused"][0]["message"]
            .as_str()
            .unwrap()
            .contains("the import scan supplied no rules")
    );
}

#[test]
fn an_import_that_prints_invalid_json_or_a_duplicate_id_is_refused() {
    for (command, code) in [
        ("echo not-json", "trew::imports::invalid"),
        (
            "echo '{\\\"schema\\\":\\\"trew/results/v1\\\",\\\"rules\\\":[{\\\"id\\\":\\\"a\\\",\\\"text\\\":\\\"A\\\",\\\"result\\\":\\\"pass\\\"},{\\\"id\\\":\\\"a\\\",\\\"text\\\":\\\"A\\\",\\\"result\\\":\\\"pass\\\"}]}'",
            "trew::imports::duplicate_id",
        ),
    ] {
        let dir = standards(&format!(
            "[[import]]\nname = \"scan\"\ncommand = \"{command}\"\n"
        ));
        let output = trew(dir.path(), &["check", "--out", "report.json"]);
        assert_exit(&output, 1);
        let report = json_file(&dir.path().join("report.json"));
        assert_eq!(report["refused"][0]["code"], code, "{command}");
    }
}

#[test]
fn check_reads_a_real_rust_and_typescript_adoption_map_with_commands_and_prose() {
    let fixtures = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../trew/tests/fixtures/adoption"
    );
    let rust = std::fs::read_to_string(format!("{fixtures}/rust-standards.toml")).unwrap();
    let typescript =
        std::fs::read_to_string(format!("{fixtures}/typescript-standards.toml")).unwrap();
    let dir = repository(&[
        (
            "standards.toml",
            &format!(
                "{HEAD}[[adopt]]\nfile = \"rust-standards.toml\"\n[[adopt]]\nfile = \"ui/typescript-standards.toml\"\n"
            ),
        ),
        ("rust-standards.toml", &rust),
        ("ui/typescript-standards.toml", &typescript),
        ("src/spawn.rs", "// the process owner\n"),
    ]);
    let output = trew(dir.path(), &["check", "--json"]);
    assert_exit(&output, 1);
    let rows = states(&json_of(&output));
    assert_eq!(
        rows,
        [
            (
                "failing".to_owned(),
                "typescript-standards/EMB-5".to_owned()
            ),
            ("stale".to_owned(), "rust-standards/BASE-50".to_owned()),
            ("stale".to_owned(), "rust-standards/PROC-1".to_owned()),
            ("stale".to_owned(), "typescript-standards/BASE-7".to_owned()),
        ]
    );
}
