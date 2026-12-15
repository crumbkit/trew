//! `.github/dependabot.yml`, read with serde-saphyr into the keys that a
//! Dependabot check reads. Every other key is left alone, so a file that
//! Dependabot reads is read whatever else it sets.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use super::glob::{matches_directory, normal};
use crate::standards::text_inside;

/// The keys of `.github/dependabot.yml` that trew reads.
#[derive(Debug, Deserialize)]
pub(super) struct Config {
    /// Each `updates` entry.
    #[serde(default)]
    pub(super) updates: Vec<Update>,
}

/// One `updates` entry.
#[derive(Debug, Deserialize)]
pub(super) struct Update {
    /// `package-ecosystem`.
    #[serde(rename = "package-ecosystem")]
    pub(super) ecosystem: String,
    /// `directory`, one folder.
    #[serde(default)]
    directory: Option<String>,
    /// `directories`, folders and globs.
    #[serde(default)]
    directories: Option<Vec<String>>,
    /// `schedule`.
    #[serde(default)]
    schedule: Option<Schedule>,
    /// `cooldown`.
    #[serde(default)]
    cooldown: Option<Cooldown>,
    /// `groups`, by name.
    #[serde(default)]
    pub(super) groups: BTreeMap<String, Group>,
}

/// `schedule` of an entry.
#[derive(Debug, Deserialize)]
struct Schedule {
    /// `interval`, such as `weekly`.
    #[serde(default)]
    interval: Option<String>,
}

/// `cooldown` of an entry.
#[derive(Debug, Deserialize)]
struct Cooldown {
    /// `default-days`.
    #[serde(default, rename = "default-days")]
    default_days: Option<u32>,
}

/// One group of an entry.
#[derive(Debug, Deserialize)]
pub(super) struct Group {
    /// `applies-to`: `version-updates`, the default, or
    /// `security-updates`.
    #[serde(default, rename = "applies-to")]
    applies_to: Option<String>,
    /// `patterns`.
    #[serde(default)]
    patterns: Vec<String>,
}

impl Config {
    /// Reads the file at `path`, or else at `other`, under `root`, and
    /// returns `None` when neither exists, or why the file cannot be read.
    pub(super) fn read(root: &Path, path: &Path, other: &Path) -> Result<Option<Self>, String> {
        let Some(path) = [path, other]
            .into_iter()
            .find(|path| !crate::files::is_gone(&root.join(path)))
        else {
            return Ok(None);
        };
        let text = text_inside(root, path)?;
        parse(&text).map(Some).map_err(|why| {
            format!(
                "{} is not a Dependabot file that trew reads: {why}",
                path.display()
            )
        })
    }
}

/// Parses `text`, refusing YAML that is not well formed, a key given twice,
/// a value of the wrong type, and anchors that expand past serde-saphyr's
/// default budget.
pub(super) fn parse(text: &str) -> Result<Config, String> {
    let mut options = serde_saphyr::Options::default();
    options.with_snippet = false;
    serde_saphyr::from_str_with_options(text, options).map_err(|error| {
        error
            .to_string()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    })
}

impl Update {
    /// Returns where the entry looks, for a message: its `directory`, or
    /// its `directories` joined.
    pub(super) fn place(&self) -> String {
        match (&self.directory, &self.directories) {
            (Some(directory), _) => directory.clone(),
            (None, Some(directories)) => directories.join(", "),
            (None, None) => "no directory".to_owned(),
        }
    }

    /// Returns `schedule.interval`.
    pub(super) fn interval(&self) -> Option<&str> {
        self.schedule.as_ref()?.interval.as_deref()
    }

    /// Returns `cooldown.default-days`.
    pub(super) fn cooldown_days(&self) -> Option<u32> {
        self.cooldown.as_ref()?.default_days
    }

    /// Returns whether the entry looks in `folder`, a normal folder, or
    /// why one of its `directories` cannot be read.
    pub(super) fn covers(&self, folder: &str) -> Result<bool, String> {
        if self
            .directory
            .as_deref()
            .is_some_and(|directory| normal(directory) == folder)
        {
            return Ok(true);
        }
        for pattern in self.directories.iter().flatten() {
            if matches_directory(pattern, folder)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

impl Group {
    /// Returns true for a group of security updates.
    pub(super) fn is_security(&self) -> bool {
        self.applies_to.as_deref() == Some("security-updates")
    }

    /// Returns true when the group's patterns are `["*"]`.
    pub(super) fn is_all(&self) -> bool {
        self.patterns.len() == 1 && self.patterns.first().is_some_and(|pattern| pattern == "*")
    }
}
