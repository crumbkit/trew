//! A standard's rule-to-group index (`trew/index/v1` in its JSON Schema,
//! `schemas/trew-index-v1.schema.json`): each rule id with the concern
//! group crumbkit/standards' bin/rule-groups gives it, and the commits it
//! was written from. trew embeds one per built-in standard (concern.rs);
//! a repository that adopts any other standard commits one and names it in
//! `[[adopt]] index` (ADR 6). scripts/write-index writes both.

use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use schemars::JsonSchema;
use serde::Deserialize;

use super::concern::Lookup;
use super::{Inside, StandardsError, inside};
use crate::rule::is_word;

#[cfg(test)]
mod tests;

/// A standard's index: each rule id with its concern group, and the
/// commits it was written from.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "trew/index/v1")]
pub(crate) struct Index {
    /// The standard, such as `rust-standards`, which its rules' group is
    /// and its adoption map's `schema` starts with.
    pub(crate) standard: String,
    /// The repository the standard was read from, such as
    /// `crumbkit/rust-standards`.
    pub(crate) source: String,
    /// The standard's commit that the index was written from, as 40
    /// lowercase hex digits.
    #[schemars(regex(pattern = r"^[0-9a-f]{40}$"))]
    pub(crate) commit: String,
    /// The commit of crumbkit/standards whose bin/rule-groups wrote it, as
    /// 40 lowercase hex digits.
    #[schemars(regex(pattern = r"^[0-9a-f]{40}$"))]
    pub(crate) groups_commit: String,
    /// Each rule id with its concern group's id.
    #[serde(default)]
    pub(crate) rules: BTreeMap<String, String>,
}

impl Index {
    /// Returns what the index says about the rule `id`.
    pub(super) fn lookup(&self, id: &str) -> Lookup {
        self.rules.get(id).map_or_else(
            || Lookup::Missing {
                commit: self.commit.clone(),
            },
            |group| Lookup::Group(group.clone()),
        )
    }
}

/// Parses `text`, an index a repository commits, refusing what its schema
/// refuses: text that is not TOML, an unknown or missing key, a commit
/// that is not 40 lowercase hex digits, and a standard, rule id or group
/// id that is not a word.
pub(super) fn parse(text: &str) -> Result<Index, String> {
    let index: Index =
        toml::from_str(text).map_err(|error| format!("it is not an index: {}", error.message()))?;
    for (key, commit) in [
        ("commit", &index.commit),
        ("groups_commit", &index.groups_commit),
    ] {
        if !is_commit(commit) {
            return Err(format!(
                "`{key}` is {commit:?}, and a commit is 40 lowercase hex digits"
            ));
        }
    }
    if !is_word(&index.standard) {
        return Err(format!(
            "`standard` is {:?}, and a standard's name is letters, digits, `.`, `_` and `-`",
            index.standard
        ));
    }
    for (id, group) in &index.rules {
        if !is_word(id) || !is_word(group) {
            return Err(format!(
                "it maps {id:?} to {group:?}, and a rule id and a group id are each letters, digits, `.`, `_` and `-`"
            ));
        }
    }
    Ok(index)
}

/// Resolves, reads and parses the index at `path` under `root`. `at`
/// builds the refusal at the `[[adopt]]` entry that names it.
pub(super) fn read(
    root: &Path,
    path: &Path,
    at: impl Fn(&str, String) -> StandardsError,
) -> Result<Index, StandardsError> {
    let resolved = match inside(root, path) {
        Inside::Yes(resolved) => resolved,
        Inside::Outside => {
            return Err(at(
                "adopted_outside",
                format!(
                    "the index {} is outside the repository; name a file under the repository's root, without `..`",
                    path.display()
                ),
            ));
        }
        Inside::Io(error) if error.kind() == io::ErrorKind::NotFound => {
            return Err(at(
                "index_missing",
                format!(
                    "the index {} does not exist; commit it, or fix the path in `index`",
                    path.display()
                ),
            ));
        }
        Inside::Io(error) => {
            return Err(at(
                "unreadable",
                format!("the index {} cannot be read: {error}", path.display()),
            ));
        }
    };
    let text = crate::files::read_text(&resolved).map_err(|error| {
        at(
            "unreadable",
            format!("the index {} cannot be read: {error}", path.display()),
        )
    })?;
    parse(&text).map_err(|message| {
        at(
            "index_invalid",
            format!(
                "the index {}: {message}; write it again with scripts/write-index",
                path.display()
            ),
        )
    })
}

/// Returns true when `text` is a commit as 40 lowercase hex digits.
pub(super) fn is_commit(text: &str) -> bool {
    text.len() == 40
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}
