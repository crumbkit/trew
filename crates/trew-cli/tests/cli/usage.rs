//! trew's usage log (KIT-8, KIT-USE-1 and KIT-USE-2 of crumbkit's
//! standard). Each test runs the built binary with a state directory of
//! its own and reads what the run left in `trew/usage.jsonl` there.

use std::path::Path;
use std::process::{Command, Output};

use serde_json::Value;

use crate::support::{assert_exit, fixture_repository};

/// Returns the command that runs `trew` with `args` in `dir`, with a
/// cleared environment whose state directory is `state`, so the run keeps
/// its usage log there and nowhere else.
fn logged(dir: &Path, state: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_trew"));
    command
        .args(args)
        .current_dir(dir)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", dir)
        .env("XDG_STATE_HOME", state);
    command
}

/// Runs `trew` with `args` in `dir`, keeping its usage log under `state`.
fn run_logged(dir: &Path, state: &Path, args: &[&str]) -> Output {
    logged(dir, state, args).output().unwrap()
}

/// Returns the text of the usage log under `state`.
fn log_text(state: &Path) -> String {
    std::fs::read_to_string(state.join("trew").join("usage.jsonl")).unwrap()
}

#[test]
fn one_run_leaves_exactly_one_line_in_trews_usage_log() {
    let repository = fixture_repository();
    let state = tempfile::tempdir().unwrap();
    let output = run_logged(repository.path(), state.path(), &["validate"]);
    assert_exit(&output, 0);
    let text = log_text(state.path());
    let lines: Vec<Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(lines.len(), 1, "one run writes one line: {text}");
    let line = lines.first().unwrap();
    assert_eq!(line["command"], "validate", "{line:#}");
    assert_eq!(line["exit"], 0, "{line:#}");
}

/// The variables that each run of the planted test is given, each holding
/// `PLANTED`. Two fields of a line copy an environment value on purpose,
/// and these plants are values those fields refuse: `program` holds
/// TREW_PROGRAM only when it is a valid program name (1 to 32 lower-case
/// letters, digits, `-` and `_`), so the upper-case `PLANTED` is refused,
/// and `trace` and `parent` hold the trace id and parent span id of a valid
/// TRACEPARENT, so the malformed one here is refused.
const PLANTED_VARIABLES: [(&str, &str); 4] = [
    ("PLANTED_UNRELATED", "PLANTED"),
    ("TRACESTATE", "vendor=PLANTED"),
    ("TREW_PROGRAM", "PLANTED"),
    ("TRACEPARENT", "00-PLANTED-PLANTED-01"),
];

/// The command lines of the planted test: values as positional words, as
/// separate flag values, and as `--flag=PLANTED` for each flag of trew's
/// commands that takes a value.
const PLANTED_RUNS: [&[&str]; 19] = [
    &[
        "report",
        "--results",
        "PLANTED-results.json",
        "--out",
        "PLANTED-out.json",
    ],
    &["report", "--results=PLANTED-results.json"],
    &["report", "--out=PLANTED-out.json"],
    &["schemas", "show", "PLANTED/schema"],
    &["schemas", "list", "--limit=PLANTED"],
    &["commands", "list", "--limit=PLANTED"],
    &["list", "--limit", "PLANTED"],
    &["list", "--limit=PLANTED"],
    &["list", "--fields=PLANTED"],
    &["self", "usage", "--since=PLANTED"],
    &["self", "usage", "--log=PLANTED-log"],
    &["self", "usage", "--exclude-program=PLANTED"],
    &["self", "figures", "list", "--context=PLANTED"],
    &["self", "figures", "list", "--limit=PLANTED"],
    &["self", "runs", "list", "--context=PLANTED"],
    &["self", "runs", "list", "--since=PLANTED"],
    &["self", "runs", "export", "--after=PLANTED"],
    &["self", "runs", "export", "--log=PLANTED-log"],
    &["validate", "PLANTED-word"],
];

#[test]
fn values_planted_in_the_arguments_the_environment_and_the_directory_never_reach_the_log() {
    let repository = fixture_repository();
    let planted = repository.path().join("PLANTED-folder");
    std::fs::create_dir(&planted).unwrap();
    let state = tempfile::tempdir().unwrap();
    for (index, args) in PLANTED_RUNS.iter().enumerate() {
        // The last run starts in the planted folder.
        let dir = if index + 1 == PLANTED_RUNS.len() {
            planted.as_path()
        } else {
            repository.path()
        };
        let mut command = logged(dir, state.path(), args);
        command.envs(PLANTED_VARIABLES);
        command.output().unwrap();
    }
    let text = log_text(state.path());
    assert_eq!(
        text.lines().count(),
        PLANTED_RUNS.len(),
        "each run writes one line: {text}"
    );
    assert!(
        !text.contains("PLANTED"),
        "the log holds a value a run was given: {text}"
    );
}

#[test]
fn each_self_command_that_reads_the_log_exits_with_0() {
    let repository = fixture_repository();
    let state = tempfile::tempdir().unwrap();
    assert_exit(
        &run_logged(repository.path(), state.path(), &["validate"]),
        0,
    );
    for command in [
        &["self", "usage"][..],
        &["self", "runs", "list"],
        &["self", "runs", "export"],
        &["self", "figures", "list"],
    ] {
        let mut args = command.to_vec();
        args.extend(["--json", "--no-input"]);
        let output = run_logged(repository.path(), state.path(), &args);
        assert_exit(&output, 0);
    }
}

#[test]
fn trew_usage_log_off_creates_no_directory() {
    let repository = fixture_repository();
    let scratch = tempfile::tempdir().unwrap();
    let state = scratch.path().join("state");
    let output = logged(repository.path(), &state, &["validate"])
        .env("TREW_USAGE_LOG", "off")
        .output()
        .unwrap();
    assert_exit(&output, 0);
    assert!(
        !state.exists(),
        "TREW_USAGE_LOG=off leaves the state directory alone"
    );
}

#[test]
fn self_usage_help_names_the_log_file_and_trews_own_variable() {
    let repository = fixture_repository();
    let state = tempfile::tempdir().unwrap();
    let output = run_logged(
        repository.path(),
        state.path(),
        &["self", "usage", "--help"],
    );
    assert_exit(&output, 0);
    let help = String::from_utf8(output.stdout).unwrap();
    assert!(help.contains("trew/usage.jsonl"), "{help}");
    assert!(help.contains("TREW_USAGE_LOG=off"), "{help}");
}

#[test]
fn a_run_whose_command_line_trew_refuses_still_leaves_its_line() {
    let repository = fixture_repository();
    let state = tempfile::tempdir().unwrap();
    let output = run_logged(repository.path(), state.path(), &["no-such-command"]);
    assert_exit(&output, 2);
    let text = log_text(state.path());
    let lines: Vec<Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(lines.len(), 1, "the log starts before parsing: {text}");
    assert_eq!(lines.first().unwrap()["exit"], 2, "{text}");
}
