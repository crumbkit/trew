//! Reading the `[[suite]]` entries of standards.toml.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::file::{File, SuiteEntry, line_of};
use super::{LOCAL_GROUP, RESERVED_GROUP, STANDARDS_FILE, StandardsError};
use crate::rule::is_word;
use crate::{Group, Suite};

/// Returns the suites that `file`, the standards.toml whose text is `text`,
/// declares. `standards` holds each adopted standard, `titles` each concern
/// group that an adopted index titles, and `declared` each `[[group]]`.
///
/// A results file names a case `<suite>/<case>` as it names a rule
/// `<group>/<id>`, so a suite's name is a word that no other suite, group
/// or standard has.
pub(super) fn suites(
    file: &File,
    text: &str,
    standards: &BTreeSet<String>,
    titles: &BTreeMap<String, String>,
    declared: &[Group],
) -> Result<Vec<Suite>, StandardsError> {
    let is_group =
        |name: &str| titles.contains_key(name) || declared.iter().any(|group| group.name == name);
    let mut names = BTreeSet::new();
    let mut suites = Vec::new();
    for entry in &file.suite {
        let line = line_of(text, entry.span().start);
        let entry = entry.get_ref();
        let name = entry.name.as_str();
        let at = |reason: &str, message: String| {
            StandardsError::new(reason, Path::new(STANDARDS_FILE), Some(line), message)
        };
        check_words(entry).map_err(|message| at("invalid", message))?;
        if name == LOCAL_GROUP || name == RESERVED_GROUP {
            return Err(at(
                "duplicate_id",
                format!("the suite name {name} is one trew keeps for its own groups; rename it"),
            ));
        }
        if standards.contains(name) || is_group(name) || !names.insert(name) {
            return Err(at(
                "duplicate_id",
                format!(
                    "the suite name {name} is taken by another suite, a group or an adopted standard; rename it"
                ),
            ));
        }
        if let Some(group) = entry.groups.iter().find(|group| !is_group(group)) {
            return Err(at(
                "unknown_group",
                format!(
                    "the suite {name} names the group {group:?}, which no adopted index titles and no [[group]] declares; name one that does, or declare it as a [[group]]"
                ),
            ));
        }
        suites.push(Suite::new(name, entry.groups.clone(), entry.cases.clone()));
    }
    Ok(suites)
}

/// Returns the sentence that refuses `entry` when its name or a case is not
/// a word, a list is empty, or a case repeats.
fn check_words(entry: &SuiteEntry) -> Result<(), String> {
    let name = &entry.name;
    if !is_word(name) {
        return Err(format!(
            "the suite name {name:?} is not letters, digits, `.`, `_` and `-`"
        ));
    }
    if entry.groups.is_empty() {
        return Err(format!(
            "the suite {name} has no group; name at least one in `groups`"
        ));
    }
    if entry.cases.is_empty() {
        return Err(format!(
            "the suite {name} has no case; name at least one in `cases`"
        ));
    }
    let mut cases = BTreeSet::new();
    for case in &entry.cases {
        if !is_word(case) {
            return Err(format!(
                "the suite {name} has the case {case:?}, and a case is letters, digits, `.`, `_` and `-`"
            ));
        }
        if !cases.insert(case) {
            return Err(format!("the suite {name} lists the case {case} twice"));
        }
    }
    Ok(())
}
