//! One entry of a results file: its serde types, which also describe its
//! JSON Schema, and the checks that turn it into a [`Found`].

use schemars::JsonSchema;
use serde::Deserialize;

use crate::rule::is_word;
use crate::{Code, Found, Outcome, Standards};

/// What a script found for one rule. A blank or `null` `text`, `output`,
/// `code` or `message` counts as absent, so the schema allows one with any
/// result. Blank means only spaces, tabs and line breaks.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(extend("allOf" = [
    {
        "if": {"required": ["result"], "properties": {"result": {"not": {"const": "fail"}}}},
        "then": {"properties": {"output": {"pattern": "^[ \\t\\r\\n]*$"}}}
    },
    {
        "if": {"required": ["result"], "properties": {"result": {"not": {"const": "not_run"}}}},
        "then": {"properties": {
            "code": {"pattern": "^[ \\t\\r\\n]*$"},
            "message": {"pattern": "^[ \\t\\r\\n]*$"}
        }}
    }
]))]
pub(crate) struct ResultEntry {
    /// The rule's full name, `<group>/<id>`: a rule that standards.toml or
    /// an adopted file declares, such as `local/readme`, or a rule of a
    /// `[[group]]`, such as `scan/secrets`. For a case of a `[[suite]]`, it
    /// is `<suite>/<case>`, such as `gates/lane`.
    id: String,
    /// What the rule requires, for a rule of a `[[group]]`, which only the
    /// results file describes. A declared rule takes its text from
    /// standards.toml, and a suite's case has none, so each gives none or a
    /// blank one. Blank means only spaces, tabs and line breaks.
    #[serde(default)]
    text: Option<String>,
    /// What the script found: `pass`, `fail` or `not_run`.
    result: Word,
    /// For `fail` only, what the script printed about the failure. A
    /// blank value, only spaces, tabs and line breaks, counts as absent.
    #[serde(default)]
    output: Option<String>,
    /// For `not_run` only, why, as a failure code such as
    /// `team::scans::timeout`. A blank value, only spaces, tabs and line
    /// breaks, counts as absent.
    #[serde(default)]
    code: Option<String>,
    /// For `not_run` only, what happened, as one sentence. A blank value,
    /// only spaces, tabs and line breaks, counts as absent.
    #[serde(default)]
    message: Option<String>,
}

/// The `result` of a rule in a results file.
#[derive(Clone, Copy, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum Word {
    /// The rule is met. The report says `within`.
    Pass,
    /// The rule is not met. The report says `over`.
    Fail,
    /// The script could not judge the rule. The report says `unreadable`.
    NotRun,
}

/// Returns whether `value` holds only spaces, tabs and line breaks, the
/// same set as the schema's `^[ \t\r\n]*$`.
fn is_blank(value: &str) -> bool {
    value.trim_matches([' ', '\t', '\r', '\n']).is_empty()
}

/// Returns the result that `entry` gives, or the reason and the sentence
/// that refuse it.
pub(super) fn found(
    mut entry: ResultEntry,
    standards: &Standards,
) -> Result<Found, (&'static str, String)> {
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
    // A blank field counts as absent, so a script that writes every field
    // for every entry, empty where it has nothing to say, is read.
    let given = |value: Option<String>| value.filter(|value| !is_blank(value));
    entry.text = given(entry.text);
    entry.output = given(entry.output);
    entry.code = given(entry.code);
    entry.message = given(entry.message);
    check_declared(&entry, group, id, standards)?;
    let fields = [
        (&entry.output, Word::Fail, "output", "fail"),
        (&entry.code, Word::NotRun, "code", "not_run"),
        (&entry.message, Word::NotRun, "message", "not_run"),
    ];
    let stray = fields
        .into_iter()
        .find(|(value, takes, ..)| value.is_some() && entry.result != *takes);
    if let Some((_, _, field, word)) = stray {
        let message = format!(
            "the {} {} gives `{field}`, which only `{word}` takes; remove it",
            noun(standards, group),
            entry.id
        );
        return Err(("invalid", message));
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
    Ok(Found::new(group, id, entry.text, outcome))
}

/// Refuses `entry`, the result of `group/id`, unless `standards` declares
/// the rule, its supplied group or the suite's case, or when its `text`
/// does not fit: only a rule of a supplied group has one.
fn check_declared(
    entry: &ResultEntry,
    group: &str,
    id: &str,
    standards: &Standards,
) -> Result<(), (&'static str, String)> {
    if let Some(rule) = standards.rule(&entry.id) {
        if let Some(pin) = rule.pins.first() {
            return Err((
                "duplicate_id",
                format!(
                    "the rule {} has a version pin in {}, which trew report judges itself; remove the rule from the results file",
                    entry.id,
                    pin.file().display()
                ),
            ));
        }
        if let Some(limit) = &rule.limit {
            return Err((
                "duplicate_id",
                format!(
                    "the rule {} has a word limit for {}, which trew report judges itself; remove the rule from the results file",
                    entry.id,
                    limit.files()
                ),
            ));
        }
        if rule.dependabot.is_some() {
            return Err((
                "duplicate_id",
                format!(
                    "the rule {} has a Dependabot check, which trew report judges itself; remove the rule from the results file",
                    entry.id
                ),
            ));
        }
        if rule.secrets.is_some() {
            return Err((
                "duplicate_id",
                format!(
                    "the rule {} has a secrets check, which trew report judges itself; remove the rule from the results file",
                    entry.id
                ),
            ));
        }
        if entry.text.is_some() {
            return Err((
                "invalid",
                format!(
                    "the rule {} is declared in standards.toml, which gives its text; remove `text`",
                    entry.id
                ),
            ));
        }
    } else if let Some(suite) = standards.suite(group) {
        if !suite.cases.iter().any(|case| case == id) {
            return Err((
                "unknown_id",
                format!(
                    "the suite {group} has no case {id}; list it in the suite's `cases` in standards.toml, or name one of {}",
                    suite.cases.join(", ")
                ),
            ));
        }
        if entry.text.is_some() {
            return Err((
                "invalid",
                format!(
                    "{} is a case of a suite, which has no text; remove `text`",
                    entry.id
                ),
            ));
        }
    } else if standards.group(group).is_some_and(|group| group.supplied) {
        if entry.text.is_none() {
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
                "standards.toml declares no rule {} and no [[group]] or [[suite]] named {group}; name a rule as `trew list` prints it",
                entry.id
            ),
        ));
    }
    Ok(())
}

/// Returns what a result of `group` judges, for a message: `case` when
/// `group` is a suite, and otherwise `rule`.
pub(super) fn noun(standards: &Standards, group: &str) -> &'static str {
    if standards.suite(group).is_some() {
        "case"
    } else {
        "rule"
    }
}
