//! Reading the files that standards.toml adopts, each with the format its
//! `schema` names.

use std::collections::BTreeSet;
use std::io;
use std::path::{Component, Path};

use super::file::{File, line_of};
use super::{LOCAL_GROUP, RESERVED_GROUP, StandardsError};
use crate::rule::is_word;
use crate::{AdoptedFile, Registry, Rule};

/// The rules of every adopted file and their groups, in `[[adopt]]` order.
pub(super) struct Adopted {
    /// Every adopted rule.
    pub(super) rules: Vec<Rule>,
    /// Each group, once, in the order its first rule came.
    pub(super) groups: Vec<String>,
}

/// Reads each file that `file`, the standards.toml whose text is `text`,
/// adopts.
pub(super) fn read_all(
    root: &Path,
    file: &File,
    text: &str,
    registry: &Registry,
) -> Result<Adopted, StandardsError> {
    let standards = Path::new(super::STANDARDS_FILE);
    let mut adopted = Adopted {
        rules: Vec::new(),
        groups: Vec::new(),
    };
    let mut names = BTreeSet::new();
    for entry in &file.adopt {
        let line = Some(line_of(text, entry.span().start));
        let path = Path::new(&entry.get_ref().file);
        let at =
            |reason: &str, message: String| StandardsError::new(reason, standards, line, message);
        let adopted_text = match read_inside(root, path) {
            Ok(text) => text,
            Err(Unread::Outside) => {
                return Err(at(
                    "adopted_outside",
                    format!(
                        "the adopted file {} is outside the repository; name a file under the repository's root, without `..`",
                        path.display()
                    ),
                ));
            }
            Err(Unread::Io(error)) if error.kind() == io::ErrorKind::NotFound => {
                return Err(at(
                    "adopted_missing",
                    format!("the adopted file {} does not exist", path.display()),
                ));
            }
            Err(Unread::Io(error)) => {
                return Err(at(
                    "unreadable",
                    format!(
                        "the adopted file {} cannot be read: {error}",
                        path.display()
                    ),
                ));
            }
        };
        let schema = schema_of(&adopted_text).ok_or_else(|| {
            at(
                "adopted_invalid",
                format!(
                    "the adopted file {} is not TOML with a top-level `schema` string",
                    path.display()
                ),
            )
        })?;
        let format = registry.find_format(&schema).ok_or_else(|| {
            at(
                "unknown_format",
                format!(
                    "the adopted file {} has the schema {schema:?}, which no format of this trew reads",
                    path.display()
                ),
            )
        })?;
        let rules = format
            .read(&AdoptedFile::new(path, &adopted_text))
            .map_err(|error| {
                let code = error.code.as_str();
                let message = if code == "trew::standards::adopted_invalid" {
                    error.message.clone()
                } else {
                    format!("{} ({code})", error.message)
                };
                at("adopted_invalid", message)
            })?;
        for rule in rules {
            check_rule(&rule, registry, &mut names).map_err(|(reason, message)| {
                at(reason, format!("{}: {message}", path.display()))
            })?;
            if !adopted.groups.contains(&rule.group) {
                adopted.groups.push(rule.group.clone());
            }
            adopted.rules.push(rule);
        }
    }
    Ok(adopted)
}

/// Why an adopted file was not read.
enum Unread {
    /// The path is absolute, has a `..` component, or resolves to a file
    /// outside the repository's root.
    Outside,
    /// The file could not be resolved or read.
    Io(io::Error),
}

/// Reads the file at `path` under `root`, refusing a path that leaves the
/// root. An adopted file names the commands trew runs, so it must be one
/// the repository's own authors wrote, never one beside the checkout.
fn read_inside(root: &Path, path: &Path) -> Result<String, Unread> {
    let lexically_inside = path
        .components()
        .all(|component| matches!(component, Component::Normal(_) | Component::CurDir));
    if !lexically_inside {
        return Err(Unread::Outside);
    }
    let file = root.join(path);
    // A link inside the repository may still point out of it, so the
    // file's resolved path must sit under the resolved root.
    let resolved_root = crate::files::canonical(root).map_err(Unread::Io)?;
    let resolved = crate::files::canonical(&file).map_err(Unread::Io)?;
    if !resolved.starts_with(&resolved_root) {
        return Err(Unread::Outside);
    }
    crate::files::read_text(&resolved).map_err(Unread::Io)
}

/// Checks a rule that a format gave: its group and id are words, its name
/// is new, and the registry has each check's kind, which accepts its
/// parameters.
fn check_rule(
    rule: &Rule,
    registry: &Registry,
    names: &mut BTreeSet<String>,
) -> Result<(), (&'static str, String)> {
    if !is_word(&rule.group)
        || !is_word(&rule.id)
        || rule.group == LOCAL_GROUP
        || rule.group == RESERVED_GROUP
    {
        return Err((
            "adopted_invalid",
            format!(
                "the rule {} has a group or id that is not letters, digits, `.`, `_` and `-`, or is in the group `local` or `groups`",
                rule.name()
            ),
        ));
    }
    if !names.insert(rule.name()) {
        return Err((
            "duplicate_id",
            format!("the rule {} is declared twice", rule.name()),
        ));
    }
    for check in &rule.checks {
        let kind = registry.find_check(&check.kind).ok_or_else(|| {
            (
                "unknown_kind",
                format!(
                    "the rule {} has a check of kind {:?}, which this trew does not know",
                    rule.name(),
                    check.kind
                ),
            )
        })?;
        kind.validate(&check.params)
            .map_err(|message| ("invalid", format!("the rule {}: {message}", rule.name())))?;
    }
    Ok(())
}

/// Returns the top-level `schema` string of the TOML `text`.
fn schema_of(text: &str) -> Option<String> {
    let table: toml::Table = text.parse().ok()?;
    table.get("schema")?.as_str().map(str::to_owned)
}
