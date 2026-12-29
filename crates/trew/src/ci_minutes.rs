//! [`ci_minutes`], which reads the job records that [`crate::ci_cost`]
//! reads and adds up, for each pull request commit, the runner minutes of
//! its test checks' first attempts.

use std::collections::BTreeMap;
use std::io::BufRead;
use std::path::Path;

use jiff::Timestamp;

use crate::ci_cost::{CiJobsError, JobRecord, check_of, each_record, open_records};

#[cfg(test)]
mod tests;

/// The most counted commits, newest first, that the median covers.
pub const MEDIAN_COMMITS: usize = 20;

/// What [`ci_minutes`] counts: which branch is the main branch, and which
/// checks are the test checks.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct MinutesOptions {
    /// The main branch, such as `main`. Its commits are no pull request's.
    pub main: String,
    /// The checks whose minutes count, such as `test`. A job counts toward
    /// the check its name gives with a numbered part such as ` (1/3)`
    /// taken off.
    pub checks: Vec<String>,
}

impl MinutesOptions {
    /// Returns the options with `main` as the main branch, counting the
    /// checks in `checks`.
    #[must_use]
    pub fn new(main: impl Into<String>, checks: Vec<String>) -> Self {
        Self {
            main: main.into(),
            checks,
        }
    }
}

/// The runner time of one pull request commit's test checks.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CommitMinutes {
    /// The branch the commit ran on.
    pub branch: String,
    /// The commit.
    pub commit: String,
    /// When the first of its first-attempt test jobs started.
    pub started: Option<Timestamp>,
    /// The sum of its first-attempt test jobs' run times, in seconds.
    pub seconds: u64,
    /// The sum of the run times of its test jobs' later attempts, in
    /// seconds.
    pub rerun_seconds: u64,
    /// Whether the first attempt of every named check passed, which is when
    /// the commit counts toward the median.
    pub counted: bool,
}

impl CommitMinutes {
    /// Returns [`CommitMinutes::seconds`] in minutes, rounded to one
    /// decimal.
    #[must_use]
    pub fn minutes(&self) -> f64 {
        in_minutes(self.seconds)
    }

    /// Returns [`CommitMinutes::rerun_seconds`] in minutes, rounded to one
    /// decimal.
    #[must_use]
    pub fn rerun_minutes(&self) -> f64 {
        in_minutes(self.rerun_seconds)
    }
}

/// What [`ci_minutes`] counted.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CiMinutes {
    /// Every pull request commit that ran a named check, newest first.
    pub commits: Vec<CommitMinutes>,
    /// The median minutes of the newest [`MEDIAN_COMMITS`] counted commits,
    /// rounded to one decimal, or `None` when no commit counted.
    pub median_minutes: Option<f64>,
    /// How many commits the median covers.
    pub median_commits: usize,
    /// The jobs of named checks that were still running.
    pub running: usize,
}

/// One pull request commit while [`ci_minutes`] gathers it.
#[derive(Default)]
struct Gathering {
    started: Option<Timestamp>,
    seconds: u64,
    rerun_seconds: u64,
    /// Per named check: whether every first-attempt job of it passed.
    passed: BTreeMap<String, bool>,
}

/// Reads job records from `reader`, as [`crate::ci_cost`] does, and adds
/// up for each pull request commit the run time of the named checks' jobs:
/// first attempts in [`CommitMinutes::seconds`], later attempts in
/// [`CommitMinutes::rerun_seconds`]. A commit counts toward the median
/// when the first attempt of every named check ran on it and passed.
///
/// # Errors
///
/// Returns the errors of [`crate::ci_cost`].
pub fn ci_minutes(
    reader: impl BufRead,
    options: &MinutesOptions,
) -> Result<CiMinutes, CiJobsError> {
    let mut commits: BTreeMap<(String, String), Gathering> = BTreeMap::new();
    let mut running = 0;
    each_record(reader, |record: JobRecord| {
        let check = check_of(&record.name);
        let branch = record.head_branch.unwrap_or_default();
        if branch == options.main || !options.checks.iter().any(|named| named == check) {
            return;
        }
        let check = check.to_owned();
        let commit = commits.entry((branch, record.head_sha)).or_default();
        let first = record.run_attempt <= 1;
        let done = record.conclusion.as_deref().zip(record.completed_at);
        if done.is_none() {
            running += 1;
        }
        if first {
            let passed = matches!(done, Some(("success", _)));
            *commit.passed.entry(check).or_insert(passed) &= passed;
            if let Some(started) = record.started_at {
                commit.started = Some(commit.started.map_or(started, |s| s.min(started)));
            }
        }
        if let (Some((_, completed)), Some(started)) = (done, record.started_at) {
            let run = u64::try_from(completed.as_second() - started.as_second()).unwrap_or(0);
            let total = if first {
                &mut commit.seconds
            } else {
                &mut commit.rerun_seconds
            };
            *total = total.saturating_add(run);
        }
    })?;
    let mut commits: Vec<CommitMinutes> = commits
        .into_iter()
        .map(|((branch, commit), gathered)| CommitMinutes {
            counted: options
                .checks
                .iter()
                .all(|check| gathered.passed.get(check) == Some(&true)),
            branch,
            commit,
            started: gathered.started,
            seconds: gathered.seconds,
            rerun_seconds: gathered.rerun_seconds,
        })
        .collect();
    commits.sort_by(|a, b| {
        b.started
            .cmp(&a.started)
            .then_with(|| a.commit.cmp(&b.commit))
    });
    let mut counted: Vec<u64> = commits
        .iter()
        .filter(|commit| commit.counted)
        .take(MEDIAN_COMMITS)
        .map(|commit| commit.seconds)
        .collect();
    counted.sort_unstable();
    // An even count takes the mean of the two middle commits.
    let middle = counted.len() / 2;
    let upper = counted.get(middle).copied();
    let lower = match counted.len() % 2 {
        1 => upper,
        _ => middle.checked_sub(1).and_then(|i| counted.get(i)).copied(),
    };
    let median_minutes = lower.zip(upper).map(|(a, b)| in_minutes(a.midpoint(b)));
    Ok(CiMinutes {
        median_commits: counted.len(),
        commits,
        median_minutes,
        running,
    })
}

/// Reads the job records in `file`, from `dir`, as [`ci_minutes`] does.
///
/// # Errors
///
/// Returns the errors of [`crate::read_ci_cost`].
pub fn read_ci_minutes(
    dir: &Path,
    file: &Path,
    options: &MinutesOptions,
) -> Result<CiMinutes, CiJobsError> {
    ci_minutes(open_records(dir, file)?, options)
}

/// Returns `seconds` in minutes, rounded to one decimal.
fn in_minutes(seconds: u64) -> f64 {
    let seconds = f64::from(u32::try_from(seconds).unwrap_or(u32::MAX));
    (seconds / 6.0).round() / 10.0
}
