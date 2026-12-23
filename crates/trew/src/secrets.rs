//! [`Secrets`], a check of a repository's secret records that a standard's
//! index declares, and how `trew report` judges it against `secrets.toml`
//! (`trew/secrets/v1`) and the secret names that the repository's
//! workflows and Dependabot file use (ADR 13).
//!
//! The index names the rule of each check, so trew names no standard
//! itself (ADR 7):
//!
//! - `records`: every name a workflow or the Dependabot file uses has a
//!   record whose `read_by` lists each file that uses it, and every record
//!   has its reason, scope and lifecycle. A file that hides which names it
//!   uses fails, through `secrets: inherit`, `toJSON(secrets)` or a
//!   computed name. The check's `exempt` names, such as `GITHUB_TOKEN`,
//!   need no record.
//! - `rotation`: every record of a secret that gives access says how often
//!   it is replaced and names, in `rotate`, a file git tracks that does it.
//!
//! trew reads no network and no environment, and never a secret's value:
//! it reads only files of the repository.

use std::collections::BTreeSet;
use std::path::Path;

use schemars::JsonSchema;
use serde::Deserialize;

use crate::dependabot::named;
use crate::{Code, Found, Outcome, Standards};

mod record;
#[cfg(test)]
mod tests;
mod uses;

pub(crate) use self::record::SecretsFile;

/// Judges each rule of `standards` that has a secrets check against the
/// repository at `root`, and returns its result: `fail` with a line for
/// each fault; `not_run` when `secrets.toml` or a workflow is not a file
/// that trew reads (`trew::secrets::unreadable`) or git cannot list the
/// files (`trew::secrets::unlisted`); and otherwise `pass`. A results file
/// never gives these rules a result; [`crate::Supplied::add_document`]
/// refuses one that does.
#[must_use]
pub fn judge_secrets(root: &Path, standards: &Standards) -> Vec<Found> {
    standards
        .rules
        .iter()
        .filter_map(|rule| {
            let judged = rule.secrets.as_ref()?.judge(root, &standards.repository);
            let (outcome, lines) = match judged {
                Ok(lines) if lines.is_empty() => (Outcome::Pass, lines),
                Ok(lines) => {
                    let output = lines.join("\n");
                    (Outcome::Fail { output }, lines)
                }
                Err(not_run) => (not_run, Vec::new()),
            };
            let mut found = Found::new(rule.group.clone(), rule.id.clone(), None, outcome);
            found.lines = lines;
            Some(found)
        })
        .collect()
}

/// One `[[secrets]]` entry of an index: a rule and what trew checks for
/// it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct SecretsEntry {
    /// The rule the check judges: an id of the index's `[rules]`, such as
    /// `REPO-10`. A rule has one check, and no pin, limit or Dependabot
    /// check beside it.
    pub(crate) rule: String,
    /// What trew checks.
    pub(crate) check: CheckKind,
    /// For `records`, the names that need no record, such as
    /// `GITHUB_TOKEN`, which the platform issues for one job.
    #[serde(default)]
    pub(crate) exempt: Option<Vec<String>>,
}

/// What a `[[secrets]]` entry checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum CheckKind {
    /// Every used name has a record that lists where it is read, and every
    /// record has its reason, scope and lifecycle.
    Records,
    /// Every record of a secret that gives access says how often it is
    /// replaced and names a tracked file that replaces it.
    Rotation,
}

/// A secrets check that a standard's index declares for one rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Secrets {
    /// The rule's id within its group.
    rule: String,
    /// What trew checks.
    check: Check,
}

/// What a [`Secrets`] check judges, with what it needs to.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Check {
    /// Every used name has a full record.
    Records {
        /// The names that need no record, in capitals.
        exempt: BTreeSet<String>,
    },
    /// Every record of a secret that gives access says how it rotates.
    Rotation,
}

impl Secrets {
    /// Reads `entry`, refusing an `exempt` of a rotation check or a name
    /// that is not a secret's name.
    pub(crate) fn from_entry(entry: &SecretsEntry) -> Result<Self, String> {
        let SecretsEntry {
            rule,
            check,
            exempt,
        } = entry;
        if !crate::rule::is_word(rule) {
            return Err(format!(
                "a secrets check names the rule {rule:?}, and a rule's id is letters, digits, `.`, `_` and `-`"
            ));
        }
        let check = match (check, exempt) {
            (CheckKind::Records, exempt) => {
                let mut names = BTreeSet::new();
                for name in exempt.iter().flatten() {
                    if !record::is_name(name) {
                        return Err(format!(
                            "the secrets check of {rule} exempts {name:?}, and a secret's name is letters, digits and `_`, not starting with a digit"
                        ));
                    }
                    names.insert(name.to_ascii_uppercase());
                }
                Check::Records { exempt: names }
            }
            (CheckKind::Rotation, None) => Check::Rotation,
            (CheckKind::Rotation, Some(_)) => {
                return Err(format!(
                    "the secrets check of {rule} sets exempt, which only a records check takes"
                ));
            }
        };
        Ok(Self {
            rule: rule.clone(),
            check,
        })
    }

    /// Returns the rule's id within its group.
    #[must_use]
    pub fn rule(&self) -> &str {
        &self.rule
    }

    /// Judges the check in the repository at `root`, which standards.toml
    /// names `repository`, and returns a line for each fault, none when
    /// the check passes, or the `not_run` outcome. The records check reads
    /// every workflow in the checkout that git does not ignore; the
    /// rotation check counts only a `rotate` file in git's index, so a
    /// script that was never added fails.
    fn judge(&self, root: &Path, repository: &str) -> Result<Vec<String>, Outcome> {
        let not_run = |reason: &str, message: String| Outcome::NotRun {
            code: Code::trew("secrets", reason),
            message,
        };
        let unlisted = || {
            not_run(
                "unlisted",
                "git could not list the repository's files, so no workflow was read; run trew in a git checkout".to_owned(),
            )
        };
        let present = |listed: BTreeSet<std::path::PathBuf>| -> BTreeSet<String> {
            listed
                .into_iter()
                .filter(|file| !crate::files::is_gone(&root.join(file)))
                .filter_map(|file| file.to_str().map(str::to_owned))
                .collect()
        };
        let records = record::read(root).map_err(|message| not_run("unreadable", message))?;
        let lines = match &self.check {
            Check::Records { exempt } => {
                let listed = crate::git::files_under(root).ok_or_else(unlisted)?;
                let uses = uses::read(root, &present(listed))
                    .map_err(|message| not_run("unreadable", message))?;
                record::record_faults(records.as_ref(), &uses, exempt, repository)
            }
            Check::Rotation => {
                let committed = present(crate::git::files_committed(root).ok_or_else(unlisted)?);
                records
                    .map(|records| records.rotation_faults(&committed))
                    .unwrap_or_default()
            }
        };
        Ok(named(lines))
    }
}
