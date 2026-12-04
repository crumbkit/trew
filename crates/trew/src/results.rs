//! Reading `trew/results/v1` files, which a team's script writes with what
//! it found for each rule, into [`Supplied`] results.

use std::collections::BTreeSet;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use schemars::JsonSchema;
use serde::Deserialize;

use crate::rule::is_word;
use crate::{Code, Standards};

#[cfg(test)]
mod tests;

/// The `schema` a results file holds.
pub const RESULTS_SCHEMA: &str = "trew/results/v1";

/// The most bytes a results file may hold, 16 MiB. A larger file is
/// refused with `trew::results::too_large`.
pub const RESULTS_MAX_BYTES: u64 = 16 * 1024 * 1024;

/// The bytes past which `trew report` warns about a results file, 8 MiB.
/// The next step is one file per group.
pub const RESULTS_WARN_BYTES: u64 = 8 * 1024 * 1024;

/// A results file (`trew/results/v1`): what a team's script found for each
/// rule. trew turns it into the report and runs nothing.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "trew/results/v1")]
pub(crate) struct ResultsFile {
    /// `trew/results/v1`.
    #[schemars(extend("const" = "trew/results/v1"))]
    schema: String,
    /// What the script found for each rule.
    rules: Vec<ResultEntry>,
}

/// What a script found for one rule.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ResultEntry {
    /// The rule's full name, `<group>/<id>`: a rule that standards.toml or
    /// an adopted file declares, such as `local/readme`, or a rule of a
    /// `[[group]]`, such as `scan/secrets`.
    id: String,
    /// What the rule requires, for a rule of a `[[group]]`, which only the
    /// results file describes. A declared rule takes its text from
    /// standards.toml, so it gives none.
    #[serde(default)]
    text: Option<String>,
    /// What the script found: `pass`, `fail` or `not_run`.
    result: Word,
    /// For `fail`, what the script printed about the failure.
    #[serde(default)]
    output: Option<String>,
    /// For `not_run`, why, as a failure code such as
    /// `team::scans::timeout`.
    #[serde(default)]
    code: Option<String>,
    /// For `not_run`, what happened, as one sentence.
    #[serde(default)]
    message: Option<String>,
}

/// The `result` of a rule in a results file.
#[derive(Clone, Copy, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum Word {
    /// The rule is met. The report says `within`.
    Pass,
    /// The rule is not met. The report says `over`.
    Fail,
    /// The script could not judge the rule. The report says `unreadable`.
    NotRun,
}

/// What a script found for one rule.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Outcome {
    /// The rule is met.
    Pass,
    /// The rule is not met.
    Fail {
        /// What the script printed about the failure, if anything.
        output: String,
    },
    /// The script could not judge the rule.
    NotRun {
        /// Why, as a failure code.
        code: Code,
        /// What happened, as one sentence.
        message: String,
    },
}

/// One rule's result from a results file.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Found {
    /// The rule's group.
    pub group: String,
    /// The rule's id within its group.
    pub id: String,
    /// What the rule requires, for a rule of a `[[group]]`.
    pub text: Option<String>,
    /// What the script found.
    pub outcome: Outcome,
}

/// A results file larger than [`RESULTS_WARN_BYTES`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct LargeFile {
    /// The file, as it was given.
    pub file: PathBuf,
    /// Its size in bytes.
    pub bytes: u64,
}

/// Every result that the results files supply.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Supplied {
    /// Each rule's result, in the order of the files and their entries.
    pub found: Vec<Found>,
    /// Each file past [`RESULTS_WARN_BYTES`], which `trew report` warns
    /// about.
    pub large: Vec<LargeFile>,
}

/// Why a results file is refused. No report is written.
#[derive(Debug)]
#[non_exhaustive]
pub struct ResultsError {
    /// Why, such as `trew::results::unknown_id`.
    pub code: Code,
    /// The file, as it was given.
    pub file: PathBuf,
    /// What is wrong, as one sentence.
    pub message: String,
}

impl fmt::Display for ResultsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.file.display(), self.message)
    }
}

impl std::error::Error for ResultsError {}

impl Found {
    /// Returns the rule's full name, `<group>/<id>`.
    #[must_use]
    pub fn name(&self) -> String {
        format!("{}/{}", self.group, self.id)
    }
}

