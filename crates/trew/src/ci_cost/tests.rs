use super::{CI_JOBS_MAX_BYTES, CheckCost, CiCost, CostOptions, ci_cost};

/// One job record: `name` on commit `sha` of `branch`, in run `run`,
/// attempt `attempt`, started at minute `start` of the day and run for
/// `minutes`, with `conclusion`.
fn job(
    name: &str,
    branch: &str,
    sha: &str,
    (run, attempt): (u64, u32),
    start: u32,
    minutes: u32,
    conclusion: &str,
) -> String {
    let at = |minute: u32| format!("2026-12-01T{:02}:{:02}:00Z", minute / 60, minute % 60);
    format!(
        r#"{{"name": "{name}", "head_sha": "{sha}", "head_branch": "{branch}", "run_id": {run}, "run_attempt": {attempt}, "conclusion": "{conclusion}", "started_at": "{}", "completed_at": "{}"}}"#,
        at(start),
        at(start + minutes)
    )
}

/// Counts `lines` with `main` as the main branch, leaving out `exclude`.
fn counted(lines: &[String], main: &str, exclude: &[&str]) -> CiCost {
    let text = lines.join("\n");
    let options = CostOptions::new(main, exclude.iter().map(|&s| s.to_owned()).collect());
    ci_cost(text.as_bytes(), &options).unwrap()
}

/// Returns the entry of `check`.
fn of<'a>(cost: &'a CiCost, check: &str) -> &'a CheckCost {
    cost.checks
        .iter()
        .find(|entry| entry.check == check)
        .unwrap_or_else(|| panic!("no check {check} in {cost:#?}"))
}

/// Returns (commits, failed, sole catches, flaky) of `check`.
fn counts(cost: &CiCost, check: &str) -> (usize, usize, usize, usize) {
    let entry = of(cost, check);
    (entry.commits, entry.failed, entry.sole_catches, entry.flaky)
}

#[test]
fn a_check_that_alone_fails_and_a_later_commit_passes_is_a_sole_catch() {
    let cost = counted(
        &[
            job("lint", "feature", "a1", (1, 1), 0, 6, "failure"),
            job("test", "feature", "a1", (1, 1), 0, 30, "success"),
            job("lint", "feature", "b2", (2, 1), 60, 6, "success"),
            job("test", "feature", "b2", (2, 1), 60, 30, "success"),
        ],
        "main",
        &[],
    );
    assert_eq!(counts(&cost, "lint"), (2, 1, 1, 0));
    assert_eq!(counts(&cost, "test"), (2, 0, 0, 0));
    let lint = of(&cost, "lint");
    assert_eq!(lint.runner_seconds, 12 * 60);
    assert!((lint.runner_hours() - 0.2).abs() < f64::EPSILON);
    assert!((lint.per_100_hours().unwrap() - 500.0).abs() < f64::EPSILON);
}

#[test]
fn two_checks_failing_on_one_commit_catch_nothing() {
    let cost = counted(
        &[
            job("lint", "feature", "a1", (1, 1), 0, 6, "failure"),
            job("test", "feature", "a1", (1, 1), 0, 30, "timed_out"),
            job("lint", "feature", "b2", (2, 1), 60, 6, "success"),
            job("test", "feature", "b2", (2, 1), 60, 30, "success"),
        ],
        "main",
        &[],
    );
    assert_eq!(counts(&cost, "lint"), (2, 1, 0, 0));
    assert_eq!(counts(&cost, "test"), (2, 1, 0, 0));
}

#[test]
fn a_failure_that_no_later_commit_passes_is_no_catch() {
    let cost = counted(
        &[
            job("lint", "feature", "a1", (1, 1), 0, 6, "failure"),
            job("lint", "other", "b2", (2, 1), 60, 6, "success"),
        ],
        "main",
        &[],
    );
    assert_eq!(counts(&cost, "lint"), (2, 1, 0, 0));
}

#[test]
fn a_rerun_that_passes_the_same_commit_is_flaky_and_never_a_catch() {
    let cost = counted(
        &[
            job("test", "feature", "a1", (1, 1), 0, 30, "failure"),
            job("lint", "feature", "a1", (1, 1), 0, 6, "success"),
            job("test", "feature", "a1", (1, 2), 40, 30, "success"),
            job("test", "feature", "b2", (2, 1), 90, 30, "success"),
            job("lint", "feature", "b2", (2, 1), 90, 6, "success"),
        ],
        "main",
        &[],
    );
    assert_eq!(counts(&cost, "test"), (2, 1, 0, 1));
}

