//! The handler of `trew ci minutes` and the `trew/ci-minutes/v1` document
//! it prints.

use std::fmt;
use std::path::PathBuf;

use clap::{ArgAction, Args};
use crumbkit::help::{Effects, Example, Leaf};
use crumbkit::{Document, Listing, Page};
use schemars::JsonSchema;
use serde::Serialize;
use trew::__private::escaped;
use trew::{CommitMinutes, MinutesOptions};

use super::ci_cost::{JOBS_HELP, read_jobs};
use super::{CliError, Environment};

/// The document that `trew ci minutes` prints.
pub(super) const TREW_CI_MINUTES: Document<Listing<CiMinutesLine, Median>> = Document::new(
    "trew",
    "ci-minutes",
    1,
    "One row per pull request commit, newest first, with the runner minutes of its test checks' first attempts, the minutes of their reruns and whether every check's first attempt passed, under a summary with the median minutes of the newest 20 commits that passed.",
);

/// The leaf of `trew ci minutes` in trew's tool record.
pub(super) const LEAF: Leaf = Leaf::new(&["ci", "minutes"])
    .examples(&[
        Example::new(
            &["--jobs", "jobs.jsonl", "--check", "test"],
            "Print the test minutes of the 20 newest pull request commits and their median",
        ),
        Example::new(
            &["--jobs", "jobs.jsonl", "--check", "test", "--check", "lint", "--all"],
            "Count two checks, and print every commit",
        ),
    ])
    .notes(&["A commit counts toward the median only when the first attempt of every named check passed; `--help` gives the gh recipe that exports the jobs."])
    .effects(Effects::read_only())
    .document(TREW_CI_MINUTES);

/// The arguments of `trew ci minutes`.
#[derive(Debug, Args)]
pub(super) struct MinutesArgs {
    /// A file of GitHub Actions job records, one JSON object per line, or
    /// `-` to read standard input.
    #[arg(long, value_name = "FILE", long_help = JOBS_HELP)]
    jobs: PathBuf,

    /// A check whose minutes count, such as `test`; its numbered parts,
    /// such as `test (1/3)`, count as one. Repeat it to count several.
    #[arg(long, value_name = "CHECK", required = true, action = ArgAction::Append)]
    check: Vec<String>,

    /// The main branch, whose commits are no pull request's.
    #[arg(long, value_name = "BRANCH", default_value = "main")]
    main: String,

    /// How many commits to print.
    #[command(flatten)]
    page: Page<20>,
}

/// One pull request commit, as `trew ci minutes` prints it.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema, crumbkit::Row)]
#[non_exhaustive]
pub struct CiMinutesLine {
    /// The commit.
    #[row(column, uncut)]
    pub commit: String,
    /// The branch it ran on.
    #[row(column)]
    pub branch: String,
    /// The runner minutes of the named checks' first attempts, before
    /// GitHub's rounding and runner multipliers.
    #[row(column)]
    pub minutes: f64,
    /// The runner minutes of the named checks' later attempts.
    #[row(column)]
    pub rerun_minutes: f64,
    /// Whether the first attempt of every named check passed, so the
    /// commit counts toward the median.
    #[row(column)]
    pub counted: bool,
    /// When its first test job started; null when no job gives a start.
    #[row(long)]
    pub started: Option<String>,
}

impl From<&CommitMinutes> for CiMinutesLine {
    fn from(commit: &CommitMinutes) -> Self {
        Self {
            commit: commit.commit.clone(),
            branch: commit.branch.clone(),
            minutes: commit.minutes(),
            rerun_minutes: commit.rerun_minutes(),
            counted: commit.counted,
            started: commit.started.map(|started| started.to_string()),
        }
    }
}

/// The median minutes of the newest counted commits.
#[derive(Clone, Debug, PartialEq, Serialize, JsonSchema)]
#[non_exhaustive]
pub struct Median {
    /// The median runner minutes of the newest 20 counted commits; null
    /// when no commit counted.
    pub median_minutes: Option<f64>,
    /// How many commits the median covers.
    pub commits: usize,
}

impl fmt::Display for Median {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.median_minutes {
            Some(minutes) => {
                let plural = if self.commits == 1 { "" } else { "s" };
                write!(
                    f,
                    "median: {minutes:.1} minutes over {} commit{plural}",
                    self.commits
                )
            }
            None => f.write_str("median: none, no commit passed the first attempt of every check"),
        }
    }
}

/// Runs `trew ci minutes`. The text output shows each commit and branch
/// with control and invisible characters escaped, and the `json` document
/// holds them as they are.
pub(super) fn minutes(
    args: &MinutesArgs,
    environment: &Environment,
    json: bool,
) -> Result<Listing<CiMinutesLine, Median>, CliError> {
    let options = MinutesOptions::new(args.main.clone(), args.check.clone());
    let counted = read_jobs(
        &args.jobs,
        |stdin| trew::ci_minutes(stdin, &options),
        || trew::read_ci_minutes(&environment.dir, &args.jobs, &options),
    )?;
    let mut lines: Vec<CiMinutesLine> = counted.commits.iter().map(CiMinutesLine::from).collect();
    if !json {
        for line in &mut lines {
            line.commit = escaped(&line.commit).into_owned();
            line.branch = escaped(&line.branch).into_owned();
        }
    }
    let listing = args.page.first_of(lines).described("commits");
    let listing = match counted.running {
        0 => listing,
        1 => listing.note("1 job was still running and is not counted."),
        running => listing.note(format!(
            "{running} jobs were still running and are not counted."
        )),
    };
    Ok(listing.summary(Median {
        median_minutes: counted.median_minutes,
        commits: counted.median_commits,
    }))
}
