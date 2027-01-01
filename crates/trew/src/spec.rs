//! Declarative standards specification parsed from a single `standards.toml`.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::Error;

/// A central standards specification declaring verifiable facts across repos.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spec {
    /// Human-readable name of this standards set.
    #[serde(default)]
    pub name: Option<String>,
    /// Named baseline TOML tables that `baseline_toml` facts can reference.
    #[serde(default)]
    pub baselines: BTreeMap<String, BTreeMap<String, toml::Value>>,
    /// Verifiable facts evaluated against each matching repository.
    #[serde(default, rename = "fact")]
    pub facts: Vec<Fact>,
    /// Central waivers scoped to a specific repo and fact id.
    #[serde(default, rename = "waiver")]
    pub waivers: Vec<CentralWaiver>,
}

impl Spec {
    /// Loads a standards specification from a TOML file.
    pub fn from_file(path: &Path) -> Result<Self, Error> {
        let text = fs::read_to_string(path)
            .map_err(|err| Error::new(format!("failed to read {}: {err}", path.display())))?;
        Self::parse(&text)
    }

    /// Parses a standards specification from TOML text.
    pub fn parse(text: &str) -> Result<Self, Error> {
        let spec: Self = toml::from_str(text)
            .map_err(|err| Error::new(format!("invalid standards spec: {err}")))?;
        let mut seen = std::collections::BTreeSet::new();
        for fact in &spec.facts {
            if !seen.insert(&fact.id) {
                return Err(Error::new(format!("duplicate fact id: {}", fact.id)));
            }
        }
        Ok(spec)
    }
}

/// One verifiable fact checked against matching repositories.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fact {
    /// Stable identifier such as `rust/no-unwrap` or `rust/use-jiff`.
    pub id: String,
    /// Optional short column header for matrix output.
    #[serde(default)]
    pub label: Option<String>,
    /// Optional one-line explanation of what this fact checks.
    #[serde(default)]
    pub description: Option<String>,
    /// Predicate determining which repositories this fact applies to.
    #[serde(default)]
    pub applies: Applies,
    /// The declarative check to evaluate.
    pub check: Check,
}

impl Fact {
    /// Returns the short display label used as a matrix column header.
    #[must_use]
    pub fn column_label(&self) -> &str {
        if let Some(label) = &self.label {
            return label;
        }
        self.id
            .rsplit_once('/')
            .map_or(self.id.as_str(), |(_, tail)| tail)
    }
}

/// Applicability predicate selecting which repositories a fact applies to.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Applies {
    /// Applies only when this file exists in the repository.
    #[serde(default)]
    pub file_exists: Option<String>,
    /// Applies only when `Cargo.lock` contains this package.
    #[serde(default)]
    pub cargo_lock_has: Option<String>,
    /// Applies only to repositories whose names are in this list.
    #[serde(default)]
    pub repos: Vec<String>,
    /// Excludes repositories whose names are in this list.
    #[serde(default)]
    pub exclude_repos: Vec<String>,
}

/// A declarative check evaluated against a repository's real files.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Check {
    /// Checks a value at a dotted key path in a TOML file.
    TomlKey {
        file: String,
        key: String,
        #[serde(default)]
        equals: Option<toml::Value>,
        #[serde(default)]
        in_values: Vec<toml::Value>,
        #[serde(default)]
        exists: Option<bool>,
        #[serde(default)]
        exact_version_pin: bool,
        #[serde(default)]
        gte_version: Option<String>,
        #[serde(default)]
        array_contains: Option<String>,
    },
    /// Checks a value at a dotted key path in a JSON file.
    JsonKey {
        file: String,
        key: String,
        #[serde(default)]
        equals: Option<serde_json::Value>,
        #[serde(default)]
        in_values: Vec<serde_json::Value>,
        #[serde(default)]
        exists: Option<bool>,
    },
    /// Checks package presence, absence, or version bounds in `Cargo.lock`.
    CargoLock {
        #[serde(default)]
        absent: Vec<String>,
        #[serde(default)]
        present: Vec<String>,
        #[serde(default)]
        package: Option<String>,
        #[serde(default)]
        min_version: Option<String>,
        #[serde(default)]
        max_duplicates: Option<usize>,
    },
    /// Checks that a TOML table in `file` contains every key/value in a named
    /// baseline or inline `required` table.
    BaselineToml {
        file: String,
        table: String,
        #[serde(default)]
        baseline: Option<String>,
        #[serde(default)]
        required: BTreeMap<String, toml::Value>,
    },
    /// Checks file presence, absence, word/line limits, or substring rules.
    File {
        path: String,
        #[serde(default)]
        exists: Option<bool>,
        #[serde(default)]
        absent: Option<bool>,
        #[serde(default)]
        max_words: Option<usize>,
        #[serde(default)]
        max_lines: Option<usize>,
        #[serde(default)]
        contains: Vec<String>,
        #[serde(default)]
        not_contains: Vec<String>,
    },
    /// Counts files matching a glob pattern (`*` and `**`).
    GlobCount { pattern: String, max: usize },
    /// Runs an external command inside a working-tree repo; exit 0 passes.
    Cmd {
        program: String,
        #[serde(default)]
        args: Vec<String>,
    },
}

/// A waiver declared centrally in `standards.toml`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CentralWaiver {
    pub repo: String,
    pub fact: String,
    pub reason: String,
}

/// Optional `.trew-waivers.toml` file in a target repository.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct LocalWaiverFile {
    #[serde(default, rename = "waiver")]
    pub(crate) waivers: Vec<LocalWaiver>,
}

/// A waiver declared inside a repository's optional `.trew-waivers.toml`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocalWaiver {
    pub fact: String,
    pub reason: String,
}
