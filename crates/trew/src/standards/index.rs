//! A standard's index (`trew/index/v5` in its JSON Schema,
//! `schemas/trew-index-v5.schema.json`): each rule id with the concern
//! group crumbkit/standards' bin/rule-groups gives it and the profile
//! whose table holds it, the title of each of those groups, each version
//! pin the standard's `profiles/pins.toml` declares, each word limit its
//! `profiles/limits.toml` declares, each Dependabot check and ecosystem its
//! `profiles/dependabot.toml` declares, each secrets check its
//! `profiles/secrets.toml` declares, and the commits it was written from.
//! A repository that adopts a standard commits one and names it in
//! `[[adopt]] index` (ADR 6, ADR 7, ADR 12, ADR 13). scripts/write-index
//! writes it.
//!
//! trew still reads a `trew/index/v4` index, which has no secrets checks, a
//! `trew/index/v3` index, which has no Dependabot checks either, and a
//! `trew/index/v2` index, whose rules name no profile, so it cannot tell
//! which rules a map's profiles adopt (ADR 11).

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;

use schemars::JsonSchema;
use serde::Deserialize;

use super::{Inside, LOCAL_GROUP, RESERVED_GROUP, StandardsError, inside};
use crate::dependabot::{self, Dependabot, DependabotEntry, EcosystemEntry};
use crate::limit::{Limit, LimitEntry};
use crate::pin::{Pin, PinEntry};
use crate::rule::is_word;
use crate::secrets::{Secrets, SecretsEntry};

#[cfg(test)]
mod tests;

/// The `schema` an index holds.
pub(crate) const INDEX_SCHEMA: &str = "trew/index/v5";

/// The `schema` of the earlier index, which has no secrets checks.
pub(crate) const INDEX_SCHEMA_V4: &str = "trew/index/v4";

/// The `schema` of the earlier index, which has no Dependabot checks.
pub(crate) const INDEX_SCHEMA_V3: &str = "trew/index/v3";

/// The `schema` of the earlier index, whose rules name no profile.
pub(crate) const INDEX_SCHEMA_V2: &str = "trew/index/v2";

/// The repository whose commit each index's `groups_commit` is. The index
/// format fixes it, because crumbkit/standards holds the concern groups, so
/// a standards set of this name takes its commit from the indexes (ADR 9).
pub(crate) const GROUPS_REPOSITORY: &str = "crumbkit/standards";

/// A standard's index as its file holds it: each rule id with `R`, which
/// is its concern group and profile in versions 5, 4 and 3 and its concern
/// group alone in version 2, each group's title, each pin, each word limit,
/// each Dependabot check and ecosystem, each secrets check, and the commits
/// it was written from.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields, bound(deserialize = "R: Deserialize<'de>"))]
#[schemars(title = "trew/index/v5")]
pub(crate) struct IndexFile<R> {
    /// `trew/index/v5`.
    #[schemars(extend("const" = "trew/index/v5"))]
    #[expect(
        dead_code,
        reason = "parse reads `schema` from the TOML table before it reads the index"
    )]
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
    /// Each rule id with its concern group's id and the profile whose
    /// table holds it, such as
    /// `"BASE-58" = { group = "language-version", profile = "base" }`.
    #[serde(default)]
    pub(crate) rules: BTreeMap<String, R>,
    /// Each version pin, as the standard's profiles/pins.toml declares it.
    #[serde(default)]
    pub(crate) pin: Vec<PinEntry>,
    /// Each word limit, as the standard's profiles/limits.toml declares it.
    #[serde(default)]
    pub(crate) limit: Vec<LimitEntry>,
    /// Each Dependabot check, as the standard's profiles/dependabot.toml
    /// declares it.
    #[serde(default)]
    pub(crate) dependabot: Vec<DependabotEntry>,
    /// Each Dependabot `package-ecosystem` with the files that imply it,
    /// as the standard's profiles/dependabot.toml lists them.
    #[serde(default)]
    pub(crate) ecosystem: Vec<EcosystemEntry>,
    /// Each secrets check, as the standard's profiles/secrets.toml declares
    /// it.
    #[serde(default)]
    pub(crate) secrets: Vec<SecretsEntry>,
}

/// One rule of a version 5, 4 or 3 index.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct IndexedRule {
    /// The concern group's id, such as `language-version`.
    pub(crate) group: String,
    /// The profile whose table holds the rule, the name of its file in the
    /// standard's `profiles/` without `.md`, such as `base`.
    pub(crate) profile: String,
}