/// Reads each results file in `files`, relative to `dir`, against the rules
/// and groups that `standards` declares.
///
/// # Errors
///
/// Returns a [`ResultsError`] with the code `trew::results::<reason>`:
/// `unreadable` when a file cannot be read; `too_large` when it holds more
/// than [`RESULTS_MAX_BYTES`]; `invalid` when it is not JSON, breaks the
/// schema, gives `text` for a declared rule or none for a group's rule, or
/// gives a code that is not a failure code; `unknown_id` for a rule that
/// standards.toml neither declares nor puts in a `[[group]]`; and
/// `duplicate_id` for a rule given twice, in one file or across files.
pub fn read_results(
    dir: &Path,
    files: &[PathBuf],
    standards: &Standards,
) -> Result<Supplied, ResultsError> {
    let mut supplied = Supplied::default();
    let mut seen = BTreeSet::new();
    for file in files {
        let refused = |reason: &str, message: String| ResultsError {
            code: Code::trew("results", reason),
            file: file.clone(),
            message,
        };
        let path = dir.join(file);
        let bytes =
            crate::files::size(&path).map_err(|error| refused("unreadable", unreadable(&error)))?;
        if bytes > RESULTS_MAX_BYTES {
            return Err(refused(
                "too_large",
                format!(
                    "the file holds {bytes} bytes, more than the {RESULTS_MAX_BYTES} a results file may hold; write one file per group"
                ),
            ));
        }
        if bytes > RESULTS_WARN_BYTES {
            supplied.large.push(LargeFile {
                file: file.clone(),
                bytes,
            });
        }
        let content = crate::files::read_bytes(&path)
            .map_err(|error| refused("unreadable", unreadable(&error)))?;
        let parsed: ResultsFile = serde_json::from_slice(&content).map_err(|error| {
            refused(
                "invalid",
                format!("the file is not a {RESULTS_SCHEMA} document: {error}"),
            )
        })?;
        if parsed.schema != RESULTS_SCHEMA {
            return Err(refused(
                "invalid",
                format!(
                    "`schema` is {:?}, and trew reads {RESULTS_SCHEMA}",
                    parsed.schema
                ),
            ));
        }
        for entry in parsed.rules {
            let found =
                found(entry, standards).map_err(|(reason, message)| refused(reason, message))?;
            if !seen.insert(found.name()) {
                return Err(refused(
                    "duplicate_id",
                    format!(
                        "the rule {} is given twice; give each rule one result across every results file",
                        found.name()
                    ),
                ));
            }
            supplied.found.push(found);
        }
    }
    Ok(supplied)
}

/// Returns the sentence of a file that cannot be read.
fn unreadable(error: &io::Error) -> String {
    format!("the file cannot be read: {error}")
}

/// Returns the result that `entry` gives, or the reason and the sentence
/// that refuse it.
fn found(entry: ResultEntry, standards: &Standards) -> Result<Found, (&'static str, String)> {
    let Some((group, id)) = entry
        .id
        .split_once('/')
        .filter(|(group, id)| is_word(group) && is_word(id))
    else {
        return Err((
            "invalid",
            format!(
                "the id {:?} is not a rule's full name, `<group>/<id>`, such as local/readme",
                entry.id
            ),
        ));
    };
    if standards.rule(&entry.id).is_some() {
        if entry.text.is_some() {
            return Err((
                "invalid",
                format!(
                    "the rule {} is declared in standards.toml, which gives its text; remove `text`",
                    entry.id
                ),
            ));
        }
    } else if standards.group(group).is_some_and(|group| group.supplied) {
        if entry
            .text
            .as_deref()
            .is_none_or(|text| text.trim().is_empty())
        {
            return Err((
                "invalid",
                format!(
                    "the rule {} is in the group {group}, whose rules the results file describes; give its `text`",
                    entry.id
                ),
            ));
        }
    } else {
        return Err((
            "unknown_id",
            format!(
                "standards.toml declares no rule {} and no [[group]] named {group}; name a rule as `trew list` prints it",
                entry.id
            ),
        ));
    }
    let outcome = match entry.result {
        Word::Pass => Outcome::Pass,
        Word::Fail => Outcome::Fail {
            output: entry.output.unwrap_or_default(),
        },
        Word::NotRun => Outcome::NotRun {
            code: match entry.code {
                Some(code) => Code::new(code).map_err(|error| ("invalid", error.to_string()))?,
                None => Code::trew("results", "not_run"),
            },
            message: entry
                .message
                .unwrap_or_else(|| "the script could not judge the rule".to_owned()),
        },
    };
    Ok(Found {
        group: group.to_owned(),
        id: id.to_owned(),
        text: entry.text,
        outcome,
    })
}
