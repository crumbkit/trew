//! The contract with compliance-site: the report trew writes for the
//! fixture repository and its results file builds a compliance page with the expected cell
//! states, in the compliance-site release that CI pins.
//!
//! The test needs that compliance-site, whose path TREW_COMPLIANCE_SITE
//! gives. CI's `contract` job installs it with
//! `cargo install --locked --git https://github.com/crumbkit/compliance-site --rev <commit> crumbkit-compliance-site`,
//! and .config/nextest.toml leaves this test binary out of a plain run.

#![cfg(test)]
#![expect(
    clippy::disallowed_methods,
    reason = "the test starts trew, git and compliance-site, and writes fixture files"
)]

#[path = "cli/support.rs"]
#[expect(dead_code, reason = "the CLI tests use the rest of the helpers")]
mod support;

use std::path::PathBuf;
use std::process::Command;

use serde_json::Value;

use support::{assert_exit, fixture_repository, json_file, trew};

/// The compliance-site config the test builds with: the fixture
/// repository, compared with the set its standards.toml names.
const CONFIG: &str = r#"schema = "compliance-site/config/v1"
title = "Compliance"

[source]
kind = "github-artifact"
workflow = "ci.yml"
artifact = "compliance"
branch = "main"

[imposed]
name = "standards"
from = "crumbkit/standards"

[[repositories]]
name = "acme/widgets"
"#;

/// Returns the compliance-site that TREW_COMPLIANCE_SITE names.
fn compliance_site() -> PathBuf {
    std::env::var_os("TREW_COMPLIANCE_SITE").map_or_else(
        || panic!("set TREW_COMPLIANCE_SITE to the path of the pinned compliance-site"),
        PathBuf::from,
    )
}

/// Writes trew's report for `dir` into `dir/reports` with the fixture's
/// results file, builds the page with `config`, and returns the build's
/// `data`.
fn build(dir: &std::path::Path, config: &str) -> Value {
    let reports = dir.join("reports");
    std::fs::create_dir_all(reports.join("acme")).unwrap();
    let output = trew(
        dir,
        &[
            "report",
            "--results",
            "results.json",
            "--out",
            "reports/acme/widgets.json",
        ],
    );
    assert_exit(&output, 0);
    let report = json_file(&reports.join("acme/widgets.json"));
    let generated: String = report["generated"].as_str().unwrap().to_owned();
    std::fs::write(dir.join("compliance.toml"), config).unwrap();
    let built = Command::new(compliance_site())
        .args([
            "build",
            "--config",
            "compliance.toml",
            "--reports",
            "reports",
        ])
        .args(["--built-at", &generated, "--json"])
        .current_dir(dir)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("XDG_STATE_HOME", dir.join(".state"))
        .output()
        .unwrap();
    assert_exit(&built, 0);
    let document: Value = serde_json::from_slice(&built.stdout).unwrap();
    document["data"].clone()
}

/// Appends `text` to the fixture file `name` in `dir`.
fn append(dir: &std::path::Path, name: &str, text: &str) {
    let path = dir.join(name);
    let mut contents = std::fs::read_to_string(&path).unwrap();
    contents.push_str(text);
    std::fs::write(path, contents).unwrap();
}

#[test]
fn an_adopted_rule_and_a_supplied_rule_in_one_concern_group_draw_in_one_row() {
    let dir = fixture_repository();
    append(
        dir.path(),
        "example-standards.toml",
        "\n[[binding]]\nrule = \"BASE-58\"\nowners = [\"tool.toml\"]\nchecks = [\"review\"]\n",
    );
    let index = std::fs::read_to_string(dir.path().join("example-index.toml"))
        .unwrap()
        .replace(
            "[groups]\n",
            "[groups]\n\"language-version\" = \"Language version\"\n",
        )
        .replace(
            "[rules]\n",
            "[rules]\n\"BASE-58\" = { group = \"language-version\", profile = \"base\" }\n",
        );
    std::fs::write(dir.path().join("example-index.toml"), index).unwrap();
    append(
        dir.path(),
        "standards.toml",
        "\n[[group]]\nname = \"language-version\"\n",
    );
    let results = std::fs::read_to_string(dir.path().join("results.json"))
        .unwrap()
        .replace(
            "\n  ]",
            ",\n    {\"id\": \"language-version/go-version\", \"text\": \"Go is pinned.\", \"result\": \"pass\"}\n  ]",
        );
    std::fs::write(dir.path().join("results.json"), results).unwrap();
    let config = format!("{CONFIG}\n[matrix]\none_row = [\"/rules/groups/language-version\"]\n");
    let data = build(dir.path(), &config);
    let joined = data["joined"].as_array().unwrap();
    assert_eq!(joined.len(), 1, "{joined:#?}");
    let row = joined.first().unwrap();
    assert_eq!(row["group"], "/rules/groups/language-version");
    assert_eq!(row["title"], "Language version");
    assert_eq!(row["by"], "one_row");
    assert_eq!(
        row["members"],
        serde_json::json!([
            "/rules/example-standards/BASE-58",
            "/rules/language-version/go-version"
        ])
    );
    assert_eq!(row["cells"][0]["repository"], "acme/widgets");
    assert_eq!(
        row["cells"][0]["reaching"].as_array().unwrap().len(),
        2,
        "{row:#}"
    );
}