/// A standard's index as trew reads it, of either version.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Index {
    /// The standard, such as `acme-standards`.
    pub(crate) standard: String,
    /// The repository the standard was read from.
    pub(crate) source: String,
    /// The standard's commit that the index was written from.
    pub(crate) commit: String,
    /// The commit of crumbkit/standards that wrote the concern groups.
    pub(crate) groups_commit: String,
    /// The title of each concern group.
    pub(crate) groups: BTreeMap<String, String>,
    /// Each rule id with its concern group and, from a version 3 index, its
    /// profile.
    pub(crate) rules: BTreeMap<String, Indexed>,
    /// Each version pin.
    pub(crate) pin: Vec<PinEntry>,
    /// Each word limit.
    pub(crate) limit: Vec<LimitEntry>,
    /// Each Dependabot check.
    pub(crate) dependabot: Vec<DependabotEntry>,
    /// Each Dependabot ecosystem.
    pub(crate) ecosystem: Vec<EcosystemEntry>,
    /// Each secrets check.
    pub(crate) secrets: Vec<SecretsEntry>,
    /// True for a `trew/index/v2` index, whose rules name no profile.
    pub(crate) v2: bool,
}

/// What an index says of one rule: its concern group and, from a version 3
/// index, its profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Indexed {
    /// The concern group's id.
    pub(crate) group: String,
    /// The profile whose table holds the rule, or `None` in a version 2
    /// index.
    pub(crate) profile: Option<String>,
}

impl<R> IndexFile<R> {
    /// Returns the index with each rule's entry made by `indexed`.
    fn into_index(self, v2: bool, indexed: impl Fn(R) -> Indexed) -> Index {
        Index {
            standard: self.standard,
            source: self.source,
            commit: self.commit,
            groups_commit: self.groups_commit,
            groups: self.groups,
            rules: self
                .rules
                .into_iter()
                .map(|(id, rule)| (id, indexed(rule)))
                .collect(),
            pin: self.pin,
            limit: self.limit,
            dependabot: self.dependabot,
            ecosystem: self.ecosystem,
            secrets: self.secrets,
            v2,
        }
    }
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
            |rule| Lookup::Group(rule.group.clone()),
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

    /// Returns the Dependabot check of the rule `id`, which finds
    /// ecosystems in files under `folder`. [`parse`] has already refused a
    /// check that does not read.
    pub(super) fn dependabot_of(&self, id: &str, folder: &Path) -> Option<Dependabot> {
        self.dependabot
            .iter()
            .find(|entry| entry.rule == id)
            .and_then(|entry| Dependabot::from_entry(entry, &self.ecosystem, folder).ok())
    }

