//! [`ci_cost`], which reads an export of GitHub Actions job records, one
//! JSON object per line, and counts for each check what it cost in runner
//! time and how often it was the only failing check and a later commit
//! passed it.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io::{BufRead, BufReader};
use std::path::Path;

use jiff::Timestamp;
use serde::Deserialize;

use crate::Code;

mod count;
#[cfg(test)]
mod tests;

/// The most bytes of job records that [`ci_cost`] reads: 64 MiB.
pub const CI_JOBS_MAX_BYTES: u64 = 64 * 1024 * 1024;

/// What [`ci_cost`] counts: which branch is the main branch, and which
/// checks it leaves out.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CostOptions {
    /// The main branch, such as `main`. Its commits are no pull request's.
    pub main: String,
    /// The checks to leave out, such as a final `gate` job that only
    /// repeats the other jobs' results.
    pub exclude: Vec<String>,
}

impl CostOptions {
    /// Returns the options with `main` as the main branch, leaving out the
    /// checks in `exclude`.
    #[must_use]
    pub fn new(main: impl Into<String>, exclude: Vec<String>) -> Self {
        Self {
            main: main.into(),
            exclude,
        }
    }
}

/// What one check cost and caught.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CheckCost {
    /// The job's name, with a numbered part such as ` (1/3)` taken off.
    pub check: String,
    /// The pull request commits it passed or failed on.
    pub commits: usize,
    /// The pull request commits it failed on, flaky ones included.
    pub failed: usize,
    /// The commits where it was the only failing check and a later commit
    /// of the same branch passed it.
    pub sole_catches: usize,
    /// The commits where it failed and a later attempt of the same run
    /// passed it. These are never catches.
    pub flaky: usize,
    /// The sum of each job's run time, completed minus started, in
    /// seconds, branch and main runs together.
    pub runner_seconds: u64,
    /// The main branch commits it ran on.
    pub main_runs: usize,
    /// When its first job started.
    pub first_seen: Timestamp,
    /// When its last job started.
    pub last_seen: Timestamp,
}

impl CheckCost {
    /// Returns the runner time in hours, rounded to two decimals.
    #[must_use]
    pub fn runner_hours(&self) -> f64 {
        rounded(seconds(self.runner_seconds) / 3600.0)
    }

    /// Returns the sole catches per 100 runner hours, rounded to two
    /// decimals, or `None` when the check used no runner time.
    #[must_use]
    pub fn per_100_hours(&self) -> Option<f64> {
        let catches = u32::try_from(self.sole_catches).unwrap_or(u32::MAX);
        (self.runner_seconds > 0)
            .then(|| rounded(f64::from(catches) * 360_000.0 / seconds(self.runner_seconds)))
    }
}

/// Returns `seconds` as a float, at most `u32::MAX`, which is more than
/// a million hours.
fn seconds(seconds: u64) -> f64 {
    f64::from(u32::try_from(seconds).unwrap_or(u32::MAX))
}

/// Returns `value` rounded to two decimals.
fn rounded(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// What [`ci_cost`] counted.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CiCost {
    /// One entry per check, the lowest sole catches per 100 runner hours
    /// first, and the checks that used no runner time last.
    pub checks: Vec<CheckCost>,
    /// The jobs that were still running, which nothing counts.
    pub running: usize,
}

/// Why the job records are refused.
#[derive(Debug)]
#[non_exhaustive]
pub struct CiJobsError {
    /// Why: `trew::ci::invalid`, `trew::ci::too_large` or
    /// `trew::ci::unreadable`.
    pub code: Code,
    /// The line, from 1, for a line that is not a job record.
    pub line: Option<usize>,
    /// What is wrong, as one sentence.
    pub message: String,
}

impl CiJobsError {
    /// Returns the error `trew::ci::<reason>`.
    pub(crate) fn new(reason: &str, line: Option<usize>, message: String) -> Self {
        Self {
            code: Code::trew("ci", reason),
            line,
            message,
        }
    }
}

