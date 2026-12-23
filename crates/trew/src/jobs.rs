//! [`Job`], a CI job whose result judges rules and suite cases, and
//! [`results_from_needs`], which turns the result of each job, as GitHub
//! Actions gives it in `needs`, into one [`Found`] for each rule and case
//! that the jobs judge.

use std::collections::BTreeSet;
use std::fmt;
use std::path::Path;

use serde::Deserialize;
use serde::de::{Deserializer, MapAccess, Visitor};

use crate::{Code, Found, Outcome, RESULTS_MAX_BYTES, Standards};

#[cfg(test)]
mod tests;

/// One `[[job]]` of standards.toml: a CI job, by the name its workflow
/// gives it, and each rule and suite case that its result judges.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Job {
    /// The job's name in the workflow, such as `lane`, which is its key in
    /// `needs`.
    pub name: String,
    /// The full name of each rule and case the job judges, such as
    /// `local/lane`, `acme-standards/BASE-5` or `gates/lane`, in the order
    /// standards.toml lists them.
    pub judges: Vec<String>,
}

impl Job {
    /// Returns the job `name`, which judges `judges`.
    #[must_use]
    pub fn new(name: impl Into<String>, judges: Vec<String>) -> Self {
        Self {
            name: name.into(),
            judges,
        }
    }
}

/// Why a `needs` document is refused.
#[derive(Debug)]
#[non_exhaustive]
pub struct NeedsError {
    /// Why, such as `trew::jobs::unknown_job`.
    pub code: Code,
    /// What is wrong, as one sentence.
    pub message: String,
}

impl NeedsError {
    /// Returns the error `trew::jobs::<reason>`.
    fn new(reason: &str, message: String) -> Self {
        Self {
            code: Code::trew("jobs", reason),
            message,
        }
    }
}

impl fmt::Display for NeedsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for NeedsError {}

/// The result GitHub Actions gives a job.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum JobResult {
    /// The job passed.
    Success,
    /// The job failed.
    Failure,
    /// The job was cancelled.
    Cancelled,
    /// The job was skipped.
    Skipped,
    /// The job got no runner.
    Abandoned,
}

impl JobResult {
    /// The words of the results, in the order a message lists them.
    const WORDS: [&'static str; 5] = ["success", "failure", "cancelled", "skipped", "abandoned"];

    /// Returns the result `word`, or `None` for a word GitHub does not use.
    fn of(word: &str) -> Option<Self> {
        Some(match word {
            "success" => Self::Success,
            "failure" => Self::Failure,
            "cancelled" => Self::Cancelled,
            "skipped" => Self::Skipped,
            "abandoned" => Self::Abandoned,
            _ => return None,
        })
    }

    /// Returns the word GitHub writes for the result.
    const fn word(self) -> &'static str {
        match self {
            Self::Success => "success",
            Self::Failure => "failure",
            Self::Cancelled => "cancelled",
            Self::Skipped => "skipped",
            Self::Abandoned => "abandoned",
        }
    }
}

/// One job of the `needs` document. GitHub also writes `outputs`, which
/// trew does not read.
#[derive(Deserialize)]
struct NeedsJob {
    /// The job's result, such as `success`.
    result: String,
}

/// The `needs` document: each job's name and what GitHub says of it, in
/// the document's order, with the first name given twice, if any.
struct Needs {
    /// Each job, in order.
    jobs: Vec<(String, NeedsJob)>,
    /// The first name the document gives twice.
    repeated: Option<String>,
}

impl<'de> Deserialize<'de> for Needs {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        /// Reads the object, keeping every key, so a repeated one is seen.
        struct NeedsVisitor;

        impl<'de> Visitor<'de> for NeedsVisitor {
            type Value = Needs;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("an object of each job's name and its `result`")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Needs, A::Error> {
                let mut needs = Needs {
                    jobs: Vec::new(),
                    repeated: None,
                };
                let mut seen = BTreeSet::new();
                while let Some(name) = map.next_key::<String>()? {
                    let job: NeedsJob = map.next_value()?;
                    if !seen.insert(name.clone()) && needs.repeated.is_none() {
                        needs.repeated = Some(name.clone());
                    }
                    needs.jobs.push((name, job));
                }
                Ok(needs)
            }
        }

        deserializer.deserialize_map(NeedsVisitor)
    }
}

