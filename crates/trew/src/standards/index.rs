//! A standard's index (`trew/index/v2` in its JSON Schema,
//! `schemas/trew-index-v2.schema.json`): each rule id with the concern
//! group crumbkit/standards' bin/rule-groups gives it, the title of each
//! of those groups, each version pin the standard's `profiles/pins.toml`
//! declares, each word limit its `profiles/limits.toml` declares, and the
//! commits it was written from. A repository that adopts
//! a standard commits one and names it in `[[adopt]] index` (ADR 6,
//! ADR 7). scripts/write-index writes it.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;

use schemars::JsonSchema;
use serde::Deserialize;

use super::{Inside, LOCAL_GROUP, RESERVED_GROUP, StandardsError, inside};
use crate::limit::{Limit, LimitEntry};
use crate::pin::{Pin, PinEntry};
use crate::rule::is_word;

#[cfg(test)]
mod tests;

/// The `schema` an index holds.
pub(crate) const INDEX_SCHEMA: &str = "trew/index/v2";

/// The repository whose commit each index's `groups_commit` is. The index
/// format fixes it, because crumbkit/standards holds the concern groups, so
/// a standards set of this name takes its commit from the indexes (ADR 9).
pub(crate) const GROUPS_REPOSITORY: &str = "crumbkit/standards";

/// A standard's index: each rule id with its concern group, each group's
/// title, each pin, each word limit, and the commits it was written from.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "trew/index/v2")]
pub(crate) struct Index {
    /// `trew/index/v2`.
    #[schemars(extend("const" = "trew/index/v2"))]
    pub(crate) schema: String,
    /// The standard, such as `acme-standards`, which its rules' group is
    /// and its adoption map's `schema` starts with.
    pub(crate) standard: String,
    /// The repository the standard was read from, such as
    /// `acme/acme-standards`.
    pub(crate) source: String,
    /// The standard's commit that the index was written from, as 40
    /// lowercase hex digits.
    #[schemars(regex(pattern = r"^[0-9a-f]{40}$"))]
    pub(crate) commit: String,
    /// The commit of crumbkit/standards whose bin/rule-groups and
    /// groups.toml wrote the concern groups and their titles, as 40
    /// lowercase hex digits. When standards.toml's `set` is
    /// `crumbkit/standards` and every index names the same commit, the
    /// report writes it as `board.rules_commit`.
    #[schemars(regex(pattern = r"^[0-9a-f]{40}$"))]
    pub(crate) groups_commit: String,
    /// The title of each concern group that a rule of `rules` names, such
    /// as `"language-version" = "Language version"`.
    #[serde(default)]
    pub(crate) groups: BTreeMap<String, String>,
    /// Each rule id with its concern group's id.
    #[serde(default)]
    pub(crate) rules: BTreeMap<String, String>,
    /// Each version pin, as the standard's profiles/pins.toml declares it.
    #[serde(default)]
    pub(crate) pin: Vec<PinEntry>,
    /// Each word limit, as the standard's profiles/limits.toml declares it.
    #[serde(default)]
    pub(crate) limit: Vec<LimitEntry>,
}

/// What an index says about one rule of its standard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Lookup {
    /// The index names the rule's concern group.
    Group(String),
    /// The index, written from `commit`, lacks the rule.
    Missing {
        /// The standard's commit that the index was written from.
        commit: String,
    },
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

    /// Returns the pins of the rule `id`, each reading its file relative
    /// to `folder`. [`parse`] has already refused a pin that does not read.
    pub(super) fn pins_of(&self, id: &str, folder: &Path) -> Vec<Pin> {
        self.pin
            .iter()
            .filter(|entry| entry.rule == id)
            .filter_map(|entry| Pin::from_entry(entry, folder).ok())
            .collect()
    }

    /// Returns the word limit of the rule `id`, which covers files under
    /// `folder`. [`parse`] has already refused a limit that does not read.
    pub(super) fn limit_of(&self, id: &str, folder: &Path) -> Option<Limit> {
        self.limit
            .iter()
            .find(|entry| entry.rule == id)
            .and_then(|entry| Limit::from_entry(entry, folder).ok())
    }
}

/// Parses `text`, an index a repository commits, refusing what its schema
/// refuses: text that is not TOML, an index of version 1, an unknown or
/// missing key, a commit that is not 40 lowercase hex digits, a standard,
/// rule id or group id that is not a word, a group named `local` or
/// `groups`, a rule whose group has no title, a malformed pin, a pin of a
/// rule the index lacks, two pins of one rule and file, a malformed limit, a
/// limit of a rule the index lacks, two limits of one rule, and a rule with a
/// pin and a limit.
pub(super) fn parse(text: &str) -> Result<Index, String> {
    let table: toml::Table = text
        .parse()
        .map_err(|error: toml::de::Error| format!("it is not an index: {}", error.message()))?;
    match table.get("schema").and_then(toml::Value::as_str) {
        Some(INDEX_SCHEMA) => {}
        Some(other) => {
            return Err(format!(
                "`schema` is {other:?}, and trew reads {INDEX_SCHEMA}"
            ));
        }
        None => {
            return Err(format!(
                "it has no `schema`, so it is a trew/index/v1 index, and trew reads {INDEX_SCHEMA}"
            ));
        }
    }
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
    for (group, title) in &index.groups {
        if !is_word(group) || group == LOCAL_GROUP || group == RESERVED_GROUP {
            return Err(format!(
                "`[groups]` names {group:?}, and a group id is letters, digits, `.`, `_` and `-`, and neither {LOCAL_GROUP} nor {RESERVED_GROUP}"
            ));
        }
        if title.trim().is_empty() {
            return Err(format!("`[groups]` gives {group} an empty title"));
        }
    }
    for (id, group) in &index.rules {
        if !is_word(id) || !is_word(group) {
            return Err(format!(
                "it maps {id:?} to {group:?}, and a rule id and a group id are each letters, digits, `.`, `_` and `-`"
            ));
        }
        if !index.groups.contains_key(group) {
            return Err(format!(
                "it puts {id} in the group {group}, to which `[groups]` gives no title"
            ));
        }
    }
    let mut pinned = BTreeSet::new();
    for entry in &index.pin {
        Pin::from_entry(entry, Path::new(""))?;
        if !index.rules.contains_key(&entry.rule) {
            return Err(format!(
                "a pin names the rule {}, which `[rules]` lacks",
                entry.rule
            ));
        }
        if !pinned.insert((entry.rule.as_str(), entry.file.as_str())) {
            return Err(format!(
                "two pins name the rule {} and the file {}",
                entry.rule, entry.file
            ));
        }
    }
    let mut limited = BTreeSet::new();
    for entry in &index.limit {
        let rule = entry.rule.as_str();
        Limit::from_entry(entry, Path::new(""))?;
        if !index.rules.contains_key(rule) {
            return Err(format!(
                "a limit names the rule {rule}, which `[rules]` lacks"
            ));
        }
        if !limited.insert(rule) {
            return Err(format!("two limits name the rule {rule}"));
        }
        if index.pin.iter().any(|pin| pin.rule == rule) {
            return Err(format!("the rule {rule} has both a pin and a limit"));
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
                "the index {}: {message}; write it again with crumbkit/trew's scripts/write-index",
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
