//! [`Dependabot`], a check of a repository's `.github/dependabot.yml` that
//! a standard's index declares, and how `trew report` judges it against
//! the file and the files git tracks (ADR 12).
//!
//! The index names the rule of each check and the list of ecosystems, so
//! trew names no ecosystem and no standard itself (ADR 7):
//!
//! - `ecosystems`: every ecosystem that a tracked file implies has an
//!   `updates` entry for the folder it implies it in.
//! - `version-updates`: every entry checks at the declared interval, waits
//!   the declared cooldown, and has one version group whose `patterns` are
//!   `["*"]`.
//! - `security-updates`: every entry of an ecosystem whose `security` is
//!   true has one group with `applies-to: security-updates` and `patterns`
//!   `["*"]`.
//!
//! An `[[exception]]` of the adoption map with `paths` and no `max_words`
//! leaves those paths out of the `ecosystems` check.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};

use schemars::JsonSchema;
use serde::Deserialize;

use crate::pin::is_plain;
use crate::rule::is_word;
use crate::{Code, Found, Outcome, Standards};

mod config;
mod glob;
mod implied;
#[cfg(test)]
mod tests;

use self::config::{Config, Update};

/// The most lines a failing check names before it counts the rest.
const NAMED_LINES: usize = 20;

/// The file Dependabot reads, from the repository's root. GitHub also
/// reads `.github/dependabot.yaml`, which trew reads when this is absent.
const CONFIG: &str = ".github/dependabot.yml";

/// The other name GitHub reads the file under.
const CONFIG_YAML: &str = ".github/dependabot.yaml";

/// Judges each rule of `standards` that has a Dependabot check against the
/// repository at `root`, and returns its result: `fail` with a line for
/// each missing entry or each entry that breaks the check; `not_run` when
/// the file is not YAML that trew reads (`trew::dependabot::unreadable`)
/// or git cannot list the files (`trew::dependabot::unlisted`); and
/// otherwise `pass`. A results file never gives these rules a result;
/// [`crate::Supplied::add_document`] refuses one that does.
#[must_use]
pub fn judge_dependabot(root: &Path, standards: &Standards) -> Vec<Found> {
    standards
        .rules
        .iter()
        .filter_map(|rule| {
            let (outcome, lines) = match rule.dependabot.as_ref()?.judge(root) {
                Ok(lines) if lines.is_empty() => (Outcome::Pass, lines),
                Ok(lines) => {
                    let output = lines.join("\n");
                    (Outcome::Fail { output }, lines)
                }
                Err(not_run) => (not_run, Vec::new()),
            };
            let mut found = Found::new(rule.group.clone(), rule.id.clone(), None, outcome);
            found.lines = lines;
            Some(found)
        })
        .collect()
}

/// One `[[dependabot]]` entry of an index: a rule and what trew checks for
/// it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct DependabotEntry {
    /// The rule the check judges: an id of the index's `[rules]`, such as
    /// `REPO-2`. A rule has one check, and no pin or limit beside it.
    pub(crate) rule: String,
    /// What trew checks.
    pub(crate) check: CheckKind,
    /// For `version-updates`, the `schedule.interval` every entry sets,
    /// such as `weekly`.
    #[serde(default)]
    pub(crate) interval: Option<String>,
    /// For `version-updates`, the `cooldown.default-days` every entry sets.
    #[serde(default)]
    #[schemars(range(min = 1))]
    pub(crate) cooldown_days: Option<u32>,
}

/// What a `[[dependabot]]` entry checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum CheckKind {
    /// Every ecosystem and folder that a tracked file implies has an entry.
    Ecosystems,
    /// Every entry checks at `interval`, waits `cooldown_days`, and has one
    /// version group whose patterns are `["*"]`.
    VersionUpdates,
    /// Every entry of an ecosystem with `security = true` has one group
    /// with `applies-to: security-updates` and patterns `["*"]`.
    SecurityUpdates,
}