#[test]
fn a_word_limit_draws_as_a_measured_row_that_is_failing_when_a_file_is_over_and_else_current() {
    let dir = fixture_repository();
    std::fs::write(dir.path().join("SHORT.md"), "Two words\n").unwrap();
    std::fs::write(dir.path().join("LONG.md"), "These are four words\n").unwrap();
    append(
        dir.path(),
        "standards.toml",
        r#"
[[group]]
name = "size"

[[group.limit]]
rule = "short"
files = "SHORT.md"
max_words = 2

[[group.limit]]
rule = "long"
files = "LONG.md"
max_words = 3
"#,
    );
    let data = build(dir.path(), CONFIG);
    let rows = data["rows"].as_array().unwrap();
    for (id, state) in [("short", "current"), ("long", "failing")] {
        let row = rows
            .iter()
            .find(|row| row["id"] == format!("/rules/size/{id}"))
            .unwrap();
        assert_eq!(row["section"], "measured", "{row:#}");
        assert_eq!(row["cells"][0]["state"], state, "{row:#}");
    }
}

#[test]
fn compliance_site_builds_the_page_from_the_report_with_the_expected_cell_states() {
    let dir = fixture_repository();
    let data = &build(dir.path(), CONFIG);
    let repository = &data["repositories"][0];
    assert_eq!(repository["name"], "acme/widgets");
    assert_eq!(repository["report"], "current");
    assert_eq!(
        repository["board_version"],
        concat!("trew ", env!("CARGO_PKG_VERSION"))
    );
    assert_eq!(repository["drift"]["other_set"], false);
    let rows: Vec<(String, String, String)> = data["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["id"].as_str().unwrap().to_owned(),
                row["section"].as_str().unwrap().to_owned(),
                row["cells"][0]["state"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    let rules = [
        ("/rules/local/lints", "failing"),
        ("/rules/local/readme", "current"),
        ("/rules/local/runbook", "stale"),
        ("/rules/local/slow", "not_readable"),
        ("/rules/local/threat-model", "stale"),
        ("/rules/example-standards/BASE-50", "current"),
        ("/rules/example-standards/BASE-5", "opted_out"),
        ("/rules/example-standards/CLI-3", "not_applicable"),
        ("/rules/scan/secrets", "current"),
    ];
    let suites = [
        ("/suites/widgets-gates", "current"),
        ("/suites/widgets-browsers", "failing"),
        ("/suites/widgets-soak", "not_readable"),
    ];
    let expected: Vec<(&str, &str, &str)> = rules
        .map(|(id, state)| (id, "written", state))
        .into_iter()
        .chain(suites.map(|(id, state)| (id, "suite", state)))
        .collect();
    for (id, section, state) in &expected {
        assert!(
            rows.iter()
                .any(|(row, part, cell)| row == id && part == section && cell == state),
            "{id} is not a {section} row in state {state}: {rows:#?}"
        );
    }
    assert_eq!(rows.len(), expected.len(), "{rows:#?}");
    let browsers = data["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["id"] == "/suites/widgets-browsers")
        .unwrap();
    assert_eq!(
        browsers["cells"][0]["run"]["failed"],
        serde_json::json!([{"case": "phone", "note": null}])
    );
}
