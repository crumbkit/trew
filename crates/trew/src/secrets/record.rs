//! `secrets.toml` (`trew/secrets/v1`), the record of each secret a
//! repository uses or stores, read into the faults that each secrets check
//! finds. The record never holds a secret's value.
//!
//! Each key but `name` may be left out when the file is read, so that a
//! check names every missing key rather than the first. trew enforces more
//! than the published JSON Schema does: the schema requires only `name` of
//! a `[[secret]]`, while the records and rotation checks require each key
//! of a full record, refuse a pointer record with more than its three
//! keys, and refuse the other faults that [`record_faults`] and
//! `rotation_faults` name. A file the schema accepts can still fail.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use schemars::JsonSchema;
use serde::Deserialize;

use super::uses::Uses;
use crate::pin::is_plain;
use crate::standards::text_inside;

/// The file that records the secrets, at the repository's root.
pub(super) const RECORDS: &str = "secrets.toml";

/// The `schema` it holds.
pub(super) const SECRETS_SCHEMA: &str = "trew/secrets/v1";

/// The `access` of a confidential value that gives no access, which needs
/// no rotation.
const NO_ACCESS: &str = "none";

/// `secrets.toml` as its file holds it.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "trew/secrets/v1")]
pub(crate) struct SecretsFile {
    /// `trew/secrets/v1`.
    #[schemars(extend("const" = "trew/secrets/v1"))]
    #[expect(
        dead_code,
        reason = "read checks `schema` in the TOML table before it reads the file"
    )]
    schema: String,
    /// Each secret the repository uses or stores, even when nothing uses
    /// it any more.
    #[serde(default)]
    secret: Vec<Secret>,
}

/// One `[[secret]]`: either a full record, or one that points to the
/// repository that holds the full record of a shared secret and gives only
/// `name`, `read_by` and `record`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Secret {
    /// The secret's name, as workflows read it in `secrets.<name>`, such
    /// as `RELEASE_APP_PRIVATE_KEY`. trew compares names without case, as
    /// GitHub does.
    name: String,
    /// What needs the secret, and what stops working without it. A full
    /// record needs it.
    #[serde(default)]
    reason: Option<String>,
    /// What the secret can do, where it is stored and what reads it. A
    /// full record needs it.
    #[serde(default)]
    scope: Option<Scope>,
    /// Who owns the secret, where it comes from, when it expires, and how
    /// it is created, replaced, revoked and removed. A full record needs
    /// it.
    #[serde(default)]
    lifecycle: Option<Lifecycle>,
    /// For a shared secret, the repository that holds its full record, as
    /// `<owner>/<name>`, such as `acme/tools`. Such a record gives only
    /// `name`, `read_by` and `record`.
    #[serde(default)]
    #[schemars(regex(pattern = r"^[A-Za-z0-9._-]+/[A-Za-z0-9._-]+$"))]
    record: Option<String>,
    /// For a record with `record`, each file of this repository that reads
    /// the secret.
    #[serde(default)]
    read_by: Option<Vec<String>>,
}

/// `[secret.scope]`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Scope {
    /// What the secret can do, or `none` for a confidential value that
    /// gives no access, which needs no rotation.
    #[schemars(required, length(min = 1))]
    access: Option<String>,
    /// Each place the secret is stored, such as
    /// `github/<owner>[/<repo>]/<actions|dependabot|env/NAME>`.
    #[schemars(required, length(min = 1))]
    stores: Option<Vec<String>>,
    /// Each repository that can read it where it is stored.
    #[schemars(required, length(min = 1))]
    visible_to: Option<Vec<String>>,
    /// Each file of this repository that reads it, from the root, such as
    /// `.github/workflows/release.yml`.
    #[schemars(required)]
    read_by: Option<Vec<String>>,
}

