use std::time::Duration;

use jiff::civil::date;

use super::{CommandCheck, output_tail};
use crate::{Check, CheckContext, CheckKind, Outcome, Rule};

/// Runs `check` in a new empty directory with `timeout` as the default.
fn run(check: &Check, timeout: Duration) -> Outcome {
    let dir = tempfile::tempdir().unwrap();
    let mut context = CheckContext::new(dir.path(), date(2026, 12, 3));
    context.default_timeout = timeout;
    let rule = Rule::new("local", "x", "x").check(check.clone());
    CommandCheck.run(check, &rule, &context).unwrap()
}

#[test]
fn a_command_that_exits_with_0_passes() {
    assert_eq!(
        run(&Check::command("true"), Duration::from_secs(30)),
        Outcome::Pass
    );
}

#[test]
fn a_command_that_exits_otherwise_fails_with_its_last_20_lines() {
    let outcome = run(
        &Check::command("seq 1 30; echo oops >&2; exit 3"),
        Duration::from_secs(30),
    );
    let Outcome::Fail { output } = outcome else {
        panic!("{outcome:?}");
    };
    let lines: Vec<&str> = output.lines().collect();
    assert_eq!(lines.first(), Some(&"the command exited with 3"));
    assert_eq!(lines.len(), 21, "{output}");
    assert_eq!(lines.get(1), Some(&"12"));
    assert_eq!(lines.last(), Some(&"oops"));
}

#[test]
fn a_command_that_outlives_its_timeout_does_not_run_and_its_twin_in_time_passes() {
    let slow = Check::command("sleep 30").param("timeout_s", 1);
    let outcome = run(&slow, Duration::from_secs(600));
    let Outcome::NotRun { code, .. } = outcome else {
        panic!("{outcome:?}");
    };
    assert_eq!(code.as_str(), "trew::checks::timeout");
    let quick = Check::command("sleep 0").param("timeout_s", 5);
    assert_eq!(run(&quick, Duration::from_secs(600)), Outcome::Pass);
}

#[test]
fn a_command_over_the_output_limit_does_not_run_and_its_twin_under_it_passes() {
    let loud = Check::command("head -c 2000000 /dev/zero");
    let outcome = run(&loud, Duration::from_secs(30));
    let Outcome::NotRun { code, .. } = outcome else {
        panic!("{outcome:?}");
    };
    assert_eq!(code.as_str(), "trew::checks::output_limit");
    let quiet = Check::command("head -c 1000 /dev/zero");
    assert_eq!(run(&quiet, Duration::from_secs(30)), Outcome::Pass);
}

#[test]
fn a_command_runs_from_the_repository_root() {
    let dir = tempfile::tempdir().unwrap();
    #[expect(
        clippy::disallowed_methods,
        reason = "the test writes its fixture file"
    )]
    std::fs::write(dir.path().join("README.md"), "hi").unwrap();
    let check = Check::command("test -f README.md");
    let rule = Rule::new("local", "x", "x").check(check.clone());
    let context = CheckContext::new(dir.path(), date(2026, 12, 3));
    assert_eq!(
        CommandCheck.run(&check, &rule, &context).unwrap(),
        Outcome::Pass
    );
}

#[test]
fn validate_refuses_an_unknown_key_and_a_bad_timeout_and_admits_a_good_check() {
    let unknown = Check::command("true").param("shell", "bash");
    assert!(CommandCheck.validate(&unknown.params).is_err());
    let zero = Check::command("true").param("timeout_s", 0);
    assert!(CommandCheck.validate(&zero.params).is_err());
    let missing = Check::new("command");
    assert!(CommandCheck.validate(&missing.params).is_err());
    let good = Check::command("true").param("timeout_s", 5);
    assert!(CommandCheck.validate(&good.params).is_ok());
}

#[test]
fn the_tail_keeps_the_last_lines() {
    assert_eq!(output_tail("a\nb\nc\n", 2), "b\nc");
    assert_eq!(output_tail("a\n", 5), "a");
    assert_eq!(output_tail("", 5), "");
}

#[test]
fn a_program_that_sh_cannot_find_does_not_run_and_its_twin_that_exists_runs() {
    let outcome = run(&Check::command("/no/such/program"), Duration::from_secs(30));
    let Outcome::NotRun { code, .. } = outcome else {
        panic!("{outcome:?}");
    };
    assert_eq!(code.as_str(), "trew::checks::not_started");
    assert_eq!(
        run(&Check::command("/bin/sh -c true"), Duration::from_secs(30)),
        Outcome::Pass
    );
}
