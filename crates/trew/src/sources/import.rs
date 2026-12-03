//! The `command` rule source, which runs a command that prints
//! `trew/results/v1` and reads the rules it names.

use std::collections::BTreeSet;

use serde::Deserialize;

use crate::checks::{output_tail, timeout_of};
use crate::process::{self, Ended};
use crate::rule::is_word;
use crate::{
    Code, ExtensionError, Import, Outcome, ReviewState, RuleSource, SourceContext, SourcedRule,
};

#[cfg(test)]
mod tests;

/// The `schema` of the document an import prints.
pub const RESULTS_SCHEMA: &str = "trew/results/v1";

/// Runs an import's `command` with `sh -c` from the repository's root and
/// reads the `trew/results/v1` document it prints on standard output:
///
/// ```json
/// {"schema": "trew/results/v1", "rules": [
///   {"id": "no-secrets", "text": "No secret is committed.", "result": "pass"},
///   {"id": "licences", "text": "Every licence is allowed.", "result": "fail", "output": "GPL-3.0 in foo"}
/// ]}
/// ```
///
/// `result` is `pass`, `fail`, `not_run`, `current`, `stale` or `never`. A
/// `fail` may give `output`, and a `not_run` may give `code` and `message`.
/// The import is refused when the command cannot start, exits with another
/// code than 0, outlives `timeout_s`, prints more than 1 MiB, prints
/// something that is not such a document, or names one id twice.
#[derive(Clone, Copy, Debug, Default)]
pub struct CommandImport;

/// The document an import prints.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ResultsFile {
    /// `trew/results/v1`.
    schema: String,
    /// Each rule and what the scanner found.
    rules: Vec<ResultEntry>,
}

/// One rule of an import's document.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ResultEntry {
    /// The rule's id within the import.
    id: String,
    /// What the rule requires.
    text: String,
    /// What the scanner found.
    result: ResultWord,
    /// What a failed rule printed.
    #[serde(default)]
    output: Option<String>,
    /// Why a rule did not run, as a failure code.
    #[serde(default)]
    code: Option<String>,
    /// What happened to a rule that did not run.
    #[serde(default)]
    message: Option<String>,
}

/// The `result` of a rule in an import's document.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ResultWord {
    /// The rule passed.
    Pass,
    /// The rule failed.
    Fail,
    /// The rule could not be judged.
    NotRun,
    /// A review is in date.
    Current,
    /// A review is out of date.
    Stale,
    /// No review is recorded.
    Never,
}

impl RuleSource for CommandImport {
    fn kind(&self) -> &str {
        "command"
    }

    fn validate(&self, params: &toml::Table) -> Result<(), String> {
        for (key, value) in params {
            match (key.as_str(), value) {
                ("command", toml::Value::String(command)) if !command.trim().is_empty() => {}
                ("command", _) => return Err("`command` must be a shell command".to_owned()),
                ("timeout_s", toml::Value::Integer(seconds)) if *seconds > 0 => {}
                ("timeout_s", _) => {
                    return Err("`timeout_s` must be a whole number of seconds above 0".to_owned());
                }
                (other, _) => return Err(format!("a command import has no key `{other}`")),
            }
        }
        if params.contains_key("command") {
            Ok(())
        } else {
            Err("a command import needs `command`".to_owned())
        }
    }

    fn collect(
        &self,
        import: &Import,
        context: &SourceContext<'_>,
    ) -> Result<Vec<SourcedRule>, ExtensionError> {
        let script = import
            .params
            .get("command")
            .and_then(toml::Value::as_str)
            .unwrap_or_default();
        let timeout = timeout_of(&import.params, context.default_timeout);
        match process::shell(context.root, script, timeout) {
            Ended::Exited {
                code: Some(0),
                stdout,
                ..
            } => parse(&stdout),
            Ended::Exited { code, stderr, .. } => {
                let ended = code.map_or_else(
                    || "was ended by a signal".to_owned(),
                    |code| format!("exited with {code}"),
                );
                let tail = output_tail(&String::from_utf8_lossy(&stderr), 5);
                let message = if tail.is_empty() {
                    format!("the import's command {ended}")
                } else {
                    format!("the import's command {ended}: {tail}")
                };
                Err(refused("failed", message))
            }
            Ended::TimedOut => Err(refused(
                "timeout",
                format!(
                    "the import's command ran for longer than {} seconds and was stopped",
                    timeout.as_secs()
                ),
            )),
            Ended::OverLimit => Err(refused(
                "output_limit",
                format!(
                    "the import's command printed more than {} bytes on one stream and was stopped",
                    process::OUTPUT_LIMIT
                ),
            )),
            Ended::NotStarted(error) | Ended::Failed(error) => Err(refused(
                "not_started",
                format!("the import's command could not start: {error}"),
            )),
        }
    }
}

/// Returns an import error with the code `trew::imports::<reason>`.
fn refused(reason: &str, message: String) -> ExtensionError {
    ExtensionError::new(Code::trew("imports", reason), message)
}

/// Reads an import's standard output into its rules.
fn parse(stdout: &[u8]) -> Result<Vec<SourcedRule>, ExtensionError> {
    let file: ResultsFile = serde_json::from_slice(stdout).map_err(|error| {
        refused(
            "invalid",
            format!("the import's command printed no {RESULTS_SCHEMA} document: {error}"),
        )
    })?;
    if file.schema != RESULTS_SCHEMA {
        return Err(refused(
            "invalid",
            format!(
                "the import's document has the schema {:?}, and trew reads {RESULTS_SCHEMA}",
                file.schema
            ),
        ));
    }
    let mut seen = BTreeSet::new();
    file.rules
        .into_iter()
        .map(|entry| {
            if !is_word(&entry.id) {
                return Err(refused(
                    "invalid",
                    format!(
                        "the import names the rule {:?}, and an id is letters, digits, `.`, `_` and `-`",
                        entry.id
                    ),
                ));
            }
            if !seen.insert(entry.id.clone()) {
                return Err(refused(
                    "duplicate_id",
                    format!("the import names the rule {} twice", entry.id),
                ));
            }
            let outcome = outcome(&entry)?;
            Ok(SourcedRule::new(entry.id, entry.text, outcome))
        })
        .collect()
}

/// Returns the outcome that `entry` gives.
fn outcome(entry: &ResultEntry) -> Result<Outcome, ExtensionError> {
    Ok(match entry.result {
        ResultWord::Pass => Outcome::Pass,
        ResultWord::Fail => Outcome::Fail {
            output: entry.output.clone().unwrap_or_default(),
        },
        ResultWord::NotRun => Outcome::NotRun {
            code: match &entry.code {
                Some(code) => Code::new(code.clone())
                    .map_err(|error| refused("invalid", error.to_string()))?,
                None => Code::trew("imports", "not_run"),
            },
            message: entry
                .message
                .clone()
                .unwrap_or_else(|| "the scanner could not judge the rule".to_owned()),
        },
        ResultWord::Current => Outcome::Review(ReviewState::Current),
        ResultWord::Stale => Outcome::Review(ReviewState::Stale),
        ResultWord::Never => Outcome::Review(ReviewState::Never),
    })
}
