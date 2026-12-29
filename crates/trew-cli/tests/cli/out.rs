//! `trew report --out`: the report it writes, that a write that fails
//! leaves the earlier report, and that trew stops quietly when its
//! standard output closes.

use std::os::unix::fs::PermissionsExt as _;
use std::process::Stdio;

use crate::support::{
    HEAD, assert_exit, assert_valid, assert_valid_report, command, fixture_repository, golden,
    json_file, json_of, normalized, repository, results, rule, standards, trew,
};

#[test]
fn the_report_matches_the_trew_compliance_report_v1_schema() {
    let dir = fixture_repository();
    assert_exit(
        &trew(
            dir.path(),
            &[
                "report",
                "--results",
                "results.json",
                "--out",
                "report.json",
            ],
        ),
        0,
    );
    let report = json_file(&dir.path().join("report.json"));
    assert_valid_report(&report);
    assert_eq!(report["repository"]["name"], "acme/widgets");
    assert!(report["repository"]["commit"].is_string());
    assert_eq!(report["board"]["rules_from"], "crumbkit/standards");
}

/// Returns `report`, a `trew/compliance-report/v1` document, as the
/// `rules/report/v3` document it extends: its own id, a numeric
/// `board.version`, no `standards`, no rule with a result `rules/report/v3`
/// lacks, no `reason`, `link` or `declared_by` field and no count of those
/// results.
fn as_rules_report_v3(mut report: serde_json::Value) -> serde_json::Value {
    const ADDED: [&str; 3] = ["not_reported", "opted_out", "not_applicable"];
    report["$type"] = serde_json::Value::from("rules/report/v3");
    report["board"]["version"] = serde_json::Value::from("0.1.12");
    report.as_object_mut().unwrap().remove("standards");
    let rules = report["rules"].as_array_mut().unwrap();
    rules.retain(|rule| !ADDED.contains(&rule["result"].as_str().unwrap()));
    for rule in rules {
        let fields = rule.as_object_mut().unwrap();
        for key in ["reason", "link", "declared_by"] {
            fields.remove(key);
        }
    }
    for group in report["groups"].as_array_mut().unwrap() {
        let counts = group["counts"].as_object_mut().unwrap();
        for word in ADDED {
            counts.remove(word);
        }
    }
    report
}

#[test]
fn the_golden_report_meets_its_own_schema_and_board_s_rules_report_v3_schema() {
    let golden = schema_file("tests/golden/report.json");
    assert_valid("trew-compliance-report-v1.schema.json", &golden);
    assert_valid("rules-report-v3.schema.json", &as_rules_report_v3(golden));
}

#[test]
fn the_written_report_and_the_printed_rows_carry_different_ids() {
    let dir = fixture_repository();
    let output = trew(
        dir.path(),
        &[
            "report",
            "--results",
            "results.json",
            "--json",
            "--out",
            "report.json",
        ],
    );
    assert_exit(&output, 0);
    let printed = json_of(&output);
    let written = json_file(&dir.path().join("report.json"));
    assert_eq!(printed["schema"], "trew/report/v3");
    assert_eq!(written["$type"], "trew/compliance-report/v1");
    assert_ne!(printed["schema"], written["$type"]);
}

