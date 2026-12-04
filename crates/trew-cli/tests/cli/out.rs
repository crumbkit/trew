//! `trew check --out`: the report it writes, the writer `--format` picks,
//! and what a run that a signal ends leaves: the earlier file, and no check
//! still running.

#![expect(
    clippy::disallowed_types,
    reason = "the signal tests hold the trew they start, to signal it and wait for it"
)]

use std::os::unix::process::ExitStatusExt as _;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::support::{
    HEAD, assert_exit, command, fixture_repository, golden, json_file, normalized, rule, standards,
    trew,
};

/// Fails with every place where `document` breaks `schema`.
fn assert_valid(schema: &Value, document: &Value) {
    let validator = jsonschema::validator_for(schema).unwrap();
    let problems: Vec<String> = validator
        .iter_errors(document)
        .map(|error| format!("{error} at {}", error.instance_path()))
        .collect();
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn the_report_matches_boards_rules_report_v3_schema_but_for_the_program_name() {
    let body = format!(
        "{}{}{}",
        rule("builds", "\"true\""),
        rule("lints", "\"false\""),
        rule("docs", "\"review\"")
    );
    let dir = standards(&body);
    assert_exit(&trew(dir.path(), &["check", "--out", "report.json"]), 1);
    let report = json_file(&dir.path().join("report.json"));
    let mut schema = json_file(std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/rules-report-v3.schema.json"
    )));
    // Board's schema asks for a bare version number; trew writes
    // `trew <version>`, which compliance-site shows as it is.
    schema["$defs"]["BoardRead"]["properties"]["version"]["pattern"] =
        Value::from("^trew [0-9]+(\\.[0-9]+)*$");
    assert_valid(&schema, &report);
    assert_eq!(report["repository"]["name"], "acme/widgets");
    assert!(report["repository"]["commit"].is_string());
    assert_eq!(report["board"]["rules_from"], "acme/standards");
}

#[test]
fn format_picks_another_writer() {
    let dir = standards(&rule("builds", "\"true\""));
    let output = trew(
        dir.path(),
        &["check", "--out", "rows.json", "--format", "trew/rows/v1"],
    );
    assert_exit(&output, 0);
    let rows = json_file(&dir.path().join("rows.json"));
    assert_eq!(rows[0]["rule"], "local/builds");
    assert_eq!(rows[0]["state"], "current");
}

/// The script of a check that records its process group, which is the
/// shell's own process id, then says it started and waits.
const WAITS: &str = "\"echo $$ > group; touch started; sleep 30\"";

/// Starts `trew check` with `args` in `dir`, whose one rule runs `WAITS`,
/// and returns trew once the check has started, with the check's process
/// group.
fn started(dir: &Path, args: &[&str]) -> (Child, String) {
    let child = command(dir, args).spawn().unwrap();
    let started = dir.join("started");
    let deadline = Instant::now() + Duration::from_secs(30);
    while !started.exists() {
        assert!(Instant::now() < deadline, "the check never started");
        std::thread::sleep(Duration::from_millis(20));
    }
    let group = std::fs::read_to_string(dir.join("group"))
        .unwrap()
        .trim()
        .to_owned();
    (child, group)
}

/// Sends `signal`, such as `TERM`, to the process `pid`.
fn signal(pid: u32, signal: &str) {
    let status = Command::new("kill")
        .arg(format!("-{signal}"))
        .arg(pid.to_string())
        .status()
        .unwrap();
    assert!(status.success(), "kill -{signal} {pid} failed");
}

/// Fails unless the process group `group` is gone within ten seconds.
fn assert_group_gone(group: &str) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let alive = Command::new("kill")
            .args(["-0", "--", &format!("-{group}")])
            .stderr(Stdio::null())
            .status()
            .unwrap()
            .success();
        if !alive {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "the check's process group {group} outlived trew"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn a_run_ended_by_sigterm_before_the_rename_leaves_the_earlier_report_and_no_check_running() {
    let dir = standards(&rule("waits", WAITS));
    let report = dir.path().join("report.json");
    std::fs::write(&report, "the earlier report\n").unwrap();
    let (mut child, group) = started(dir.path(), &["check", "--out", "report.json"]);
    signal(child.id(), "TERM");
    let status = child.wait().unwrap();
    assert_eq!(status.signal(), Some(15), "{status:?}");
    assert_group_gone(&group);
    assert_eq!(
        std::fs::read_to_string(&report).unwrap(),
        "the earlier report\n"
    );
    let leftovers: Vec<String> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".tmp"))
        .collect();
    assert!(leftovers.is_empty(), "{leftovers:?}");
}

#[test]
fn ctrl_c_ends_trew_as_sigint_does_and_stops_the_running_check() {
    let dir = standards(&rule("waits", WAITS));
    let (mut child, group) = started(dir.path(), &["check"]);
    signal(child.id(), "INT");
    let status = child.wait().unwrap();
    assert_eq!(status.signal(), Some(2), "{status:?}");
    assert_group_gone(&group);
}

#[test]
fn sighup_stops_the_running_check() {
    let dir = standards(&rule("waits", WAITS));
    let (mut child, group) = started(dir.path(), &["check"]);
    signal(child.id(), "HUP");
    let status = child.wait().unwrap();
    assert_eq!(status.signal(), Some(1), "{status:?}");
    assert_group_gone(&group);
}

#[test]
fn a_run_outside_git_writes_a_report_whose_commit_is_null() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("standards.toml"),
        format!("{HEAD}{}", rule("builds", "\"true\"")),
    )
    .unwrap();
    assert_exit(&trew(dir.path(), &["check", "--out", "report.json"]), 0);
    let report = json_file(&dir.path().join("report.json"));
    assert_eq!(report["repository"]["name"], "acme/widgets");
    assert!(report["repository"]["commit"].is_null(), "{report:#}");
    assert!(report["repository"]["committed"].is_null(), "{report:#}");
}

#[test]
fn a_run_inside_git_writes_a_report_with_its_commit() {
    let dir = standards(&rule("builds", "\"true\""));
    assert_exit(&trew(dir.path(), &["check", "--out", "report.json"]), 0);
    let report = json_file(&dir.path().join("report.json"));
    assert!(report["repository"]["commit"].is_string(), "{report:#}");
    assert!(report["repository"]["committed"].is_string(), "{report:#}");
}

#[test]
fn a_finished_run_replaces_the_earlier_report() {
    let dir = standards(&rule("builds", "\"true\""));
    let report = dir.path().join("report.json");
    std::fs::write(&report, "the earlier report\n").unwrap();
    assert_exit(&trew(dir.path(), &["check", "--out", "report.json"]), 0);
    assert_eq!(json_file(&report)["$type"], "rules/report/v3");
}

#[test]
fn the_report_of_the_fixture_repository_matches_its_golden_file() {
    let dir = fixture_repository();
    let output = trew(dir.path(), &["check", "--out", "report.json"]);
    assert_exit(&output, 1);
    let report = normalized(json_file(&dir.path().join("report.json")));
    golden(
        "tests/golden/report.json",
        &format!("{}\n", serde_json::to_string_pretty(&report).unwrap()),
    );
}
