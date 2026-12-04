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
const CONFIG: &str = r#"schema = "flightdeck/compliance-config/v1"
title = "Compliance"

[source]
kind = "github-artifact"
workflow = "ci.yml"
artifact = "compliance"
branch = "main"

[imposed]
name = "standards"
from = "acme/standards"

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

#[test]
fn compliance_site_builds_the_page_from_the_report_with_the_expected_cell_states() {
    let dir = fixture_repository();
    let reports = dir.path().join("reports");
    std::fs::create_dir_all(reports.join("acme")).unwrap();
    let output = trew(
        dir.path(),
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
    std::fs::write(dir.path().join("compliance.toml"), CONFIG).unwrap();
    let built = Command::new(compliance_site())
        .args([
            "build",
            "--config",
            "compliance.toml",
            "--reports",
            "reports",
        ])
        .args(["--built-at", &generated, "--json"])
        .current_dir(dir.path())
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("XDG_STATE_HOME", dir.path().join(".state"))
        .output()
        .unwrap();
    assert_exit(&built, 0);
    let document: Value = serde_json::from_slice(&built.stdout).unwrap();
    let data = &document["data"];
    let repository = &data["repositories"][0];
    assert_eq!(repository["name"], "acme/widgets");
    assert_eq!(repository["report"], "current");
    assert_eq!(repository["board_version"], "trew 0.1.0");
    assert_eq!(repository["drift"]["other_set"], false);
    let cells: Vec<(String, String, String)> = data["rows"]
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
    let expected = [
        ("/rules/local/lints", "failing"),
        ("/rules/local/readme", "current"),
        ("/rules/local/runbook", "stale"),
        ("/rules/local/slow", "not_readable"),
        ("/rules/local/threat-model", "stale"),
        ("/rules/rust-standards/BASE-50", "current"),
        ("/rules/scan/secrets", "current"),
    ];
    for (id, state) in expected {
        assert!(
            cells
                .iter()
                .any(|(row, section, cell)| row == id && section == "written" && cell == state),
            "{id} is not a written row in state {state}: {cells:#?}"
        );
    }
    assert_eq!(cells.len(), expected.len(), "{cells:#?}");
}
