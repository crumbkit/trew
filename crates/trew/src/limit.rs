//! [`Limit`], the most words that each file of one name may hold, as a
//! standard's index or a `[[group]]` of standards.toml declares it, and how
//! `trew report` judges it against the repository's files.
//!
//! - A limit covers every file of its name that git tracks or would add, in
//!   any folder under the adoption map's, or under the repository's root
//!   for a `[[group]]`. A tracked file that the checkout no longer has is
//!   left out.
//! - Words are separated by whitespace and counted over the whole file.
//! - An `[[exception]]` of the adoption map that sets `max_words` replaces
//!   the limit for the files it names.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use schemars::JsonSchema;
use serde::Deserialize;

use crate::pin::is_plain;
use crate::rule::is_word;
use crate::standards::text_inside;
use crate::{Code, Found, Outcome, Standards};

mod counted;
#[cfg(test)]
mod tests;

pub use self::counted::{Counted, CountedFile, Uncounted};

/// Judges each rule of `standards` that has a word limit against the files
/// of the repository at `root`, and returns its result with the
/// [`Counted`] files: `fail` when a file is over its limit; `not_run` when
/// git cannot list the files (`trew::limits::unlisted`), no file has the
/// limit's name (`trew::limits::no_file`) or a file cannot be counted and
/// none is over (`trew::limits::unreadable`); and otherwise `pass`. A
/// results file never gives these rules a result;
/// [`crate::Supplied::add_document`] refuses one that does.
#[must_use]
pub fn judge_limits(root: &Path, standards: &Standards) -> Vec<Found> {
    standards
        .rules
        .iter()
        .filter_map(|rule| {
            let (outcome, counted) = rule.limit.as_ref()?.judge(root);
            let mut found = Found::new(rule.group.clone(), rule.id.clone(), None, outcome);
            found.counted = Some(counted);
            Some(found)
        })
        .collect()
}

/// One `[[limit]]` entry, as an index or a `[[group]]` writes it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct LimitEntry {
    /// The rule the limit judges: an id of the index's `[rules]`, or of the
    /// group's rules, such as `runbook-words`. A rule has one limit, and no
    /// pin beside it.
    pub(crate) rule: String,
    /// One file name, such as `RUNBOOK.md`, with no folder and no pattern.
    /// The limit covers every file of that name that git tracks or would
    /// add, in any folder under the adoption map's, or under the
    /// repository's root for a `[[group]]`.
    #[schemars(regex(pattern = r"^[^/\\*?\[\]]+$"))]
    pub(crate) files: String,
    /// The most words each of the files may hold, separated by whitespace
    /// and counted over the whole file.
    #[schemars(range(min = 1))]
    pub(crate) max_words: u32,
}

/// The most words that each file of one name may hold, and the rule that
/// the limit judges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limit {
    /// The rule's id within its group.
    rule: String,
    /// The name of the files.
    files: String,
    /// The folder the files are under, from the repository's root.
    folder: PathBuf,
    /// The most words each file may hold.
    max_words: u32,
    /// Each file, from the repository's root, whose limit an exception
    /// replaces.
    raised: BTreeMap<PathBuf, Raised>,
}

/// The limit that an exception sets for one file.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Raised {
    /// The most words the file may hold.
    max_words: u32,
    /// Why, in one line.
    reason: String,
}

impl Limit {
    /// Reads `entry`, whose files are under `folder` from the repository's
    /// root.
    pub(crate) fn from_entry(entry: &LimitEntry, folder: &Path) -> Result<Self, String> {
        let LimitEntry {
            rule,
            files,
            max_words,
        } = entry;
        if !is_word(rule) {
            return Err(format!(
                "a limit names the rule {rule:?}, and a rule's id is letters, digits, `.`, `_` and `-`"
            ));
        }
        if !is_plain(files) || files.contains(['/', '*', '?', '[', ']']) {
            return Err(format!(
                "the limit of {rule} has files = {files:?}, and it takes one file name, such as README.md, without a folder or a pattern"
            ));
        }
        if *max_words == 0 {
            return Err(format!(
                "the limit of {rule} has max_words = 0, and it must be a whole number of words above 0"
            ));
        }
        Ok(Self {
            rule: rule.clone(),
            files: files.clone(),
            folder: folder.to_path_buf(),
            max_words: *max_words,
            raised: BTreeMap::new(),
        })
    }

