//! The handler of `trew results from-jobs` and the `trew/results/v1`
//! document it prints.

use std::fmt;
use std::io::Read as _;
use std::path::Path;

use crumbkit::{Document, Prose};
use schemars::JsonSchema;
use serde::Serialize;
use trew::{Found, Outcome, RESULTS_MAX_BYTES, RESULTS_SCHEMA};

use super::{CliError, Environment, FromJobsArgs};

/// The document that `trew results from-jobs` prints.
pub(super) const TREW_RESULTS_FROM_JOBS: Document<Prose<FromJobs>> = Document::new(
    "trew",
    "results-from-jobs",
    1,
    "The trew/results/v1 document of each rule and suite case that standards.toml's [[job]] entries judge, from each job's result in GitHub's needs.",
);

/// The `--needs` value that reads standard input.
const STDIN: &str = "-";

/// A `trew/results/v1` document, as `trew results from-jobs` prints it.
/// The text output is the document itself, which `trew report --results`
/// reads.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[non_exhaustive]
pub struct FromJobs {
    /// `trew/results/v1`.
    pub schema: String,
    /// One entry for each rule and case the jobs judge.
    pub rules: Vec<ResultLine>,
}

/// One entry of a `trew/results/v1` document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[non_exhaustive]
pub struct ResultLine {
    /// The rule's or case's full name, such as `local/lane` or
    /// `gates/lane`.
    pub id: String,
    /// `pass`, `fail` or `not_run`.
    pub result: String,
    /// For `fail`, which job failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    /// For `not_run`, `trew::lanes::<result>`, such as
    /// `trew::lanes::cancelled`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// For `not_run`, which job did not run and why, as one sentence.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

impl FromJobs {
    /// Returns the document of `found`, the results that
    /// [`trew::results_from_needs`] gives.
    #[must_use]
    pub fn new(found: &[Found]) -> Self {
        Self {
            schema: RESULTS_SCHEMA.to_owned(),
            rules: found.iter().map(ResultLine::of).collect(),
        }
    }
}

impl ResultLine {
    /// Returns the entry of `found`.
    fn of(found: &Found) -> Self {
        let (result, output, code, message) = match &found.outcome {
            Outcome::Pass => ("pass", None, None, None),
            Outcome::Fail { output } => ("fail", Some(output.clone()), None, None),
            Outcome::NotRun { code, message } => (
                "not_run",
                None,
                Some(code.as_str().to_owned()),
                Some(message.clone()),
            ),
            // trew::results_from_needs gives only the three outcomes above;
            // one that a later trew adds reads as not judged.
            _ => ("not_run", None, None, None),
        };
        Self {
            id: found.name(),
            result: result.to_owned(),
            output,
            code,
            message,
        }
    }
}

/// Prints the document as JSON, which `trew report --results` reads.
impl fmt::Display for FromJobs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = serde_json::to_string_pretty(self).map_err(|_| fmt::Error)?;
        f.write_str(&text)
    }
}

/// Runs `trew results from-jobs`.
pub(super) fn from_jobs(
    args: &FromJobsArgs,
    environment: &Environment,
) -> Result<Prose<FromJobs>, CliError> {
    let standards = trew::read(&environment.dir).map_err(CliError::reading(&environment.dir))?;
    let file = args.needs.as_path();
    let found = if file == Path::new(STDIN) {
        let bytes = read_stdin().map_err(|error| CliError::StdinUnreadable { error })?;
        trew::results_from_needs(&standards, &bytes)
    } else {
        trew::read_needs(&environment.dir, file, &standards)
    }
    .map_err(|error| CliError::Needs {
        path: file.to_path_buf(),
        error,
    })?;
    Ok(Prose::new(FromJobs::new(&found)))
}

/// Reads standard input, up to one byte past [`RESULTS_MAX_BYTES`], so
/// that [`trew::results_from_needs`] refuses a larger document without
/// trew holding all of it.
fn read_stdin() -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    #[expect(
        clippy::disallowed_methods,
        reason = "BASE-5: `--needs -` reads the needs document from standard input, which crumbkit does not read"
    )]
    let stdin = std::io::stdin();
    stdin
        .lock()
        .take(RESULTS_MAX_BYTES + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}