impl fmt::Display for CiJobsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "line {line}: {}", self.message),
            None => f.write_str(&self.message),
        }
    }
}

impl std::error::Error for CiJobsError {}

/// The fields of a GitHub Actions job object that [`ci_cost`] reads.
#[derive(Deserialize)]
pub(crate) struct JobRecord {
    pub(crate) name: String,
    pub(crate) head_sha: String,
    pub(crate) head_branch: Option<String>,
    pub(crate) run_id: u64,
    #[serde(default = "first_attempt")]
    pub(crate) run_attempt: u32,
    pub(crate) conclusion: Option<String>,
    pub(crate) started_at: Option<Timestamp>,
    pub(crate) completed_at: Option<Timestamp>,
}

/// The attempt of a job record that gives none.
const fn first_attempt() -> u32 {
    1
}

/// A job's result, for counting: a pass or a failure. A cancelled or
/// skipped job is neither.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    Pass,
    Fail,
}

/// One pull request commit: its branch and its commit.
type CommitKey = (String, String);

/// One attempt of a workflow run: its run and attempt.
type Attempt = (u64, u32);

/// Everything [`ci_cost`] gathers before it counts.
#[derive(Default)]
struct Gathered {
    /// Per check: its runner seconds, first and last start, and main
    /// commits.
    checks: BTreeMap<String, Totals>,
    /// Per pull request commit: when its first job started.
    first_start: BTreeMap<CommitKey, Option<Timestamp>>,
    /// Per pull request commit and check: each pass and failure.
    verdicts: BTreeMap<(CommitKey, String), BTreeMap<Attempt, Verdict>>,
    /// The jobs still running.
    running: usize,
}

/// One check's totals over every job.
#[derive(Default)]
struct Totals {
    runner_seconds: u64,
    first_seen: Option<Timestamp>,
    last_seen: Option<Timestamp>,
    main_commits: BTreeSet<String>,
}

/// Reads job records from `reader`, one GitHub Actions job object per
/// line, and returns what each check cost and caught.
///
/// A job counts as failed when its conclusion is `failure` or `timed_out`
/// and as passed when it is `success`; cancelled and skipped jobs count as
/// neither, but their run time counts. A job with no conclusion or no
/// completion time is still running and only counted in
/// [`CiCost::running`]. Blank lines are skipped.
///
/// # Errors
///
/// Returns `trew::ci::invalid` with the line's number for a line that is
/// not a job record, `trew::ci::too_large` when the records pass
/// [`CI_JOBS_MAX_BYTES`], and `trew::ci::unreadable` when `reader` fails.
pub fn ci_cost(reader: impl BufRead, options: &CostOptions) -> Result<CiCost, CiJobsError> {
    let mut gathered = Gathered::default();
    each_record(reader, |record| gathered.add(record, options))?;
    Ok(gathered.count())
}

/// Reads the job records in `file`, from `dir`, as [`ci_cost`] does.
///
/// # Errors
///
/// Returns the errors of [`ci_cost`], and `trew::ci::too_large` before
/// reading a file larger than [`CI_JOBS_MAX_BYTES`].
pub fn read_ci_cost(dir: &Path, file: &Path, options: &CostOptions) -> Result<CiCost, CiJobsError> {
    ci_cost(open_records(dir, file)?, options)
}

/// Reads job records from `reader`, one per line, skipping blank lines,
/// and hands each to `add`. It refuses a line that is not a job record and
/// records past [`CI_JOBS_MAX_BYTES`].
pub(crate) fn each_record(
    reader: impl BufRead,
    mut add: impl FnMut(JobRecord),
) -> Result<(), CiJobsError> {
    let mut reader = reader.take(CI_JOBS_MAX_BYTES + 1);
    let mut line = Vec::new();
    let mut read: u64 = 0;
    let mut number = 0;
    loop {
        line.clear();
        let bytes = reader.read_until(b'\n', &mut line).map_err(|error| {
            CiJobsError::new("unreadable", None, format!("cannot be read: {error}"))
        })?;
        if bytes == 0 {
            return Ok(());
        }
        read = read.saturating_add(u64::try_from(bytes).unwrap_or(u64::MAX));
        if read > CI_JOBS_MAX_BYTES {
            return Err(too_large());
        }
        number += 1;
        if line.iter().all(u8::is_ascii_whitespace) {
            continue;
        }
        add(serde_json::from_slice(&line).map_err(|error| {
            CiJobsError::new(
                "invalid",
                Some(number),
                format!("is not a GitHub Actions job record: {error}"),
            )
        })?);
    }
}