    /// Returns the rule's id within its group.
    #[must_use]
    pub fn rule(&self) -> &str {
        &self.rule
    }

    /// Returns the name of the files that the limit covers.
    #[must_use]
    pub fn files(&self) -> &str {
        &self.files
    }

    /// Returns the most words each file may hold, unless an exception of
    /// the adoption map replaces it for that file.
    #[must_use]
    pub const fn max_words(&self) -> u32 {
        self.max_words
    }

    /// Replaces the limit of the file at `path`, relative to the limit's
    /// folder, with `max_words` for `reason`. It refuses a path that the
    /// limit cannot cover and one whose limit is already replaced.
    pub(crate) fn raise(&mut self, path: &str, max_words: u32, reason: &str) -> Result<(), String> {
        let rule = &self.rule;
        if !is_plain(path) || path.rsplit('/').next() != Some(self.files.as_str()) {
            return Err(format!(
                "the exception of {rule} sets max_words for {path:?}, and the limit covers only files named {}; name each one by its path from the map's folder",
                self.files
            ));
        }
        let raised = Raised {
            max_words,
            reason: reason.split_whitespace().collect::<Vec<_>>().join(" "),
        };
        if self.raised.insert(self.folder.join(path), raised).is_some() {
            return Err(format!(
                "an exception of {rule} sets max_words for {path} twice; keep one"
            ));
        }
        Ok(())
    }

    /// Judges the limit in the repository at `root`.
    fn judge(&self, root: &Path) -> (Outcome, Counted) {
        let mut counted = Counted::new(self.max_words);
        let not_run = |reason: &str, message: String| Outcome::NotRun {
            code: Code::trew("limits", reason),
            message,
        };
        let Some(listed) = crate::git::files_named(&root.join(&self.folder), &self.files) else {
            let message = format!(
                "git could not list the files named {}, so none was counted; run trew in a git checkout",
                self.files
            );
            return (not_run("unlisted", message), counted);
        };
        for file in listed {
            let file = self.folder.join(file);
            if crate::files::is_gone(&root.join(&file)) {
                continue;
            }
            match text_inside(root, &file) {
                Ok(text) => counted.files.push(self.count(file, &text)),
                Err(why) => counted.uncounted.push(Uncounted { file, why }),
            }
        }
        counted.sort();
        let outcome = if counted.files.iter().any(CountedFile::is_over) {
            Outcome::Fail {
                output: counted.to_string(),
            }
        } else if let Some(why) = counted.uncounted_words() {
            not_run(
                "unreadable",
                format!("{why}; fix it, so that trew can count its words"),
            )
        } else if counted.files.is_empty() {
            let under = if self.folder.as_os_str().is_empty() {
                String::new()
            } else {
                format!(" under {}", self.folder.display())
            };
            let message = format!(
                "no file{under} is named {}, so there is nothing to count; add the file, or remove the rule",
                self.files
            );
            not_run("no_file", message)
        } else {
            Outcome::Pass
        };
        (outcome, counted)
    }

    /// Returns the count of `file`, from the repository's root, which holds
    /// `text`.
    fn count(&self, file: PathBuf, text: &str) -> CountedFile {
        let raised = self.raised.get(&file);
        CountedFile {
            words: u64::try_from(text.split_whitespace().count()).unwrap_or(u64::MAX),
            max_words: raised.map_or(self.max_words, |raised| raised.max_words),
            reason: raised.map(|raised| raised.reason.clone()),
            file,
        }
    }
}

impl fmt::Display for Limit {
    /// Writes what the limit requires, such as `Each file named RUNBOOK.md
    /// holds at most 800 words.`
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Each file named {} holds at most {} words.",
            self.files, self.max_words
        )
    }
}