#[test]
fn a_flaky_check_beside_a_real_failure_leaves_it_the_only_failing_check() {
    let cost = counted(
        &[
            job("test", "feature", "a1", (1, 1), 0, 30, "failure"),
            job("lint", "feature", "a1", (1, 1), 0, 6, "failure"),
            job("test", "feature", "a1", (1, 2), 40, 30, "success"),
            job("lint", "feature", "b2", (2, 1), 90, 6, "success"),
        ],
        "main",
        &[],
    );
    assert_eq!(counts(&cost, "lint"), (2, 1, 1, 0));
    assert_eq!(counts(&cost, "test"), (1, 1, 0, 1));
}

#[test]
fn a_failure_on_main_is_no_catch_and_counts_as_a_main_run() {
    let cost = counted(
        &[
            job("lint", "main", "m1", (1, 1), 0, 6, "failure"),
            job("lint", "main", "m2", (2, 1), 60, 6, "success"),
            job("lint", "main", "m2", (3, 1), 70, 6, "success"),
        ],
        "main",
        &[],
    );
    assert_eq!(counts(&cost, "lint"), (0, 0, 0, 0));
    let lint = of(&cost, "lint");
    assert_eq!(lint.main_runs, 2);
    assert_eq!(lint.runner_seconds, 18 * 60);
}

#[test]
fn another_main_branch_is_read_as_main() {
    let lines = [
        job("lint", "trunk", "t1", (1, 1), 0, 6, "failure"),
        job("lint", "trunk", "t2", (2, 1), 60, 6, "success"),
    ];
    let as_main = counted(&lines, "trunk", &[]);
    assert_eq!(counts(&as_main, "lint"), (0, 0, 0, 0));
    assert_eq!(of(&as_main, "lint").main_runs, 2);
    let as_branch = counted(&lines, "main", &[]);
    assert_eq!(counts(&as_branch, "lint"), (2, 1, 1, 0));
}

#[test]
fn numbered_parts_are_one_check_and_other_brackets_stay_separate() {
    let cost = counted(
        &[
            job("test (1/3)", "feature", "a1", (1, 1), 0, 10, "success"),
            job("test (2/3)", "feature", "a1", (1, 1), 0, 20, "failure"),
            job("test (3/3)", "feature", "a1", (1, 1), 0, 30, "success"),
            job("test (linux)", "feature", "a1", (1, 1), 0, 5, "success"),
            job("test (2/3)", "feature", "b2", (2, 1), 60, 20, "success"),
            job("test (linux)", "feature", "b2", (2, 1), 60, 5, "success"),
        ],
        "main",
        &[],
    );
    assert_eq!(counts(&cost, "test"), (2, 1, 1, 0));
    assert_eq!(of(&cost, "test").runner_seconds, 80 * 60);
    assert_eq!(counts(&cost, "test (linux)"), (2, 0, 0, 0));
    assert_eq!(cost.checks.len(), 2);
}

#[test]
fn an_excluded_gate_job_is_left_out_so_the_check_it_repeats_can_catch() {
    let lines = [
        job("lint", "feature", "a1", (1, 1), 0, 6, "failure"),
        job("gate", "feature", "a1", (1, 1), 7, 1, "failure"),
        job("lint", "feature", "b2", (2, 1), 60, 6, "success"),
        job("gate", "feature", "b2", (2, 1), 67, 1, "success"),
    ];
    assert_eq!(counts(&counted(&lines, "main", &[]), "lint"), (2, 1, 0, 0));
    let excluded = counted(&lines, "main", &["gate"]);
    assert_eq!(counts(&excluded, "lint"), (2, 1, 1, 0));
    assert!(excluded.checks.iter().all(|entry| entry.check != "gate"));
}

#[test]
fn a_cancelled_or_skipped_job_is_neither_pass_nor_failure_but_its_time_counts() {
    let cost = counted(
        &[
            job("lint", "feature", "a1", (1, 1), 0, 6, "cancelled"),
            job("lint", "feature", "b2", (2, 1), 60, 0, "skipped"),
            job("test", "feature", "a1", (1, 1), 0, 30, "failure"),
            job("test", "feature", "b2", (2, 1), 60, 30, "success"),
        ],
        "main",
        &[],
    );
    assert_eq!(counts(&cost, "lint"), (0, 0, 0, 0));
    assert_eq!(of(&cost, "lint").runner_seconds, 6 * 60);
    assert_eq!(counts(&cost, "test"), (2, 1, 1, 0));
}

#[test]
fn a_running_job_is_skipped_and_counted() {
    let running = r#"{"name": "lint", "head_sha": "a1", "head_branch": "feature", "run_id": 1, "run_attempt": 1, "conclusion": null, "started_at": "2026-12-01T00:00:00Z", "completed_at": null}"#;
    let cost = counted(
        &[
            running.to_owned(),
            job("test", "feature", "a1", (1, 1), 0, 30, "success"),
        ],
        "main",
        &[],
    );
    assert_eq!(cost.running, 1);
    assert!(cost.checks.iter().all(|entry| entry.check != "lint"));
}

