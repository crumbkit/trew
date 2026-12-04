//! Reading the `[[rule]]`, `[[import]]` and `[[review]]` entries of
//! standards.toml.

use std::collections::BTreeSet;
use std::path::Path;

use toml::Spanned;

use super::file::{File, ReviewedEntry, RuleEntry, date_of, line_of};
use super::{LOCAL_GROUP, RESERVED_GROUP, STANDARDS_FILE, StandardsError};
use crate::rule::{DEFAULT_MAX_AGE_DAYS, Recorded, is_word};
use crate::{Check, Import, Registry, Reviewed, Rule};

/// Returns the error `trew::standards::<reason>` at the byte `offset` of
/// `text`.
fn at(text: &str, offset: usize, reason: &str, message: String) -> StandardsError {
    StandardsError::new(
        reason,
        Path::new(STANDARDS_FILE),
        Some(line_of(text, offset)),
        message,
    )
}

/// Returns the rules that `file` writes itself, in the group `local`.
pub(super) fn rules(
    file: &File,
    text: &str,
    registry: &Registry,
) -> Result<Vec<Rule>, StandardsError> {
    let mut ids = BTreeSet::new();
    file.rule
        .iter()
        .map(|entry| {
            let rule = entry.get_ref();
            let start = rule.id.span().start;
            let id = rule.id.get_ref();
            if !is_word(id) {
                return Err(at(
                    text,
                    start,
                    "invalid",
                    format!("the rule id {id:?} is not letters, digits, `.`, `_` and `-`"),
                ));
            }
            if !ids.insert(id.clone()) {
                return Err(at(
                    text,
                    start,
                    "duplicate_id",
                    format!("the rule id {id} is given twice"),
                ));
            }
            local_rule(rule, text, registry)
        })
        .collect()
}

/// Returns the rule of one `[[rule]]` entry.
fn local_rule(entry: &RuleEntry, text: &str, registry: &Registry) -> Result<Rule, StandardsError> {
    let start = entry.check.span().start;
    let mut check = match entry.check.get_ref() {
        toml::Value::String(word) if word == "review" => Check::review(),
        toml::Value::String(command) if !command.trim().is_empty() => Check::command(command),
        toml::Value::Table(table) => {
            let mut params = table.clone();
            let kind = match params.remove("kind") {
                Some(toml::Value::String(kind)) => kind,
                _ => {
                    return Err(at(
                        text,
                        start,
                        "invalid",
                        "a check table needs `kind`, the name of its check kind".to_owned(),
                    ));
                }
            };
            Check { kind, params }
        }
        toml::Value::String(_)
        | toml::Value::Integer(_)
        | toml::Value::Float(_)
        | toml::Value::Boolean(_)
        | toml::Value::Datetime(_)
        | toml::Value::Array(_) => {
            return Err(at(
                text,
                start,
                "invalid",
                "`check` is a shell command, \"review\", or a table with `kind`".to_owned(),
            ));
        }
    };
    if let Some(seconds) = entry.timeout_s
        && check.kind == "command"
        && !check.params.contains_key("timeout_s")
    {
        check = check.param("timeout_s", seconds);
    }
    let kind = registry.find_check(&check.kind).ok_or_else(|| {
        at(
            text,
            start,
            "unknown_kind",
            format!(
                "the check kind {:?} is not one this trew knows: {}",
                check.kind,
                registry.check_names().join(", ")
            ),
        )
    })?;
    kind.validate(&check.params)
        .map_err(|message| at(text, start, "invalid", message))?;
    let mut rule =
        Rule::new(LOCAL_GROUP, entry.id.get_ref().clone(), entry.text.clone()).check(check);
    rule.review.recorded = Recorded::Inline;
    rule.review.max_age_days = entry.max_age_days.unwrap_or(DEFAULT_MAX_AGE_DAYS);
    rule.review.reviewed = entry
        .reviewed
        .as_ref()
        .map(|reviewed| reviewed_of(reviewed, text))
        .transpose()?;
    Ok(rule)
}

/// Returns the review that `reviewed` records.
fn reviewed_of(reviewed: &Spanned<ReviewedEntry>, text: &str) -> Result<Reviewed, StandardsError> {
    let entry = reviewed.get_ref();
    let on = date_of(&entry.on).ok_or_else(|| {
        at(
            text,
            reviewed.span().start,
            "invalid",
            "`on` is a date such as 2026-11-30".to_owned(),
        )
    })?;
    Ok(Reviewed::new(entry.by.clone(), on))
}

/// Returns the imports of `file`. An import's name is a word that no other
/// import, adopted standard or `local` has, and is not `groups`.
pub(super) fn imports(
    file: &File,
    text: &str,
    registry: &Registry,
    groups: &[String],
) -> Result<Vec<Import>, StandardsError> {
    let mut names: BTreeSet<String> = groups.iter().cloned().collect();
    names.insert(LOCAL_GROUP.to_owned());
    file.import
        .iter()
        .map(|entry| {
            let start = entry.span().start;
            let mut params = entry.get_ref().clone();
            let name = match params.remove("name") {
                Some(toml::Value::String(name)) if is_word(&name) => name,
                _ => {
                    return Err(at(
                        text,
                        start,
                        "invalid",
                        "an import needs `name`, of letters, digits, `.`, `_` and `-`".to_owned(),
                    ));
                }
            };
            if name == RESERVED_GROUP {
                return Err(at(
                    text,
                    start,
                    "invalid",
                    format!(
                        "an import cannot be named {RESERVED_GROUP}, because the report names each group /rules/groups/<name>; choose another name"
                    ),
                ));
            }
            if !names.insert(name.clone()) {
                return Err(at(
                    text,
                    start,
                    "duplicate_id",
                    format!("the import name {name} is taken by another import or group"),
                ));
            }
            let kind = match params.remove("kind") {
                None => "command".to_owned(),
                Some(toml::Value::String(kind)) => kind,
                Some(_) => {
                    return Err(at(text, start, "invalid", "`kind` is a string".to_owned()));
                }
            };
            let source = registry.find_source(&kind).ok_or_else(|| {
                at(
                    text,
                    start,
                    "unknown_source",
                    format!("the import kind {kind:?} is not one this trew knows"),
                )
            })?;
            source
                .validate(&params)
                .map_err(|message| at(text, start, "invalid", message))?;
            let mut import = Import::new(name, kind);
            import.params = params;
            Ok(import)
        })
        .collect()
}

/// Gives each adopted rule in `rules` the newest `[[review]]` that names
/// it.
pub(super) fn apply_reviews(
    file: &File,
    text: &str,
    rules: &mut [Rule],
) -> Result<(), StandardsError> {
    for entry in &file.review {
        let start = entry.span().start;
        let review = entry.get_ref();
        let Some(rule) = rules.iter_mut().find(|rule| rule.name() == review.rule) else {
            return Err(at(
                text,
                start,
                "invalid",
                format!(
                    "the review names {}, which no adopted file declares; a rule written here records `reviewed` itself",
                    review.rule
                ),
            ));
        };
        let on = date_of(&review.on).ok_or_else(|| {
            at(
                text,
                start,
                "invalid",
                "`on` is a date such as 2026-11-30".to_owned(),
            )
        })?;
        if rule
            .review
            .reviewed
            .as_ref()
            .is_none_or(|newest| newest.on < on)
        {
            rule.review.reviewed = Some(Reviewed::new(review.by.clone(), on));
            if let Some(days) = review.max_age_days {
                rule.review.max_age_days = days;
            }
        }
    }
    Ok(())
}