/// Reads the JSON file `path`, from trew-cli's directory.
fn schema_file(path: &str) -> serde_json::Value {
    json_file(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
}

#[test]
fn the_printed_rows_take_the_v3_schema_which_adds_the_summary_to_the_kept_v2_schema() {
    let v1 = schema_file("../../schemas/trew-report-v1.schema.json");
    let v2 = schema_file("../../schemas/trew-report-v2.schema.json");
    let v3 = schema_file("../../schemas/trew-report-v3.schema.json");
    assert_eq!(
        v3,
        schema_file("tests/golden/conventions/schemas/trew-report-v3.json"),
        "schemas/trew-report-v3.schema.json differs from what trew schemas show prints; copy the golden file over it"
    );
    assert_eq!(
        v2,
        schema_file("tests/released/trew-report-v2.json"),
        "schemas/trew-report-v2.schema.json is the schema that trew 0.10.0 printed"
    );
    assert_eq!(v1["title"], "trew/report/v1");
    assert_eq!(v2["title"], "trew/report/v2");
    assert_eq!(v3["title"], "trew/report/v3");
    assert!(v2["properties"].get("summary").is_none());
    assert_eq!(
        v3["$defs"]["ReportSummary"]["required"],
        serde_json::json!([
            "rules",
            "current",
            "failing",
            "not_readable",
            "stale",
            "not_reported",
            "opted_out",
            "not_applicable"
        ])
    );
    let states = |schema: &serde_json::Value| -> Vec<String> {
        schema["$defs"]["State"]["oneOf"]
            .as_array()
            .unwrap()
            .iter()
            .map(|state| state["const"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(states(&v1), ["failing", "not_readable", "stale", "current"]);
    assert_eq!(states(&v2), states(&v3));
    assert_eq!(
        states(&v3),
        [
            "failing",
            "not_readable",
            "stale",
            "not_reported",
            "current",
            "opted_out",
            "not_applicable"
        ]
    );
}

#[test]
fn a_write_that_fails_leaves_the_earlier_report_and_exits_with_1_and_its_writable_twin_replaces_it()
{
    let dir = repository(&[
        ("standards.toml", &format!("{HEAD}{}", rule("readme"))),
        ("out/report.json", "the earlier report\n"),
    ]);
    let out = dir.path().join("out");
    std::fs::set_permissions(&out, std::fs::Permissions::from_mode(0o555)).unwrap();
    let output = trew(dir.path(), &["report", "--out", "out/report.json"]);
    std::fs::set_permissions(&out, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_exit(&output, 1);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("trew::reports::out_failed"), "{stderr}");
    assert_eq!(
        std::fs::read_to_string(out.join("report.json")).unwrap(),
        "the earlier report\n"
    );
    assert_exit(
        &trew(dir.path(), &["report", "--out", "out/report.json"]),
        0,
    );
    assert_eq!(
        json_file(&out.join("report.json"))["$type"],
        "trew/compliance-report/v1"
    );
}

#[test]
fn a_failed_out_names_the_given_path_and_the_absolute_path_trew_wrote_to() {
    let dir = fixture_repository();
    let output = trew(
        dir.path(),
        &[
            "report",
            "--results",
            "results.json",
            "--json",
            "--out",
            "nowhere/compliance.json",
        ],
    );
    assert_exit(&output, 1);
    let failure = json_of(&output);
    assert_eq!(failure["code"], "trew::reports::out_failed", "{failure}");
    let target = dir
        .path()
        .canonicalize()
        .unwrap()
        .join("nowhere/compliance.json");
    assert_eq!(
        failure["fields"],
        serde_json::json!({
            "file": "nowhere/compliance.json",
            "target": target.display().to_string(),
        })
    );
}

#[test]
fn a_run_outside_git_writes_a_report_whose_commit_is_null() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("standards.toml"),
        format!("{HEAD}{}", rule("readme")),
    )
    .unwrap();
    assert_exit(&trew(dir.path(), &["report", "--out", "report.json"]), 0);
    let report = json_file(&dir.path().join("report.json"));
    assert_eq!(report["repository"]["name"], "acme/widgets");
    assert!(report["repository"]["commit"].is_null(), "{report:#}");
    assert!(report["repository"]["committed"].is_null(), "{report:#}");
}

#[test]
fn a_run_inside_git_writes_a_report_with_its_commit() {
    let dir = standards(&rule("readme"));
    assert_exit(&trew(dir.path(), &["report", "--out", "report.json"]), 0);
    let report = json_file(&dir.path().join("report.json"));
    assert!(report["repository"]["commit"].is_string(), "{report:#}");
    assert!(report["repository"]["committed"].is_string(), "{report:#}");
}

/// A stand-in git, first on the `PATH`, that fails `git status` and runs
/// the real git for everything else, so trew can read the commit but not
/// whether the tree differs from it.
#[test]
fn a_run_whose_git_status_fails_writes_a_report_whose_commit_is_null() {
    let dir = standards(&rule("readme"));
    let bin = tempfile::tempdir().unwrap();
    let stand_in = bin.path().join("git");
    std::fs::write(
        &stand_in,
        "#!/bin/sh\nfor arg; do [ \"$arg\" = status ] && exit 128; done\nexec /usr/bin/git \"$@\"\n",
    )
    .unwrap();
    std::fs::set_permissions(&stand_in, std::fs::Permissions::from_mode(0o755)).unwrap();
    let output = command(dir.path(), &["report", "--out", "report.json"])
        .env("PATH", format!("{}:/usr/bin:/bin", bin.path().display()))
        .output()
        .unwrap();
    assert_exit(&output, 0);
    let report = json_file(&dir.path().join("report.json"));
    assert!(report["repository"]["commit"].is_null(), "{report:#}");
    assert!(report["repository"]["committed"].is_null(), "{report:#}");
    assert_eq!(report["repository"]["uncommitted"], false, "{report:#}");
}

#[test]
fn the_report_of_the_fixture_repository_matches_its_golden_file() {
    let dir = fixture_repository();
    let output = trew(
        dir.path(),
        &[
            "report",
            "--results",
            "results.json",
            "--out",
            "report.json",
        ],
    );
    assert_exit(&output, 0);
    let report = normalized(json_file(&dir.path().join("report.json")));
    golden(
        "tests/golden/report.json",
        &format!("{}\n", serde_json::to_string_pretty(&report).unwrap()),
    );
}

#[test]
fn trew_stops_quietly_with_0_when_its_standard_output_closes_and_its_twin_that_is_read_prints_every_row()
 {
    let rules: String = (0..2_000).map(|id| rule(&format!("rule-{id}"))).collect();
    let dir = standards(&rules);
    let mut child = command(dir.path(), &["report", "--all"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Closing the only reader before trew writes its more than 64 KiB of
    // rows makes every write after the pipe fills fail with a broken pipe.
    drop(child.stdout.take());
    let output = child.wait_with_output().unwrap();
    assert_exit(&output, 0);
    assert!(
        output.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let read = trew(dir.path(), &["report", "--all"]);
    assert_exit(&read, 0);
    assert!(read.stdout.len() > 64 * 1024, "{}", read.stdout.len());
}

#[test]
fn results_supplies_the_rows_of_a_group() {
    let dir = repository(&[
        (
            "standards.toml",
            &format!("{HEAD}[[group]]\nname = \"scan\"\n"),
        ),
        (
            "results.json",
            &results(
                r#"{"id": "scan/secrets", "text": "No secret is committed.", "result": "fail", "output": "a key in .env"}"#,
            ),
        ),
    ]);
    let output = trew(dir.path(), &["report", "--results", "results.json"]);
    assert_exit(&output, 0);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("scan/secrets"), "{stdout}");
    assert!(stdout.contains("a key in .env"), "{stdout}");
}
