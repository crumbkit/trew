//! `trew report --gate`, which exits with 1 when a rule is failing or not
//! readable, and the `gate` input of the reusable compliance.yml, which
//! runs it on a pull request. Each failing run has a passing twin.

use std::path::Path;
use std::process::{Command, Output};

use crate::ci_results::{run_text, step_lines, workflow};
use crate::support::{HEAD, assert_exit, json_file, json_of, repository, results, rule, trew};

/// Returns a repository with the rule `local/lints`, whose result
/// `results.json` gives as `result`.
fn lints(result: &str) -> tempfile::TempDir {
    repository(&[
        ("standards.toml", &format!("{HEAD}{}", rule("lints"))),
        (
            "results.json",
            &results(&format!(
                "{{\"id\": \"local/lints\", \"result\": \"{result}\"}}"
            )),
        ),
    ])
}

/// Runs `trew report` with the results file and `extra` in `dir`.
fn report(dir: &Path, extra: &[&str]) -> Output {
    let mut words = vec!["report", "--results", "results.json"];
    words.extend_from_slice(extra);
    trew(dir, &words)
}

/// Returns what the run said on standard error.
fn said(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn gate_exits_with_1_for_a_failing_or_not_readable_rule_and_without_it_the_exit_is_0() {
    for (result, word) in [("fail", "failing"), ("not_run", "not_readable")] {
        let dir = lints(result);
        let gated = report(dir.path(), &["--gate"]);
        assert_exit(&gated, 1);
        assert_eq!(
            said(&gated),
            "note: 1 of the rules reports a problem, so the command exits with 1.\n"
        );
        let twin = report(dir.path(), &[]);
        assert_exit(&twin, 0);
        assert_eq!(said(&twin), "");
        let summary = format!("1 rule: 1 {}\n", word.replace('_', " "));
        assert!(
            String::from_utf8_lossy(&twin.stdout).starts_with(&summary),
            "{summary}"
        );
        assert_eq!(gated.stdout, twin.stdout);
        assert_exit(&report(dir.path(), &["--gate", "--json"]), 1);
        assert_exit(&report(dir.path(), &["--json"]), 0);
    }
}

#[test]
fn gate_exits_with_0_for_a_current_rule_and_for_a_stale_one() {
    let current = report(lints("pass").path(), &["--gate"]);
    assert_exit(&current, 0);
    assert_eq!(
        said(&current),
        "0 of 1 rules; `trew report --results results.json --gate --all` prints every one\n"
    );
    let dir = repository(&[("standards.toml", &format!("{HEAD}{}", rule("lints")))]);
    let stale = trew(dir.path(), &["report", "--gate"]);
    assert_exit(&stale, 0);
    assert_eq!(said(&stale), "");
    assert!(String::from_utf8_lossy(&stale.stdout).starts_with("1 rule: 1 stale\n"));
    let json = json_of(&trew(dir.path(), &["report", "--gate", "--json"]));
    assert_eq!(json["data"][0]["state"], "stale");
}

#[test]
fn gate_with_out_writes_the_report_before_it_exits_with_1() {
    let dir = lints("fail");
    assert_exit(&report(dir.path(), &["--gate", "--out", "report.json"]), 1);
    assert_eq!(
        json_file(&dir.path().join("report.json"))["rules"][0]["result"],
        "over"
    );
}

/// Runs the `report` step of compliance.yml in `dir` as the runner does,
/// with the built `trew` as the downloaded one, `GATE` set to `gate` and
/// the results file of `dir` as the caller's artifact.
fn workflow_report(dir: &Path, gate: &str) -> Output {
    let temp = tempfile::tempdir().unwrap();
    std::fs::create_dir(temp.path().join("trew")).unwrap();
    std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_trew"), temp.path().join("trew/trew")).unwrap();
    std::fs::create_dir_all(temp.path().join("results/any")).unwrap();
    std::fs::copy(
        dir.join("results.json"),
        temp.path().join("results/any/results.json"),
    )
    .unwrap();
    let text = workflow("compliance.yml");
    let script = run_text(&step_lines(&text, "compliance", "report"));
    Command::new("/bin/bash")
        .args(["-e", "-c", &script])
        .current_dir(dir)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", dir)
        .env("RUNNER_TEMP", temp.path())
        .env("GATE", gate)
        .output()
        .unwrap()
}

#[test]
fn the_compliance_workflow_gates_and_writes_no_report_only_when_its_gate_input_is_true() {
    for (result, gate, exit) in [
        ("fail", "true", 1),
        ("pass", "true", 0),
        ("fail", "false", 0),
        ("pass", "false", 0),
    ] {
        let dir = lints(result);
        assert_exit(&workflow_report(dir.path(), gate), exit);
        assert_eq!(
            dir.path().join("compliance.json").exists(),
            gate == "false",
            "{result} with gate {gate}"
        );
    }
}

#[test]
fn the_compliance_workflow_passes_its_gate_input_to_the_report_step_and_uploads_only_without_it() {
    let text = workflow("compliance.yml");
    let step = step_lines(&text, "compliance", "report");
    assert!(
        step.iter()
            .any(|line| line.trim() == "GATE: ${{ inputs.gate }}"),
        "{step:#?}"
    );
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let upload = lines
        .iter()
        .position(|line| line.contains("uses: actions/upload-artifact@"))
        .unwrap();
    assert_eq!(lines[upload - 1], "- if: ${{ !inputs.gate }}");
}
