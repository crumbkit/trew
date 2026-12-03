//! The serde types of standards.toml, and the parse that names the line of
//! the first thing it refuses.

use std::path::Path;

use serde::Deserialize;
use toml::Spanned;

use super::{STANDARDS_SCHEMA, StandardsError};

/// standards.toml, as a person writes it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct File {
    /// `trew/standards/v1`.
    pub(super) schema: Spanned<String>,
    /// The repository's name, such as `acme/widgets`.
    pub(super) repository: Spanned<String>,
    /// The standards set, such as `acme/standards`.
    pub(super) set: Spanned<String>,
    /// Each adopted file.
    #[serde(default)]
    pub(super) adopt: Vec<Spanned<Adopt>>,
    /// Each rule written here.
    #[serde(default)]
    pub(super) rule: Vec<Spanned<RuleEntry>>,
    /// Each import, read by hand because its keys depend on its kind.
    #[serde(default)]
    pub(super) import: Vec<Spanned<toml::Table>>,
    /// Each review of an adopted rule.
    #[serde(default)]
    pub(super) review: Vec<Spanned<ReviewEntry>>,
    /// The layout section, which v1 refuses.
    #[serde(default)]
    pub(super) layout: Option<Spanned<toml::Value>>,
}

/// One `[[adopt]]` entry.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Adopt {
    /// The adopted file, from the repository's root.
    pub(super) file: String,
}

/// One `[[rule]]` entry.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RuleEntry {
    /// The rule's id.
    pub(super) id: Spanned<String>,
    /// What the rule requires.
    pub(super) text: String,
    /// The rule's check: a shell command, `review`, or a table with `kind`.
    pub(super) check: Spanned<toml::Value>,
    /// The most days a review stays in date.
    #[serde(default)]
    pub(super) max_age_days: Option<u32>,
    /// The command's timeout in seconds.
    #[serde(default)]
    pub(super) timeout_s: Option<i64>,
    /// The newest review.
    #[serde(default)]
    pub(super) reviewed: Option<Spanned<ReviewedEntry>>,
}

/// A rule's `reviewed = { by, on }`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ReviewedEntry {
    /// Who reviewed the rule.
    pub(super) by: String,
    /// The day of the review.
    pub(super) on: toml::value::Datetime,
}

/// One `[[review]]` entry.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ReviewEntry {
    /// The adopted rule's full name, such as `rust-standards/BASE-50`.
    pub(super) rule: String,
    /// Who reviewed the rule.
    pub(super) by: String,
    /// The day of the review.
    pub(super) on: toml::value::Datetime,
    /// The most days the review stays in date.
    #[serde(default)]
    pub(super) max_age_days: Option<u32>,
}

/// Parses `text`, the standards.toml at `name`.
pub(super) fn parse(text: &str, name: &Path) -> Result<File, StandardsError> {
    let file: File = toml::from_str(text).map_err(|error| {
        let line = error.span().map(|span| line_of(text, span.start));
        StandardsError::new("invalid", name, line, error.message().to_owned())
    })?;
    if file.schema.get_ref() != STANDARDS_SCHEMA {
        return Err(StandardsError::new(
            "invalid",
            name,
            Some(line_of(text, file.schema.span().start)),
            format!(
                "`schema` is {:?}, and trew reads {STANDARDS_SCHEMA}",
                file.schema.get_ref()
            ),
        ));
    }
    if let Some(layout) = &file.layout {
        return Err(StandardsError::new(
            "layout_unsupported",
            name,
            Some(line_of(text, layout.span().start)),
            "`[layout]` is not supported yet in trew/standards/v1; remove it".to_owned(),
        ));
    }
    for (key, value) in [("repository", &file.repository), ("set", &file.set)] {
        if !is_identity(value.get_ref()) {
            return Err(StandardsError::new(
                "invalid",
                name,
                Some(line_of(text, value.span().start)),
                format!(
                    "`{key}` is {:?}, and it must be an owner and a name in lowercase, such as acme/widgets",
                    value.get_ref()
                ),
            ));
        }
    }
    Ok(file)
}

/// Returns the line, from 1, of the byte at `offset` in `text`.
pub(super) fn line_of(text: &str, offset: usize) -> usize {
    text.get(..offset)
        .unwrap_or(text)
        .bytes()
        .filter(|byte| *byte == b'\n')
        .count()
        + 1
}

/// Returns the date of `datetime`, a TOML local date such as `2026-11-30`.
pub(super) fn date_of(datetime: &toml::value::Datetime) -> Option<jiff::civil::Date> {
    let date = datetime.date?;
    if datetime.time.is_some() || datetime.offset.is_some() {
        return None;
    }
    jiff::civil::Date::new(
        i16::try_from(date.year).ok()?,
        i8::try_from(date.month).ok()?,
        i8::try_from(date.day).ok()?,
    )
    .ok()
}

/// Returns true when `text` is an owner and a name in lowercase, such as
/// `acme/widgets`, the form the compliance page reads.
fn is_identity(text: &str) -> bool {
    let Some((owner, name)) = text.split_once('/') else {
        return false;
    };
    !owner.is_empty()
        && !name.is_empty()
        && owner
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        && name.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"._-".contains(&byte)
        })
}