/// Opens the job records in `file`, from `dir`, refusing a file larger
/// than [`CI_JOBS_MAX_BYTES`] before reading it.
pub(crate) fn open_records(
    dir: &Path,
    file: &Path,
) -> Result<BufReader<std::fs::File>, CiJobsError> {
    let path = dir.join(file);
    let unreadable = |error: std::io::Error| {
        CiJobsError::new("unreadable", None, format!("cannot be read: {error}"))
    };
    let size = crate::files::size(&path).map_err(unreadable)?;
    if size > CI_JOBS_MAX_BYTES {
        return Err(too_large());
    }
    Ok(BufReader::new(
        crate::files::open(&path).map_err(unreadable)?,
    ))
}

/// Returns the refusal of job records past [`CI_JOBS_MAX_BYTES`].
fn too_large() -> CiJobsError {
    CiJobsError::new(
        "too_large",
        None,
        format!(
            "the job records pass {CI_JOBS_MAX_BYTES} bytes, the most trew reads; export a shorter window"
        ),
    )
}

/// Returns the check that the job `name` belongs to: `name` without a
/// numbered part such as ` (1/3)`.
pub(crate) fn check_of(name: &str) -> &str {
    let Some((check, rest)) = name.rsplit_once(" (") else {
        return name;
    };
    let numbered = rest.strip_suffix(')').and_then(|part| part.split_once('/'));
    match numbered {
        Some((index, count))
            if !index.is_empty()
                && !count.is_empty()
                && index
                    .bytes()
                    .chain(count.bytes())
                    .all(|b| b.is_ascii_digit()) =>
        {
            check
        }
        _ => name,
    }
}

impl Gathered {
    /// Adds one job record.
    fn add(&mut self, record: JobRecord, options: &CostOptions) {
        let check = check_of(&record.name).to_owned();
        if options.exclude.contains(&check) {
            return;
        }
        let (Some(conclusion), Some(completed)) = (&record.conclusion, record.completed_at) else {
            self.running += 1;
            return;
        };
        let totals = self.checks.entry(check.clone()).or_default();
        let seen = record.started_at.unwrap_or(completed);
        totals.first_seen = Some(totals.first_seen.map_or(seen, |first| first.min(seen)));
        totals.last_seen = Some(totals.last_seen.map_or(seen, |last| last.max(seen)));
        if let Some(started) = record.started_at {
            let run = completed.as_second().saturating_sub(started.as_second());
            totals.runner_seconds = totals
                .runner_seconds
                .saturating_add(u64::try_from(run).unwrap_or(0));
        }
        let branch = record.head_branch.unwrap_or_default();
        if branch == options.main {
            totals.main_commits.insert(record.head_sha);
            return;
        }
        let verdict = match conclusion.as_str() {
            "success" => Some(Verdict::Pass),
            "failure" | "timed_out" => Some(Verdict::Fail),
            _ => None,
        };
        let key = (branch, record.head_sha);
        let first = self
            .first_start
            .entry(key.clone())
            .or_insert(record.started_at);
        *first = match (*first, record.started_at) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        if let Some(verdict) = verdict {
            // A check's parts share an attempt: it fails when any part
            // fails, and passes only when every part passes.
            let attempt = self
                .verdicts
                .entry((key, check))
                .or_default()
                .entry((record.run_id, record.run_attempt))
                .or_insert(verdict);
            if verdict == Verdict::Fail {
                *attempt = Verdict::Fail;
            }
        }
    }
}