/// One `[[ecosystem]]` entry of an index: a `package-ecosystem` value and
/// the files that imply it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct EcosystemEntry {
    /// The `package-ecosystem` value, such as `cargo`.
    pub(crate) name: String,
    /// The names that imply it, in which `*` matches any characters within
    /// a name. A name matches a file of that name in any folder; a pattern
    /// that starts with `/` matches a path from the repository's root, and
    /// its folder is the root.
    #[schemars(length(min = 1))]
    pub(crate) files: Vec<String>,
    /// When given, the folder of a file a name matches is its nearest
    /// folder, itself or above, that holds a file of one of these names.
    #[serde(default)]
    pub(crate) roots: Vec<String>,
    /// A file a name matches implies nothing when its own folder holds a
    /// file of one of these names.
    #[serde(default)]
    pub(crate) unless: Vec<String>,
    /// True when GitHub offers security updates for the ecosystem.
    pub(crate) security: bool,
}

/// A Dependabot check that a standard's index declares for one rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependabot {
    /// The rule's id within its group.
    rule: String,
    /// What trew checks.
    check: Check,
    /// Every ecosystem the index lists.
    ecosystems: Vec<EcosystemEntry>,
    /// The folder of the adoption map, from the repository's root, under
    /// which tracked files imply ecosystems.
    folder: PathBuf,
    /// Each path, from the repository's root, that an exception leaves out
    /// of the `ecosystems` check, with its reason.
    left_out: BTreeMap<PathBuf, String>,
}

/// What a [`Dependabot`] checks, with the values it checks for.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Check {
    /// Every implied ecosystem and folder has an entry.
    Ecosystems,
    /// Every entry checks at `interval` and waits `cooldown_days`.
    VersionUpdates {
        /// The interval, such as `weekly`.
        interval: String,
        /// The cooldown in days.
        cooldown_days: u32,
    },
    /// Every entry of a security ecosystem has a security group.
    SecurityUpdates,
}

impl Dependabot {
    /// Reads `entry` with the index's `ecosystems`, for a map in `folder`.
    pub(crate) fn from_entry(
        entry: &DependabotEntry,
        ecosystems: &[EcosystemEntry],
        folder: &Path,
    ) -> Result<Self, String> {
        let DependabotEntry {
            rule,
            check,
            interval,
            cooldown_days,
        } = entry;
        if !is_word(rule) {
            return Err(format!(
                "a dependabot check names the rule {rule:?}, and a rule's id is letters, digits, `.`, `_` and `-`"
            ));
        }
        let check = match (check, interval, cooldown_days) {
            (CheckKind::VersionUpdates, Some(interval), Some(cooldown_days)) => {
                if !is_word(interval) || *cooldown_days == 0 {
                    return Err(format!(
                        "the dependabot check of {rule} has interval = {interval:?} and cooldown_days = {cooldown_days}, and they must be a word and a number of days above 0"
                    ));
                }
                Check::VersionUpdates {
                    interval: interval.clone(),
                    cooldown_days: *cooldown_days,
                }
            }
            (CheckKind::VersionUpdates, _, _) => {
                return Err(format!(
                    "the version-updates check of {rule} needs both interval and cooldown_days"
                ));
            }
            (CheckKind::Ecosystems, None, None) => Check::Ecosystems,
            (CheckKind::SecurityUpdates, None, None) => Check::SecurityUpdates,
            (CheckKind::Ecosystems | CheckKind::SecurityUpdates, _, _) => {
                return Err(format!(
                    "the dependabot check of {rule} sets interval or cooldown_days, which only a version-updates check takes"
                ));
            }
        };
        Ok(Self {
            rule: rule.clone(),
            check,
            ecosystems: ecosystems.to_vec(),
            folder: folder.to_path_buf(),
            left_out: BTreeMap::new(),
        })
    }

    /// Returns the rule's id within its group.
    #[must_use]
    pub fn rule(&self) -> &str {
        &self.rule
    }

    /// Returns true for the check that every implied ecosystem has an
    /// entry, the one an exception's `paths` can leave files out of.
    pub(crate) const fn checks_ecosystems(&self) -> bool {
        matches!(self.check, Check::Ecosystems)
    }