/// Returns one result for each rule and suite case that the `[[job]]`
/// entries of `standards` judge, from `needs`, the `toJSON(needs)` document
/// of a GitHub Actions job whose `needs` lists those jobs. They come in the
/// order of the entries and of their `judges`, each once.
///
/// A job's `success` is `pass`, `failure` is `fail`, and `cancelled`,
/// `skipped` and `abandoned` are `not_run` with the code
/// `trew::lanes::<result>`. A rule or case that two jobs judge takes the
/// first failing job's result, then the first job's that did not pass, in
/// the order of the entries, and passes only when every job passed.
///
/// # Errors
///
/// Returns a [`NeedsError`] with the code `trew::jobs::<reason>`: `invalid`
/// when `needs` holds more than [`RESULTS_MAX_BYTES`], is not JSON, or is
/// not an object whose every value has a string `result`; `duplicate_job`
/// when it names a job twice; `unknown_job` for a job that no `[[job]]`
/// names; `missing_job` for a `[[job]]` that `needs` does not name; and
/// `unknown_result` for a result that is none of `success`, `failure`,
/// `cancelled`, `skipped` and `abandoned`.
pub fn results_from_needs(standards: &Standards, needs: &[u8]) -> Result<Vec<Found>, NeedsError> {
    let size = u64::try_from(needs.len()).unwrap_or(u64::MAX);
    if size > RESULTS_MAX_BYTES {
        return Err(too_large(size));
    }
    let parsed: Needs = serde_json::from_slice(needs).map_err(|error| {
        NeedsError::new(
            "invalid",
            format!(
                "the needs document is not GitHub's toJSON(needs), an object of each job's name and its `result`: {error}"
            ),
        )
    })?;
    if let Some(name) = parsed.repeated {
        return Err(NeedsError::new(
            "duplicate_job",
            format!("the needs document names the job {name:?} twice"),
        ));
    }
    let declared: Vec<&str> = standards.jobs.iter().map(|job| job.name.as_str()).collect();
    let mut results = Vec::with_capacity(standards.jobs.len());
    for (name, job) in &parsed.jobs {
        if !declared.contains(&name.as_str()) {
            return Err(NeedsError::new(
                "unknown_job",
                format!(
                    "the job {name:?} has no [[job]] in standards.toml; add one that names the rules and cases it judges. The jobs are: {}",
                    declared.join(", ")
                ),
            ));
        }
        let Some(result) = JobResult::of(&job.result) else {
            return Err(NeedsError::new(
                "unknown_result",
                format!(
                    "the job {name:?} has the result {:?}; a result is {}",
                    job.result,
                    JobResult::WORDS.join(", ")
                ),
            ));
        };
        results.push((name.as_str(), result));
    }
    let mut jobs = Vec::with_capacity(standards.jobs.len());
    for job in &standards.jobs {
        let Some((_, result)) = results.iter().find(|(name, _)| *name == job.name) else {
            return Err(NeedsError::new(
                "missing_job",
                format!(
                    "standards.toml has a [[job]] named {:?}, which the needs document does not name; add the job to the `needs` of the job that runs trew, or remove its [[job]]",
                    job.name
                ),
            ));
        };
        jobs.push((job, *result));
    }
    Ok(found(&jobs))
}

/// Reads the `needs` document at `file`, relative to `dir`, and returns
/// what [`results_from_needs`] gives for it.
///
/// # Errors
///
/// Returns a [`NeedsError`] with the code `trew::jobs::unreadable` when
/// the file cannot be read, and otherwise each code that
/// [`results_from_needs`] gives. A file larger than [`RESULTS_MAX_BYTES`]
/// is refused as `invalid` before it is read.
pub fn read_needs(
    dir: &Path,
    file: &Path,
    standards: &Standards,
) -> Result<Vec<Found>, NeedsError> {
    let path = dir.join(file);
    let unreadable = |error: std::io::Error| {
        NeedsError::new("unreadable", format!("the file cannot be read: {error}"))
    };
    let size = crate::files::size(&path).map_err(unreadable)?;
    if size > RESULTS_MAX_BYTES {
        return Err(too_large(size));
    }
    let bytes = crate::files::read_bytes(&path).map_err(unreadable)?;
    results_from_needs(standards, &bytes)
}

/// Returns the refusal of a `needs` document of `size` bytes.
fn too_large(size: u64) -> NeedsError {
    NeedsError::new(
        "invalid",
        format!(
            "the needs document holds {size} bytes, more than the {RESULTS_MAX_BYTES} trew reads"
        ),
    )
}

/// Returns one result for each id that `jobs`, each a `[[job]]` and its
/// result, judge, in the order of first mention.
fn found(jobs: &[(&Job, JobResult)]) -> Vec<Found> {
    let mut ids: Vec<&str> = Vec::new();
    for (job, _) in jobs {
        for id in &job.judges {
            if !ids.contains(&id.as_str()) {
                ids.push(id);
            }
        }
    }
    ids.into_iter()
        .filter_map(|id| {
            let judging = jobs
                .iter()
                .filter(|(job, _)| job.judges.iter().any(|judged| judged == id));
            let mut verdict: Option<(&str, JobResult)> = None;
            for (job, result) in judging {
                // The first failure decides; until one, the first job that
                // did not pass does.
                verdict = match (verdict, result) {
                    (Some((_, JobResult::Failure)), _) | (_, JobResult::Success) => verdict,
                    (_, JobResult::Failure) | (None, _) => Some((&job.name, *result)),
                    (Some(_), _) => verdict,
                };
            }
            let (group, case) = id.split_once('/')?;
            Some(Found::new(group, case, None, outcome(verdict)))
        })
        .collect()
}

/// Returns the outcome of a rule whose deciding job and its result are
/// `verdict`, or that passed when it is `None`.
fn outcome(verdict: Option<(&str, JobResult)>) -> Outcome {
    match verdict {
        None | Some((_, JobResult::Success)) => Outcome::Pass,
        Some((job, JobResult::Failure)) => Outcome::Fail {
            output: format!("the {job} job failed; its log in this workflow run says why"),
        },
        Some((job, result)) => Outcome::NotRun {
            code: Code::trew("lanes", result.word()),
            message: format!(
                "The {job} job was {}, so this run did not judge it.",
                result.word()
            ),
        },
    }
}