/// `[secret.lifecycle]`.
#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Lifecycle {
    /// Who owns the secret, as a role, such as `organisation owner`.
    #[schemars(required, length(min = 1))]
    owner: Option<String>,
    /// Where the secret comes from.
    #[schemars(required, length(min = 1))]
    source: Option<String>,
    /// `never`, or the day it expires, such as `2027-06-30`.
    #[schemars(required, regex(pattern = r"^(never|[0-9]{4}-[0-9]{2}-[0-9]{2})$"))]
    expires: Option<String>,
    /// The most days between two replacements. A secret that gives access
    /// needs it.
    #[serde(default)]
    #[schemars(range(min = 1))]
    rotate_days: Option<u32>,
    /// The file, from the root, of the script or workflow that creates and
    /// replaces the secret. A secret that gives access needs it.
    #[serde(default)]
    #[schemars(length(min = 1))]
    rotate: Option<String>,
    /// The step that only a person can do, and why. Without it, rotation
    /// is automatic.
    #[serde(default)]
    #[schemars(length(min = 1))]
    person_step: Option<String>,
    /// How the secret is revoked.
    #[schemars(required, length(min = 1))]
    revoke: Option<String>,
    /// When the secret is removed.
    #[schemars(required, length(min = 1))]
    remove_when: Option<String>,
}

/// The records of `secrets.toml`, read.
#[derive(Debug)]
pub(super) struct Records {
    /// Each record, in the file's order.
    secrets: Vec<Secret>,
}

/// Reads `secrets.toml` at `root`, and returns `None` when it does not
/// exist, or why it is not a file that trew reads: not UTF-8 or TOML, a
/// `schema` other than `trew/secrets/v1`, an unknown key or a value of the
/// wrong type.
pub(super) fn read(root: &Path) -> Result<Option<Records>, String> {
    if crate::files::is_gone(&root.join(RECORDS)) {
        return Ok(None);
    }
    let text = text_inside(root, Path::new(RECORDS))?;
    parse(&text).map(Some)
}

/// Parses `text`, the text of `secrets.toml`.
pub(super) fn parse(text: &str) -> Result<Records, String> {
    let at = |error: &toml::de::Error| {
        let line = error
            .span()
            .map_or(1, |span| text[..span.start].matches('\n').count() + 1);
        format!(
            "{RECORDS} is not TOML that trew reads, at line {line}: {}",
            error
                .message()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        )
    };
    let table: toml::Table = text.parse().map_err(|error| at(&error))?;
    match table.get("schema").and_then(toml::Value::as_str) {
        Some(SECRETS_SCHEMA) => {}
        Some(other) => {
            return Err(format!(
                "{RECORDS}'s `schema` is {other:?}, and trew reads {SECRETS_SCHEMA}"
            ));
        }
        None => {
            return Err(format!(
                "{RECORDS} has no `schema`, and trew reads {SECRETS_SCHEMA}"
            ));
        }
    }
    let file: SecretsFile = toml::from_str(text).map_err(|error| at(&error))?;
    Ok(Records {
        secrets: file.secret,
    })
}

/// Returns true when `name` is a secret's name: letters, digits and `_`,
/// not starting with a digit.
pub(super) fn is_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
        && chars.all(|char| char.is_ascii_alphanumeric() || char == '_')
}

/// Returns true when `text` is absent or holds only whitespace.
fn blank(text: Option<&str>) -> bool {
    text.is_none_or(|text| text.trim().is_empty())
}

/// Returns `files` joined, with `read` or `reads` to follow them.
fn readers(files: &BTreeSet<String>) -> (String, &'static str) {
    let joined = files.iter().cloned().collect::<Vec<_>>().join(", ");
    (joined, if files.len() == 1 { "reads" } else { "read" })
}

