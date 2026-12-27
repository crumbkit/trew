use super::{CiMinutes, CommitMinutes, MEDIAN_COMMITS, MinutesOptions, ci_minutes};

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

/// Counts `lines` with `main` as the main branch and `checks` as the
/// test checks.
fn counted(lines: &[String], main: &str, checks: &[&str]) -> CiMinutes {
    let text = lines.join("\n");
    let options = MinutesOptions::new(main, checks.iter().map(|&s| s.to_owned()).collect());
    ci_minutes(text.as_bytes(), &options).unwrap()
}

/// Returns the entry of commit `sha`.
fn of<'a>(minutes: &'a CiMinutes, sha: &str) -> &'a CommitMinutes {
    minutes
        .commits
        .iter()
        .find(|entry| entry.commit == sha)
        .unwrap_or_else(|| panic!("no commit {sha} in {minutes:#?}"))
}

#[test]
fn a_commit_adds_up_the_first_attempts_of_the_named_checks_and_merges_numbered_parts() {
    let minutes = counted(
        &[
            job("test (1/2)", "feature", "a1", (1, 1), 0, 10, "success"),
            job("test (2/2)", "feature", "a1", (1, 1), 0, 12, "success"),
            job("clippy", "feature", "a1", (1, 1), 0, 5, "success"),
            job("lint", "feature", "a1", (1, 1), 0, 3, "failure"),
        ],
        "main",
        &["test", "clippy"],
    );
    let a1 = of(&minutes, "a1");
    assert_eq!(a1.seconds, 27 * 60);
    assert_eq!(a1.rerun_seconds, 0);
    assert!(a1.counted, "{a1:#?}");
    assert!((a1.minutes() - 27.0).abs() < f64::EPSILON);
    assert_eq!(minutes.median_minutes, Some(27.0));
    assert_eq!(minutes.median_commits, 1);
}

#[test]
fn rerun_minutes_are_kept_apart_and_a_failed_first_attempt_is_not_counted() {
    let minutes = counted(
        &[
            job("test", "feature", "a1", (1, 1), 0, 20, "failure"),
            job("test", "feature", "a1", (1, 2), 30, 18, "success"),
            job("test", "feature", "b2", (2, 1), 60, 15, "success"),
        ],
        "main",
        &["test"],
    );
    let a1 = of(&minutes, "a1");
    assert_eq!((a1.seconds, a1.rerun_seconds), (20 * 60, 18 * 60));
    assert!(!a1.counted, "{a1:#?}");
    assert!((a1.rerun_minutes() - 18.0).abs() < f64::EPSILON);
    assert!(of(&minutes, "b2").counted);
    assert_eq!(minutes.median_minutes, Some(15.0));
    assert_eq!(minutes.median_commits, 1);
}

#[test]
fn a_commit_that_lacks_a_named_check_or_whose_check_still_runs_is_not_counted() {
    let mut lines = vec![
        job("test", "feature", "a1", (1, 1), 0, 20, "success"),
        job("test", "feature", "b2", (2, 1), 60, 20, "success"),
        job("clippy", "feature", "b2", (2, 1), 60, 4, "cancelled"),
        job("test", "feature", "c3", (3, 1), 120, 20, "success"),
    ];
    lines.push(
        r#"{"name": "clippy", "head_sha": "c3", "head_branch": "feature", "run_id": 3, "run_attempt": 1, "conclusion": null, "started_at": "2026-12-01T02:00:00Z", "completed_at": null}"#
            .to_owned(),
    );
    let minutes = counted(&lines, "main", &["test", "clippy"]);
    assert!(!of(&minutes, "a1").counted);
    assert!(!of(&minutes, "b2").counted);
    assert!(!of(&minutes, "c3").counted);
    assert_eq!(minutes.running, 1);
    assert_eq!(minutes.median_minutes, None);
    assert_eq!(minutes.median_commits, 0);
}

#[test]
fn main_branch_commits_and_other_checks_are_left_out() {
    let minutes = counted(
        &[
            job("test", "main", "m1", (1, 1), 0, 50, "success"),
            job("docs", "feature", "d4", (2, 1), 60, 9, "success"),
            job("test", "feature", "a1", (3, 1), 120, 10, "success"),
        ],
        "main",
        &["test"],
    );
    let shas: Vec<&str> = minutes.commits.iter().map(|c| c.commit.as_str()).collect();
    assert_eq!(shas, ["a1"]);
}

#[test]
fn commits_come_newest_first_and_the_median_of_an_odd_count_is_the_middle() {
    let minutes = counted(
        &[
            job("test", "feature", "a1", (1, 1), 0, 10, "success"),
            job("test", "feature", "c3", (3, 1), 120, 40, "success"),
            job("test", "feature", "b2", (2, 1), 60, 30, "success"),
        ],
        "main",
        &["test"],
    );
    let shas: Vec<&str> = minutes.commits.iter().map(|c| c.commit.as_str()).collect();
    assert_eq!(shas, ["c3", "b2", "a1"]);
    assert_eq!(minutes.median_minutes, Some(30.0));
    assert_eq!(minutes.median_commits, 3);
}

#[test]
fn the_median_of_an_even_count_is_the_mean_of_the_middle_two() {
    let minutes = counted(
        &[
            job("test", "feature", "a1", (1, 1), 0, 10, "success"),
            job("test", "feature", "b2", (2, 1), 60, 15, "success"),
            job("test", "feature", "c3", (3, 1), 120, 20, "success"),
            job("test", "other", "d4", (4, 1), 180, 45, "success"),
        ],
        "main",
        &["test"],
    );
    assert_eq!(minutes.median_minutes, Some(17.5));
    assert_eq!(minutes.median_commits, 4);
}

#[test]
fn the_median_takes_only_the_newest_counted_commits() {
    let lines: Vec<String> = (0..25_u32)
        .map(|n| {
            // The ten oldest commits take 100 minutes, the rest 10, so the
            // oldest 20 would give 55 and the newest 20 give 10.
            let length = if n < 10 { 100 } else { 10 };
            job(
                "test",
                "feature",
                &format!("c{n}"),
                (u64::from(n), 1),
                n * 30,
                length,
                "success",
            )
        })
        .collect();
    let minutes = counted(&lines, "main", &["test"]);
    assert_eq!(minutes.commits.len(), 25);
    assert_eq!(minutes.median_commits, MEDIAN_COMMITS);
    assert_eq!(minutes.median_minutes, Some(10.0));
}

#[test]
fn a_line_that_is_not_a_job_record_is_refused_with_its_number() {
    let text = format!(
        "{}\n{{\"name\": \"test\"}}\n",
        job("test", "feature", "a1", (1, 1), 0, 10, "success")
    );
    let options = MinutesOptions::new("main", vec!["test".to_owned()]);
    let error = ci_minutes(text.as_bytes(), &options).unwrap_err();
    assert_eq!(error.code.as_str(), "trew::ci::invalid");
    assert_eq!(error.line, Some(2));
}