    /// Leaves the file or folder at `path`, from the map's folder, out of
    /// the `ecosystems` check, for `reason`.
    pub(crate) fn leave_out(&mut self, path: &str, reason: &str) -> Result<(), String> {
        let rule = &self.rule;
        if !is_plain(path) {
            return Err(format!(
                "the exception of {rule} names the path {path:?}; name a file or folder from the map's folder, without `..`"
            ));
        }
        let reason = reason.split_whitespace().collect::<Vec<_>>().join(" ");
        if self
            .left_out
            .insert(self.folder.join(path), reason)
            .is_some()
        {
            return Err(format!(
                "an exception of {rule} names {path} twice; keep one"
            ));
        }
        Ok(())
    }

    /// Judges the check in the repository at `root`, and returns a line for
    /// each fault, none when the check passes, or the `not_run` outcome.
    fn judge(&self, root: &Path) -> Result<Vec<String>, Outcome> {
        let not_run = |reason: &str, message: String| {
            Err(Outcome::NotRun {
                code: Code::trew("dependabot", reason),
                message,
            })
        };
        let config = match Config::read(root, Path::new(CONFIG), Path::new(CONFIG_YAML)) {
            Ok(config) => config,
            Err(message) => return not_run("unreadable", message),
        };
        let lines = match &self.check {
            Check::Ecosystems => {
                let Some(listed) = crate::git::files_under(&root.join(&self.folder)) else {
                    return not_run(
                        "unlisted",
                        "git could not list the repository's files, so no ecosystem was found; run trew in a git checkout".to_owned(),
                    );
                };
                let files: BTreeSet<String> = listed
                    .into_iter()
                    .map(|file| self.folder.join(file))
                    .filter(|file| !crate::files::is_gone(&root.join(file)))
                    .filter(|file| !self.is_left_out(file))
                    .filter_map(|file| file.to_str().map(str::to_owned))
                    .collect();
                match self.missing(&files, config.as_ref()) {
                    Ok(lines) => lines,
                    Err(message) => return not_run("unreadable", message),
                }
            }
            Check::VersionUpdates {
                interval,
                cooldown_days,
            } => config
                .iter()
                .flat_map(|config| &config.updates)
                .flat_map(|update| version_faults(update, interval, *cooldown_days))
                .collect(),
            Check::SecurityUpdates => config
                .iter()
                .flat_map(|config| &config.updates)
                .filter_map(|update| self.security_fault(update))
                .collect(),
        };
        Ok(named(lines))
    }

    /// Returns true when an exception leaves `file`, from the repository's
    /// root, out.
    fn is_left_out(&self, file: &Path) -> bool {
        self.left_out.keys().any(|path| file.starts_with(path))
    }

    /// Returns a line for each implied ecosystem and folder that `config`
    /// has no entry for, or why an entry's directories cannot be read.
    fn missing(
        &self,
        files: &BTreeSet<String>,
        config: Option<&Config>,
    ) -> Result<Vec<String>, String> {
        let implied = implied::implied(files, &self.ecosystems);
        let mut lines = Vec::new();
        if config.is_none() && !implied.is_empty() {
            lines.push(format!(
                "{CONFIG} does not exist; copy crumbkit/standards' templates/dependabot.yml and keep an entry for each ecosystem below"
            ));
        }
        let updates = config.map_or(&[][..], |config| config.updates.as_slice());
        for ((ecosystem, folder), file) in &implied {
            let mut covered = false;
            for update in updates
                .iter()
                .filter(|update| update.ecosystem == *ecosystem)
            {
                if update.covers(folder)? {
                    covered = true;
                    break;
                }
            }
            if !covered {
                lines.push(format!(
                    "{ecosystem} has no entry for {folder}, which {file} implies"
                ));
            }
        }
        Ok(lines)
    }

