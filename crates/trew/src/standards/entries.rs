//! Reading the `[[rule]]`, `[[group]]` and `[[review]]` entries of
//! standards.toml.

use std::collections::BTreeSet;
use std::path::Path;

use toml::Spanned;

use super::concern::shared_group;
use super::file::{File, ReviewedEntry, date_of, line_of};
use super::{LOCAL_GROUP, RESERVED_GROUP, STANDARDS_FILE, StandardsError, StandardsWarning};
use crate::rule::{DEFAULT_MAX_AGE_DAYS, MAX_AGE_DAYS_CAP, is_word};
use crate::{Group, Reviewed, Rule};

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

/// Returns `days`, refusing 0 and more than [`MAX_AGE_DAYS_CAP`], at the
/// byte `offset` of `text`.
fn max_age(days: Option<u32>, text: &str, offset: usize) -> Result<u32, StandardsError> {
    match days {
        None => Ok(DEFAULT_MAX_AGE_DAYS),
        Some(days @ 1..=MAX_AGE_DAYS_CAP) => Ok(days),
        Some(days) => Err(at(
            text,
            offset,
            "invalid",
            format!(
                "`max_age_days` is {days}, and it must be a whole number of days from 1 to {MAX_AGE_DAYS_CAP}"
            ),
        )),
    }
}

/// Returns the rules that `file` writes itself, in the group `local`.
pub(super) fn rules(file: &File, text: &str) -> Result<Vec<Rule>, StandardsError> {
    let mut ids = BTreeSet::new();
    file.rule
        .iter()
        .map(|entry| {
            let start = entry.span().start;
            let entry = entry.get_ref();
            let id = entry.id.get_ref();
            let id_start = entry.id.span().start;
            if !is_word(id) {
                return Err(at(
                    text,
                    id_start,
                    "invalid",
                    format!("the rule id {id:?} is not letters, digits, `.`, `_` and `-`"),
                ));
            }
            if !ids.insert(id.clone()) {
                return Err(at(
                    text,
                    id_start,
                    "duplicate_id",
                    format!("the rule id {id} is given twice"),
                ));
            }
            if entry.check.trim().is_empty() {
                return Err(at(
                    text,
                    start,
                    "invalid",
                    format!("the rule {id} has an empty `check`; say how the rule is checked"),
                ));
            }
            let mut rule = Rule::new(
                LOCAL_GROUP,
                id.clone(),
                entry.text.clone(),
                entry.check.clone(),
            );
            rule.max_age_days = max_age(entry.max_age_days, text, start)?;
            rule.reviews = entry
                .reviewed
                .as_ref()
                .map(|reviewed| reviewed_of(reviewed, text))
                .transpose()?
                .into_iter()
                .collect();
            Ok(rule)
        })
        .collect()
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

/// Returns the groups that `file` declares with `[[group]]`. A group's
/// name is a word that no other group, adopted standard or `local` has,
/// and is not `groups`. A group named with a shared concern group's id is
/// that group and takes its title; a different `title` adds a warning to
/// `warnings`.
pub(super) fn groups(
    file: &File,
    text: &str,
    adopted: &[String],
    warnings: &mut Vec<StandardsWarning>,
) -> Result<Vec<Group>, StandardsError> {
    let mut names: BTreeSet<String> = adopted.iter().cloned().collect();
    file.group
        .iter()
        .map(|entry| {
            let entry = entry.get_ref();
            let start = entry.name.span().start;
            let name = entry.name.get_ref();
            if !is_word(name) || name == RESERVED_GROUP || name == LOCAL_GROUP {
                return Err(at(
                    text,
                    start,
                    "invalid",
                    format!(
                        "the group name {name:?} must be letters, digits, `.`, `_` and `-`, and neither {LOCAL_GROUP}, which the repository's own rules use, nor {RESERVED_GROUP}, because the report names each group /rules/groups/<name>"
                    ),
                ));
            }
            if !names.insert(name.clone()) {
                return Err(at(
                    text,
                    start,
                    "duplicate_id",
                    format!("the group name {name} is taken by another group or an adopted standard"),
                ));
            }
            let title = match (shared_group(name), &entry.title) {
                (Some(shared), Some(title)) if *title != shared.title => {
                    warnings.push(StandardsWarning::new(
                        "group_title",
                        line_of(text, start),
                        format!(
                            "the group {name} is the shared concern group titled {:?}, so trew uses that title and not {title:?}; remove `title`, or give the group a name of its own",
                            shared.title
                        ),
                    ));
                    shared.title.clone()
                }
                (Some(shared), _) => shared.title.clone(),
                (None, title) => title.clone().unwrap_or_else(|| name.clone()),
            };
            Ok(Group::new(name.clone(), title, true))
        })
        .collect()
}

/// Adds each `[[review]]` to the reviews of the rule it names, in the
/// order of the entries. [`Rule::newest_review`] picks the newest.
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
                "unknown_rule",
                format!(
                    "the review names {}, which standards.toml and its adopted files do not declare; name a rule as `trew list` prints it",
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
        let mut reviewed = Reviewed::new(review.by.clone(), on);
        reviewed.max_age_days = review
            .max_age_days
            .map(|days| max_age(Some(days), text, start))
            .transpose()?;
        rule.reviews.push(reviewed);
    }
    Ok(())
}