/// Returns a line for each fault of the `records` check: each use that
/// hides its names, each used name without a record or whose record leaves
/// out a file that uses it, each record without a key a full record needs,
/// and each name recorded twice. A name of `exempt` needs no record. A
/// pointer record may not point to `repository`, the repository's own
/// name in standards.toml; trew does not follow a pointer further.
pub(super) fn record_faults(
    records: Option<&Records>,
    uses: &Uses,
    exempt: &BTreeSet<String>,
    repository: &str,
) -> Vec<String> {
    let mut lines = uses.hidden.clone();
    let used: BTreeMap<&String, &BTreeSet<String>> = uses
        .names
        .iter()
        .filter(|(name, _)| !exempt.contains(*name))
        .collect();
    let Some(records) = records else {
        if !used.is_empty() {
            lines.push(format!(
                "{RECORDS} does not exist; record each secret below in it"
            ));
        }
        for (name, files) in used {
            let (files, verb) = readers(files);
            lines.push(format!(
                "{name} has no record in {RECORDS}, and {files} {verb} it"
            ));
        }
        return lines;
    };
    let mut seen = BTreeSet::new();
    for secret in &records.secrets {
        if !seen.insert(secret.name.to_ascii_uppercase()) {
            lines.push(format!(
                "{} is recorded twice in {RECORDS}; keep one record",
                secret.name.to_ascii_uppercase()
            ));
        }
        lines.extend(secret.faults(repository));
    }
    for (name, files) in used {
        let Some(secret) = records
            .secrets
            .iter()
            .find(|secret| secret.name.eq_ignore_ascii_case(name))
        else {
            let (files, verb) = readers(files);
            lines.push(format!(
                "{name} has no record in {RECORDS}, and {files} {verb} it"
            ));
            continue;
        };
        let (read_by, key) = secret.read_by();
        let listed: BTreeSet<String> = read_by
            .into_iter()
            .flatten()
            .map(|file| normal(file))
            .collect();
        for file in files.iter().filter(|file| !listed.contains(*file)) {
            lines.push(format!(
                "the record of {} leaves {file} out of {key}, and it reads {name}",
                secret.name
            ));
        }
    }
    lines
}

/// Returns `path` from the root, without a leading `./` or `/`.
fn normal(path: &str) -> String {
    path.trim_start_matches("./")
        .trim_start_matches('/')
        .to_owned()
}

impl Secret {
    /// Returns the files the record says read the secret, and the key that
    /// lists them.
    fn read_by(&self) -> (Option<&Vec<String>>, &'static str) {
        if self.record.is_some() {
            (self.read_by.as_ref(), "read_by")
        } else {
            (
                self.scope.as_ref().and_then(|scope| scope.read_by.as_ref()),
                "scope.read_by",
            )
        }
    }

    /// Returns a line for each fault of the record that the `records`
    /// check finds, in the repository that standards.toml names
    /// `repository`.
    fn faults(&self, repository: &str) -> Vec<String> {
        let name = &self.name;
        let missing = |key: &str| format!("the record of {name} has no {key}");
        let mut lines = Vec::new();
        if !is_name(name) {
            lines.push(format!(
                "the secret {name:?} has a name that is not letters, digits and `_`, not starting with a digit"
            ));
        }
        for file in self.read_by().0.iter().copied().flatten() {
            if !is_plain(&normal(file)) {
                lines.push(format!(
                    "the record of {name} names {file:?} in read_by; name a file from the root, without `..`"
                ));
            }
        }
        if let Some(record) = &self.record {
            if !is_repository(record) {
                lines.push(format!(
                    "the record of {name} points to {record:?}; name a repository as <owner>/<name>"
                ));
            } else if record.eq_ignore_ascii_case(repository) {
                lines.push(format!(
                    "the record of {name} points to {record}, which is this repository; write the full record here"
                ));
            }
            if self.reason.is_some() || self.scope.is_some() || self.lifecycle.is_some() {
                lines.push(format!(
                    "the record of {name} points to {record}, which holds its full record; keep only name, read_by and record here"
                ));
            }
            if self.read_by.is_none() {
                lines.push(missing("read_by"));
            }
            return lines;
        }
        if self.read_by.is_some() {
            lines.push(format!(
                "the record of {name} gives read_by outside [secret.scope], which only a record with `record` does; move it into [secret.scope]"
            ));
        }
        if blank(self.reason.as_deref()) {
            lines.push(missing("reason"));
        }
        match &self.scope {
            None => lines.push(missing("[secret.scope]")),
            Some(scope) => {
                if blank(scope.access.as_deref()) {
                    lines.push(missing("scope.access"));
                }
                for (key, list) in [
                    ("scope.stores", &scope.stores),
                    ("scope.visible_to", &scope.visible_to),
                ] {
                    if list
                        .as_ref()
                        .is_none_or(|list| list.iter().all(|item| item.trim().is_empty()))
                    {
                        lines.push(missing(key));
                    }
                }
                if scope.read_by.is_none() {
                    lines.push(missing("scope.read_by"));
                }
            }
        }
        match &self.lifecycle {
            None => lines.push(missing("[secret.lifecycle]")),
            Some(lifecycle) => {
                for (key, value) in [
                    ("lifecycle.owner", &lifecycle.owner),
                    ("lifecycle.source", &lifecycle.source),
                    ("lifecycle.expires", &lifecycle.expires),
                    ("lifecycle.revoke", &lifecycle.revoke),
                    ("lifecycle.remove_when", &lifecycle.remove_when),
                ] {
                    if blank(value.as_deref()) {
                        lines.push(missing(key));
                    }
                }
                if let Some(expires) = lifecycle.expires.as_deref()
                    && !expires.trim().is_empty()
                    && expires != "never"
                    && expires.parse::<jiff::civil::Date>().is_err()
                {
                    lines.push(format!(
                        "the record of {name} has expires = {expires:?}; write \"never\" or a date such as 2027-06-30"
                    ));
                }
            }
        }
        lines
    }