    /// Returns the secrets check of the rule `id`. [`parse`] has already
    /// refused a check that does not read.
    pub(super) fn secrets_of(&self, id: &str) -> Option<Secrets> {
        self.secrets
            .iter()
            .find(|entry| entry.rule == id)
            .and_then(|entry| Secrets::from_entry(entry).ok())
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

/// Parses `text`, an index a repository commits, of version 5, 4, 3 or 2,
/// refusing what its schema refuses: text that is not TOML, an index of
/// version 1, an unknown or missing key, a commit that is not 40 lowercase
/// hex digits, a standard, rule id, group id or profile that is not a word,
/// a group named `local` or `groups`, a rule whose group has no title, a
/// malformed pin, a pin of a
/// rule the index lacks, two pins of one rule and file, a malformed limit, a
/// limit of a rule the index lacks, two limits of one rule, a rule with a
/// pin and a limit, the Dependabot checks and ecosystems that
/// [`check_dependabot`] refuses or that an index before version 4 holds,
/// and the secrets checks that [`check_secrets`] refuses or that an index
/// before version 5 holds.
pub(super) fn parse(text: &str) -> Result<Index, String> {
    let table: toml::Table = text
        .parse()
        .map_err(|error: toml::de::Error| format!("it is not an index: {}", error.message()))?;
    let not_an_index = |error: toml::de::Error| format!("it is not an index: {}", error.message());
    let later = |index: &Index, schema: &str| {
        let dependabot = !(index.dependabot.is_empty() && index.ecosystem.is_empty());
        if dependabot && (schema == INDEX_SCHEMA_V3 || schema == INDEX_SCHEMA_V2) {
            return Err(format!(
                "it is {schema} and holds [[dependabot]] or [[ecosystem]], which only {INDEX_SCHEMA_V4} and {INDEX_SCHEMA} hold"
            ));
        }
        if !index.secrets.is_empty() && schema != INDEX_SCHEMA {
            return Err(format!(
                "it is {schema} and holds [[secrets]], which only {INDEX_SCHEMA} holds"
            ));
        }
        Ok(())
    };
    let index = match table.get("schema").and_then(toml::Value::as_str) {
        Some(schema @ (INDEX_SCHEMA | INDEX_SCHEMA_V4 | INDEX_SCHEMA_V3)) => {
            let index = toml::from_str::<IndexFile<IndexedRule>>(text)
                .map_err(not_an_index)?
                .into_index(false, |rule| Indexed {
                    group: rule.group,
                    profile: Some(rule.profile),
                });
            later(&index, schema)?;
            index
        }
        Some(INDEX_SCHEMA_V2) => {
            let index = toml::from_str::<IndexFile<String>>(text)
                .map_err(not_an_index)?
                .into_index(true, |group| Indexed {
                    group,
                    profile: None,
                });
            later(&index, INDEX_SCHEMA_V2)?;
            index
        }
        Some(other) => {
            return Err(format!(
                "`schema` is {other:?}, and trew reads {INDEX_SCHEMA}, {INDEX_SCHEMA_V4}, {INDEX_SCHEMA_V3} and {INDEX_SCHEMA_V2}"
            ));
        }
        None => {
            return Err(format!(
                "it has no `schema`, so it is a trew/index/v1 index, and trew reads {INDEX_SCHEMA}, {INDEX_SCHEMA_V4}, {INDEX_SCHEMA_V3} and {INDEX_SCHEMA_V2}"
            ));
        }
    };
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
    for (id, Indexed { group, profile }) in &index.rules {
        if !is_word(id) || !is_word(group) {
            return Err(format!(
                "it maps {id:?} to {group:?}, and a rule id and a group id are each letters, digits, `.`, `_` and `-`"
            ));
        }
        if let Some(profile) = profile
            && !is_word(profile)
        {
            return Err(format!(
                "it puts {id} in the profile {profile:?}, and a profile is letters, digits, `.`, `_` and `-`"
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
    check_dependabot(&index)?;
    check_secrets(&index)?;
    Ok(index)
}

/// Refuses the Dependabot checks and ecosystems of `index`: an ecosystem
/// that [`dependabot::check_ecosystems`] refuses, a check that does not
/// read, a check of a rule the index lacks or that has a pin or a limit,
/// two checks of one rule or of one kind, and checks without ecosystems.
fn check_dependabot(index: &Index) -> Result<(), String> {
    dependabot::check_ecosystems(&index.ecosystem)?;
    let mut rules = BTreeSet::new();
    let mut kinds = BTreeSet::new();
    for entry in &index.dependabot {
        let rule = entry.rule.as_str();
        Dependabot::from_entry(entry, &index.ecosystem, Path::new(""))?;
        if !index.rules.contains_key(rule) {
            return Err(format!(
                "a dependabot check names the rule {rule}, which `[rules]` lacks"
            ));
        }
        if !rules.insert(rule) {
            return Err(format!("two dependabot checks name the rule {rule}"));
        }
        if !kinds.insert(entry.check) {
            return Err(format!(
                "two dependabot checks are of the kind that {rule} checks; keep one of each kind"
            ));
        }
        if index.pin.iter().any(|pin| pin.rule == rule)
            || index.limit.iter().any(|limit| limit.rule == rule)
        {
            return Err(format!(
                "the rule {rule} has a dependabot check and a pin or a limit"
            ));
        }
    }
    if !index.dependabot.is_empty() && index.ecosystem.is_empty() {
        return Err("it has dependabot checks and no [[ecosystem]]".to_owned());
    }
    Ok(())
}

/// Refuses the secrets checks of `index`: a check that does not read, a
/// check of a rule the index lacks or that has a pin, a limit or a
/// Dependabot check, and two checks of one rule or of one kind.
fn check_secrets(index: &Index) -> Result<(), String> {
    let mut rules = BTreeSet::new();
    let mut kinds = BTreeSet::new();
    for entry in &index.secrets {
        let rule = entry.rule.as_str();
        Secrets::from_entry(entry)?;
        if !index.rules.contains_key(rule) {
            return Err(format!(
                "a secrets check names the rule {rule}, which `[rules]` lacks"
            ));
        }
        if !rules.insert(rule) {
            return Err(format!("two secrets checks name the rule {rule}"));
        }
        if !kinds.insert(entry.check) {
            return Err(format!(
                "two secrets checks are of the kind that {rule} checks; keep one of each kind"
            ));
        }
        if index.pin.iter().any(|pin| pin.rule == rule)
            || index.limit.iter().any(|limit| limit.rule == rule)
            || index.dependabot.iter().any(|check| check.rule == rule)
        {
            return Err(format!(
                "the rule {rule} has a secrets check and a pin, a limit or a Dependabot check"
            ));
        }
    }
    Ok(())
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
