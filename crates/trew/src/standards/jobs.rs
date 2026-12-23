//! Reading the `[[job]]` entries of standards.toml.

use std::collections::BTreeSet;
use std::path::Path;

use super::file::{File, line_of};
use super::{STANDARDS_FILE, StandardsError};
use crate::{Job, Rule, Suite};

/// Returns the jobs that `file`, the standards.toml whose text is `text`,
/// declares. Each id a job judges must be one of `rules` that trew report
/// does not judge itself, or a case of one of `suites`, as a results file
/// must name it.
pub(super) fn jobs(
    file: &File,
    text: &str,
    rules: &[Rule],
    suites: &[Suite],
) -> Result<Vec<Job>, StandardsError> {
    let mut names = BTreeSet::new();
    let mut jobs = Vec::with_capacity(file.job.len());
    for entry in &file.job {
        let line = line_of(text, entry.span().start);
        let entry = entry.get_ref();
        let name = entry.name.as_str();
        let at = |reason: &str, message: String| {
            StandardsError::new(reason, Path::new(STANDARDS_FILE), Some(line), message)
        };
        if !is_job_name(name) {
            return Err(at(
                "invalid",
                format!(
                    "the job name {name:?} is not a job id of a workflow: a letter or `_`, then letters, digits, `-` or `_`"
                ),
            ));
        }
        if !names.insert(name) {
            return Err(at(
                "duplicate_id",
                format!("the job {name} has two [[job]] entries; merge their `judges`"),
            ));
        }
        let mut judged = BTreeSet::new();
        for id in &entry.judges {
            if !judged.insert(id) {
                return Err(at(
                    "invalid",
                    format!("the job {name} lists {id} twice in `judges`"),
                ));
            }
            check_judged(id, rules, suites).map_err(|(reason, message)| {
                at(reason, format!("the job {name} judges {id}, {message}"))
            })?;
        }
        jobs.push(Job::new(name, entry.judges.clone()));
    }
    Ok(jobs)
}

/// Refuses `id` unless it is a rule of `rules` that no check of trew's
/// own judges, or a case of one of `suites`, with the reason and the end of
/// the sentence.
fn check_judged(id: &str, rules: &[Rule], suites: &[Suite]) -> Result<(), (&'static str, String)> {
    if let Some(rule) = rules.iter().find(|rule| rule.name() == id) {
        let own = if !rule.pins.is_empty() {
            Some("a version pin")
        } else if rule.limit.is_some() {
            Some("a word limit")
        } else if rule.dependabot.is_some() {
            Some("a Dependabot check")
        } else if rule.secrets.is_some() {
            Some("a secrets check")
        } else {
            None
        };
        return match own {
            Some(check) => Err((
                "invalid",
                format!(
                    "which has {check} that trew report judges itself; remove it from `judges`"
                ),
            )),
            None => Ok(()),
        };
    }
    let case = id.split_once('/').is_some_and(|(suite, case)| {
        suites
            .iter()
            .any(|declared| declared.name == suite && declared.cases.iter().any(|c| c == case))
    });
    if case {
        return Ok(());
    }
    Err((
        "unknown_rule",
        "which standards.toml and its adopted files do not declare as a rule or as a case of a [[suite]]; name one as `trew list` prints it".to_owned(),
    ))
}

/// Returns true when `name` is a job id as GitHub Actions accepts one: a
/// letter or `_`, then letters, digits, `-` or `_`.
fn is_job_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == b'_')
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}