    /// Returns why `update` lacks its security group, when its ecosystem
    /// has security updates.
    fn security_fault(&self, update: &Update) -> Option<String> {
        let security = self
            .ecosystems
            .iter()
            .find(|ecosystem| ecosystem.name == update.ecosystem)?
            .security;
        let groups = update
            .groups
            .values()
            .filter(|group| group.is_security() && group.is_all())
            .count();
        (security && groups != 1).then(|| {
            format!(
                "the {} entry for {} has {groups} groups with applies-to: security-updates and patterns [\"*\"], not 1",
                update.ecosystem,
                update.place()
            )
        })
    }
}

/// Returns why `update` breaks the version-updates check of `interval` and
/// `cooldown_days`.
fn version_faults(update: &Update, interval: &str, cooldown_days: u32) -> Vec<String> {
    let entry = format!("the {} entry for {}", update.ecosystem, update.place());
    let mut faults = Vec::new();
    match update.interval() {
        Some(set) if set == interval => {}
        Some(set) => faults.push(format!("{entry} checks {set}, not {interval}")),
        None => faults.push(format!("{entry} sets no schedule.interval")),
    }
    match update.cooldown_days() {
        Some(days) if days == cooldown_days => {}
        Some(days) => faults.push(format!(
            "{entry} has a cooldown of {days} days, not {cooldown_days}"
        )),
        None => faults.push(format!(
            "{entry} sets no cooldown.default-days, and it must be {cooldown_days}"
        )),
    }
    let versions: Vec<_> = update
        .groups
        .values()
        .filter(|group| !group.is_security())
        .collect();
    match versions.as_slice() {
        [only] if only.is_all() => {}
        _ => faults.push(format!(
            "{entry} has {} version groups, and it needs exactly one, whose patterns are [\"*\"]",
            versions.len()
        )),
    }
    faults
}

/// Returns the first [`NAMED_LINES`] of `lines` and a line that counts the
/// rest.
pub(crate) fn named(lines: Vec<String>) -> Vec<String> {
    let more = lines.len().saturating_sub(NAMED_LINES);
    let mut kept: Vec<String> = lines.into_iter().take(NAMED_LINES).collect();
    match more {
        0 => {}
        1 => kept.push("1 more line is left out.".to_owned()),
        more => kept.push(format!("{more} more lines are left out.")),
    }
    kept
}

impl fmt::Display for Dependabot {
    /// Writes what the check requires.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.check {
            Check::Ecosystems => f.write_str(
                ".github/dependabot.yml has an entry for every ecosystem and folder that the tracked files imply.",
            ),
            Check::VersionUpdates {
                interval,
                cooldown_days,
            } => write!(
                f,
                "Every .github/dependabot.yml entry checks {interval}, waits {cooldown_days} days and has one version group."
            ),
            Check::SecurityUpdates => f.write_str(
                "Every .github/dependabot.yml entry of an ecosystem with security updates has one security-updates group.",
            ),
        }
    }
}

/// Refuses `ecosystems`, an index's list, when an entry's name is not a
/// word or comes twice, or a file, root or unless name is not one trew
/// reads.
pub(crate) fn check_ecosystems(ecosystems: &[EcosystemEntry]) -> Result<(), String> {
    let mut names = BTreeSet::new();
    for ecosystem in ecosystems {
        let name = &ecosystem.name;
        if !is_word(name) {
            return Err(format!(
                "an ecosystem is named {name:?}, and a name is letters, digits, `.`, `_` and `-`"
            ));
        }
        if !names.insert(name.as_str()) {
            return Err(format!("the ecosystem {name} is listed twice"));
        }
        if ecosystem.files.is_empty() {
            return Err(format!("the ecosystem {name} has no files"));
        }
        for pattern in &ecosystem.files {
            glob::check_file_pattern(pattern)
                .map_err(|why| format!("the ecosystem {name} has the file {pattern:?}: {why}"))?;
        }
        for plain in ecosystem.roots.iter().chain(&ecosystem.unless) {
            if plain.is_empty() || plain.contains(['/', '*', '?', '[', ']', '\\']) {
                return Err(format!(
                    "the ecosystem {name} has the root or unless name {plain:?}, and it takes one file name, without a folder or a pattern"
                ));
            }
        }
    }
    Ok(())
}