#[test]
fn checks_are_ordered_by_catches_per_100_hours_then_by_cost() {
    let cost = counted(
        &[
            job("cheap", "feature", "a1", (1, 1), 0, 6, "failure"),
            job("costly", "feature", "a1", (1, 1), 0, 120, "success"),
            job("middle", "feature", "a1", (1, 1), 0, 60, "success"),
            job("cheap", "feature", "b2", (2, 1), 200, 6, "success"),
            job("costly", "feature", "b2", (2, 1), 200, 120, "success"),
            job("middle", "feature", "b2", (2, 1), 200, 60, "success"),
            job("none", "feature", "b2", (2, 1), 200, 0, "success"),
        ],
        "main",
        &[],
    );
    let order: Vec<&str> = cost
        .checks
        .iter()
        .map(|entry| entry.check.as_str())
        .collect();
    assert_eq!(order, ["costly", "middle", "cheap", "none"]);
    assert_eq!(of(&cost, "none").per_100_hours(), None);
}

#[test]
fn commits_are_ordered_by_their_first_job_not_by_the_file() {
    let cost = counted(
        &[
            job("lint", "feature", "b2", (2, 1), 60, 6, "failure"),
            job("lint", "feature", "a1", (1, 1), 0, 6, "success"),
        ],
        "main",
        &[],
    );
    assert_eq!(counts(&cost, "lint"), (2, 1, 0, 0));
}

#[test]
fn a_line_that_is_not_a_job_record_is_refused_with_its_number() {
    let text = format!(
        "{}\n\n{{\"name\": \"lint\"}}\n",
        job("lint", "feature", "a1", (1, 1), 0, 6, "success")
    );
    let error = ci_cost(text.as_bytes(), &CostOptions::new("main", Vec::new())).unwrap_err();
    assert_eq!(error.code.as_str(), "trew::ci::invalid");
    assert_eq!(error.line, Some(3));
}

#[test]
fn records_past_the_limit_are_refused() {
    let limit = usize::try_from(CI_JOBS_MAX_BYTES).unwrap();
    let text = " ".repeat(limit + 1);
    let error = ci_cost(text.as_bytes(), &CostOptions::new("main", Vec::new())).unwrap_err();
    assert_eq!(error.code.as_str(), "trew::ci::too_large");
}

#[test]
fn a_part_that_passes_after_another_part_fails_leaves_the_check_failing() {
    let cost = counted(
        &[
            job("test (1/2)", "feature", "a1", (1, 1), 0, 30, "failure"),
            job("test (2/2)", "feature", "a1", (1, 1), 1, 30, "success"),
            job("test (1/2)", "feature", "b2", (2, 1), 60, 30, "failure"),
            job("test (2/2)", "feature", "b2", (2, 1), 61, 30, "success"),
            job("test (1/2)", "feature", "c3", (3, 1), 120, 30, "success"),
            job("test (2/2)", "feature", "c3", (3, 1), 121, 30, "success"),
        ],
        "main",
        &[],
    );
    // a1 and b2 each fail because one part fails, and c3, where every
    // part passes, passes the check after both.
    assert_eq!(counts(&cost, "test"), (3, 2, 2, 0));
}

#[test]
fn a_pass_in_another_run_of_the_commit_is_no_rerun_and_no_catch() {
    let cost = counted(
        &[
            job("lint", "feature", "a1", (1, 1), 0, 6, "failure"),
            job("lint", "feature", "a1", (2, 1), 10, 6, "success"),
            job("lint", "feature", "b2", (3, 1), 60, 6, "success"),
        ],
        "main",
        &[],
    );
    assert_eq!(counts(&cost, "lint"), (2, 1, 0, 0));
}

#[test]
fn a_failure_in_a_later_attempt_after_a_pass_is_no_catch() {
    let cost = counted(
        &[
            job("lint", "feature", "a1", (1, 1), 0, 6, "success"),
            job("lint", "feature", "a1", (1, 2), 10, 6, "failure"),
            job("lint", "feature", "b2", (2, 1), 60, 6, "success"),
        ],
        "main",
        &[],
    );
    assert_eq!(counts(&cost, "lint"), (2, 1, 0, 0));
}

#[test]
fn a_later_commit_where_one_part_still_fails_does_not_pass_the_check() {
    let cost = counted(
        &[
            job("test (1/2)", "feature", "a1", (1, 1), 0, 30, "failure"),
            job("test (2/2)", "feature", "a1", (1, 1), 1, 30, "success"),
            job("test (1/2)", "feature", "b2", (2, 1), 60, 30, "success"),
            job("test (2/2)", "feature", "b2", (2, 1), 61, 30, "failure"),
        ],
        "main",
        &[],
    );
    assert_eq!(counts(&cost, "test"), (2, 2, 0, 0));
}