    /// Returns a line for each fault of the record that the `rotation`
    /// check finds, given the files git tracks.
    fn rotation_faults(&self, tracked: &BTreeSet<String>) -> Vec<String> {
        let name = &self.name;
        if self.record.is_some() {
            return Vec::new();
        }
        let lifecycle = self.lifecycle.as_ref();
        let gives_access = self
            .scope
            .as_ref()
            .and_then(|scope| scope.access.as_deref())
            .is_none_or(|access| access.trim() != NO_ACCESS);
        let mut lines = Vec::new();
        let rotate_days = lifecycle.and_then(|lifecycle| lifecycle.rotate_days);
        let rotate = lifecycle.and_then(|lifecycle| lifecycle.rotate.as_deref());
        if gives_access && rotate_days.is_none_or(|days| days == 0) {
            lines.push(format!(
                "the record of {name} has no lifecycle.rotate_days, the most days between replacements"
            ));
        }
        match rotate {
            None if gives_access => lines.push(format!(
                "the record of {name} has no lifecycle.rotate, the script or workflow that replaces it"
            )),
            None => {}
            Some(rotate) if !is_plain(&normal(rotate)) => lines.push(format!(
                "the record of {name} names {rotate:?} in lifecycle.rotate; name a file from the root, without `..`"
            )),
            Some(rotate) if !tracked.contains(&normal(rotate)) => lines.push(format!(
                "the record of {name} names {rotate} in lifecycle.rotate, which git does not track"
            )),
            Some(_) => {}
        }
        if let Some(step) = lifecycle.and_then(|lifecycle| lifecycle.person_step.as_deref())
            && step.trim().is_empty()
        {
            lines.push(format!(
                "the record of {name} has an empty lifecycle.person_step; say which step only a person can do and why, or remove it"
            ));
        }
        lines
    }
}

impl Records {
    /// Returns a line for each fault of the `rotation` check, given the
    /// files git tracks.
    pub(super) fn rotation_faults(&self, tracked: &BTreeSet<String>) -> Vec<String> {
        self.secrets
            .iter()
            .flat_map(|secret| secret.rotation_faults(tracked))
            .collect()
    }
}

/// Returns true when `text` is a repository as `<owner>/<name>`.
fn is_repository(text: &str) -> bool {
    text.split_once('/')
        .is_some_and(|(owner, name)| crate::rule::is_word(owner) && crate::rule::is_word(name))
}
