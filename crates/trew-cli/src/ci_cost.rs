//! The handler of `trew ci cost` and the `trew/ci-cost/v1` document it
//! prints.

use std::path::{Path, PathBuf};

use clap::{ArgAction, Args, Subcommand};
use crumbkit::help::{Effects, Example, Leaf};
use crumbkit::{Document, Listing, Page};
use schemars::JsonSchema;
use serde::Serialize;
use trew::__private::escaped;
use trew::{CheckCost, CiJobsError, CostOptions};

use super::{CliError, Environment};

/// The document that `trew ci cost` prints.
pub(super) const TREW_CI_COST: Document<Listing<CiCostLine>> = Document::new(
    "trew",
    "ci-cost",
    1,
    "One row per CI check with the pull request commits it ran and failed on, the commits where it alone failed and a later commit passed it, its flaky failures and its runner hours, the fewest catches per 100 runner hours first.",
);

/// The `--jobs` value that reads standard input.
const STDIN: &str = "-";

/// What the text output ends with.
const CLOSING: &str = "A check that rarely fails may still prevent mistakes; these counts give no verdict on keeping or dropping one.";

/// The long help of `--jobs`, which gives the recipe that exports the
/// job records.
pub(super) const JOBS_HELP: &str = "A file of GitHub Actions job records, one JSON object per line, or `-` to read standard input. This gh recipe exports the jobs of the runs created since SINCE, a date such as 30 days ago:

  gh api --paginate 'repos/OWNER/REPO/actions/runs?created=>=SINCE&per_page=100' --jq '.workflow_runs[].id' | while read -r run; do gh api --paginate \"repos/OWNER/REPO/actions/runs/$run/jobs?filter=all&per_page=100\" --jq '.jobs[] | {name, head_sha, head_branch, run_id, run_attempt, conclusion, started_at, completed_at}'; done > jobs.jsonl

Each run costs one API call, and GitHub lists at most 1,000 runs for a created filter, so a busy repository takes a later SINCE. filter=all keeps every attempt, so a rerun that passed shows as flaky, and the --jq keeps only the fields trew reads.";

/// The leaf of `trew ci cost` in trew's tool record.
pub(super) const LEAF: Leaf = Leaf::new(&["ci", "cost"])
    .examples(&[
        Example::new(
            &["--jobs", "jobs.jsonl"],
            "Print the 20 checks that caught the fewest failures for their runner time",
        ),
        Example::new(
            &["--jobs", "jobs.jsonl", "--exclude", "gate", "--all"],
            "Leave out a final gate job that repeats the other jobs' results, and print every check",
        ),
    ])
    .notes(&["A renamed job counts as two checks; `--help` gives the gh recipe that exports the jobs."])
    .effects(Effects::read_only())
    .document(TREW_CI_COST);

/// The commands that measure CI checks.
#[derive(Debug, Subcommand)]
pub(super) enum CiCommand {
    /// Print each CI check's runner hours and how often it was the only
    /// failing check and a later commit passed it.
    Cost(CostArgs),
    /// Print each pull request commit's test minutes and their median.
    Minutes(super::ci_minutes::MinutesArgs),
}

/// The arguments of `trew ci cost`.
#[derive(Debug, Args)]
pub(super) struct CostArgs {
    /// A file of GitHub Actions job records, one JSON object per line, or
    /// `-` to read standard input.
    #[arg(long, value_name = "FILE", long_help = JOBS_HELP)]
    jobs: PathBuf,

    /// A check to leave out, such as a final gate job that only repeats
    /// the other jobs' results. Repeat it to leave out several.
    #[arg(long, value_name = "CHECK", action = ArgAction::Append)]
    exclude: Vec<String>,

    /// The main branch, whose commits are no pull request's.
    #[arg(long, value_name = "BRANCH", default_value = "main")]
    main: String,

    /// How many checks to print.
    #[command(flatten)]
    page: Page<20>,
}

/// One check, as `trew ci cost` prints it.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema, crumbkit::Row)]
#[non_exhaustive]
pub struct CiCostLine {
    /// The job's name, with a numbered part such as ` (1/3)` taken off.
    #[row(column, uncut)]
    pub check: String,
    /// The pull request commits it passed or failed on.
    #[row(column)]
    pub commits: usize,
    /// The pull request commits it failed on, flaky ones included.
    #[row(column)]
    pub failed: usize,
    /// The commits where it was the only failing check and a later commit
    /// of the same branch passed it.
    #[row(column)]
    pub sole_catches: usize,
    /// The commits where it failed and a later attempt of the same run
    /// passed it. These never count as catches.
    #[row(column)]
    pub flaky: usize,
    /// The sum of each job's run time, branch and main runs together,
    /// before GitHub's rounding and runner multipliers.
    #[row(column)]
    pub runner_hours: f64,
    /// Sole catches per 100 runner hours; null when it used no runner
    /// time.
    #[row(column)]
    pub per_100_hours: Option<f64>,
    /// The main branch commits it ran on.
    #[row(long)]
    pub main_runs: usize,
    /// When its first job started.
    #[row(long)]
    pub first_seen: String,
    /// When its last job started.
    #[row(long)]
    pub last_seen: String,
}

impl From<&CheckCost> for CiCostLine {
    fn from(cost: &CheckCost) -> Self {
        Self {
            check: cost.check.clone(),
            commits: cost.commits,
            failed: cost.failed,
            sole_catches: cost.sole_catches,
            flaky: cost.flaky,
            runner_hours: cost.runner_hours(),
            per_100_hours: cost.per_100_hours(),
            main_runs: cost.main_runs,
            first_seen: cost.first_seen.to_string(),
            last_seen: cost.last_seen.to_string(),
        }
    }
}

/// Runs `trew ci cost`. The text output shows each check's control and
/// invisible characters escaped, and the `json` document holds it as it
/// is.
pub(super) fn cost(
    args: &CostArgs,
    environment: &Environment,
    json: bool,
) -> Result<Listing<CiCostLine>, CliError> {
    let options = CostOptions::new(args.main.clone(), args.exclude.clone());
    let counted = read_jobs(
        &args.jobs,
        |stdin| trew::ci_cost(stdin, &options),
        || trew::read_ci_cost(&environment.dir, &args.jobs, &options),
    )?;
    let mut lines: Vec<CiCostLine> = counted.checks.iter().map(CiCostLine::from).collect();
    if !json {
        for line in &mut lines {
            line.check = escaped(&line.check).into_owned();
        }
    }
    let mut notes = Vec::new();
    match counted.running {
        0 => {}
        1 => notes.push("1 job was still running and is not counted.".to_owned()),
        running => notes.push(format!(
            "{running} jobs were still running and are not counted."
        )),
    }
    notes.push(CLOSING.to_owned());
    Ok(args
        .page
        .first_of(lines)
        .described("checks")
        .note(notes.join(" ")))
}

/// Reads the job records that `--jobs` names: with `stdin` from standard
/// input when it is `-`, and otherwise with `read`.
pub(super) fn read_jobs<T>(
    file: &Path,
    stdin: impl FnOnce(std::io::StdinLock<'static>) -> Result<T, CiJobsError>,
    read: impl FnOnce() -> Result<T, CiJobsError>,
) -> Result<T, CliError> {
    if file == Path::new(STDIN) {
        #[expect(
            clippy::disallowed_methods,
            reason = "BASE-5: `--jobs -` reads the job records from standard input, which crumbkit does not read"
        )]
        let input = std::io::stdin();
        stdin(input.lock())
    } else {
        read()
    }
    .map_err(|error| CliError::CiJobs {
        path: file.to_path_buf(),
        error,
    })
}
