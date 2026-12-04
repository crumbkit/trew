//! Reading the files that standards.toml adopts, each with the reader its
//! `schema` names: a built-in standard with trew's embedded index, and any
//! other standard with the index the repository commits and names in
//! `[[adopt]] index` (ADR 6).

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};

use super::adoption::{self, Unread};
use super::concern::{self, Lookup};
use super::file::{Adopt, File, line_of};
use super::index::{self, Index};
use super::{Inside, LOCAL_GROUP, RESERVED_GROUP, StandardsError, StandardsWarning, inside};
use crate::Rule;

/// The rules of every adopted file and their groups, in `[[adopt]]` order.
pub(super) struct Adopted {
    /// Every adopted rule.
    pub(super) rules: Vec<Rule>,
    /// Each group, once, in the order its first rule came.
    pub(super) groups: Vec<String>,
    /// Each adopted rule that its standard's index lacks, or whose concern
    /// group trew's shared list lacks.
    pub(super) warnings: Vec<StandardsWarning>,
}

/// The index a map's rules are looked up in.
enum Indexed {
    /// trew's embedded index of a built-in standard.
    Embedded,
    /// The index the repository commits, at this path from its root.
    Committed(Index, PathBuf),
}

/// Reads each file that `file`, the standards.toml whose text is `text`,
/// adopts.
pub(super) fn read_all(root: &Path, file: &File, text: &str) -> Result<Adopted, StandardsError> {
    let standards = Path::new(super::STANDARDS_FILE);
    let mut adopted = Adopted {
        rules: Vec::new(),
        groups: Vec::new(),
        warnings: Vec::new(),
    };
    let mut names = BTreeSet::new();
    let mut index_paths: BTreeMap<String, PathBuf> = BTreeMap::new();
    for entry in &file.adopt {
        let line = line_of(text, entry.span().start);
        let path = Path::new(&entry.get_ref().file);
        let at = |reason: &str, message: String| {
            StandardsError::new(reason, standards, Some(line), message)
        };
        let (rules, indexed) = read_one(root, entry.get_ref(), &at)?;
        if let Indexed::Committed(index, index_path) = &indexed {
            check_one_index(&mut index_paths, index, index_path, &at)?;
        }
        for mut rule in rules {
            if rule.group == LOCAL_GROUP || rule.group == RESERVED_GROUP {
                return Err(at(
                    "adopted_invalid",
                    format!(
                        "the adopted file {} puts rules in the group {}, which trew keeps for itself",
                        path.display(),
                        rule.group
                    ),
                ));
            }
            if !names.insert(rule.name()) {
                return Err(at(
                    "duplicate_id",
                    format!(
                        "the rule {} is declared twice; the second is in {}",
                        rule.name(),
                        path.display()
                    ),
                ));
            }
            if !adopted.groups.contains(&rule.group) {
                adopted.groups.push(rule.group.clone());
            }
            if let Some(warning) = join_concern(&mut rule, &indexed, line) {
                adopted.warnings.push(warning);
            }
            adopted.rules.push(rule);
        }
    }
    Ok(adopted)
}

/// Reads the file that `entry` adopts into its rules, with the index they
/// are looked up in. `at` builds a refusal at the entry's line.
fn read_one(
    root: &Path,
    entry: &Adopt,
    at: &impl Fn(&str, String) -> StandardsError,
) -> Result<(Vec<Rule>, Indexed), StandardsError> {
    let path = Path::new(&entry.file);
    let text = read_map(root, path, at)?;
    let schema = schema_of(&text).ok_or_else(|| {
        at(
            "adopted_invalid",
            format!(
                "the adopted file {} is not TOML with a top-level `schema` string",
                path.display()
            ),
        )
    })?;
    let unread = |unread: Unread| match unread {
        Unread::UnknownSchema(schema) => unknown_format(path, &schema, at),
        Unread::Invalid(message) => at(
            "adopted_invalid",
            format!("the adopted file {}: {message}", path.display()),
        ),
    };
    match (adoption::built_in(&schema), &entry.index) {
        (Some(standard), Some(_)) => Err(at(
            "index_built_in",
            format!(
                "the adopted file {} is a map of {standard}, whose index trew embeds; remove `index`",
                path.display()
            ),
        )),
        (Some(_), None) => Ok((
            adoption::read(&schema, &text).map_err(unread)?,
            Indexed::Embedded,
        )),
        (None, None) => Err(unknown_format(path, &schema, at)),
        (None, Some(index_path)) => {
            let standard =
                adoption::standard_of(&schema).ok_or_else(|| unknown_format(path, &schema, at))?;
            check_name(path, standard, at)?;
            let index_path = PathBuf::from(index_path);
            let index = index::read(root, &index_path, at)?;
            check_index(&index, &index_path, standard, at)?;
            let rules = adoption::read_as(standard, &text).map_err(unread)?;
            Ok((rules, Indexed::Committed(index, index_path)))
        }
    }
}

/// Resolves and reads the adopted map at `path` under `root`.
fn read_map(
    root: &Path,
    path: &Path,
    at: &impl Fn(&str, String) -> StandardsError,
) -> Result<String, StandardsError> {
    let resolved = match inside(root, path) {
        Inside::Yes(resolved) => resolved,
        Inside::Outside => {
            return Err(at(
                "adopted_outside",
                format!(
                    "the adopted file {} is outside the repository; name a file under the repository's root, without `..`",
                    path.display()
                ),
            ));
        }
        Inside::Io(error) if error.kind() == io::ErrorKind::NotFound => {
            return Err(at(
                "adopted_missing",
                format!("the adopted file {} does not exist", path.display()),
            ));
        }
        Inside::Io(error) => {
            return Err(at(
                "unreadable",
                format!(
                    "the adopted file {} cannot be read: {error}",
                    path.display()
                ),
            ));
        }
    };
    crate::files::read_text(&resolved).map_err(|error| {
        at(
            "unreadable",
            format!(
                "the adopted file {} cannot be read: {error}",
                path.display()
            ),
        )
    })
}

/// Returns the refusal of the map at `path`, whose `schema` no reader
/// reads.
fn unknown_format(
    path: &Path,
    schema: &str,
    at: &impl Fn(&str, String) -> StandardsError,
) -> StandardsError {
    at(
        "unknown_format",
        format!(
            "the adopted file {} has the schema {schema:?}, and trew reads {}; for another standard, the schema is <standard>/adoption/v1 and the `[[adopt]]` entry names the standard's index in `index`",
            path.display(),
            adoption::known()
        ),
    )
}

/// Refuses the standard `standard` of the map at `path` when its name is
/// one trew keeps for itself or a shared concern group's id, because the
/// report names each group `/rules/groups/<name>`.
fn check_name(
    path: &Path,
    standard: &str,
    at: &impl Fn(&str, String) -> StandardsError,
) -> Result<(), StandardsError> {
    if standard == LOCAL_GROUP
        || standard == RESERVED_GROUP
        || concern::shared_group(standard).is_some()
    {
        return Err(at(
            "adopted_invalid",
            format!(
                "the adopted file {} is a map of the standard {standard}, a name trew keeps for its own groups",
                path.display()
            ),
        ));
    }
    Ok(())
}

/// Refuses `index`, read from `path`, unless it is the index of
/// `standard`, a standard trew does not embed.
fn check_index(
    index: &Index,
    path: &Path,
    standard: &str,
    at: &impl Fn(&str, String) -> StandardsError,
) -> Result<(), StandardsError> {
    if adoption::is_built_in(&index.standard) {
        return Err(at(
            "index_built_in",
            format!(
                "the index {} is of {}, whose index trew embeds; name the index of {standard}",
                path.display(),
                index.standard
            ),
        ));
    }
    if index.standard != standard {
        return Err(at(
            "index_mismatch",
            format!(
                "the index {} is of {}, and the adopted map is of {standard}; name the index of {standard}",
                path.display(),
                index.standard
            ),
        ));
    }
    Ok(())
}

/// Refuses `index`, read from `path`, when an earlier `[[adopt]]` entry
/// named another index of the same standard, so that one standard's rules
/// are never joined from two indexes or two commits; records it otherwise.
fn check_one_index(
    index_paths: &mut BTreeMap<String, PathBuf>,
    index: &Index,
    path: &Path,
    at: &impl Fn(&str, String) -> StandardsError,
) -> Result<(), StandardsError> {
    match index_paths.get(&index.standard) {
        Some(first) if first != path => Err(at(
            "index_mismatch",
            format!(
                "the index {} is a second index of {}, which {} already indexes; name one index for every map of a standard",
                path.display(),
                index.standard,
                first.display()
            ),
        )),
        Some(_) => Ok(()),
        None => {
            index_paths.insert(index.standard.clone(), path.to_path_buf());
            Ok(())
        }
    }
}

/// Gives `rule` the concern group its index names, or returns the warning
/// at standards.toml's `line` that leaves it under its standard only.
fn join_concern(rule: &mut Rule, indexed: &Indexed, line: usize) -> Option<StandardsWarning> {
    let lookup = match indexed {
        Indexed::Embedded => concern::lookup(&rule.group, &rule.id),
        Indexed::Committed(index, _) => index.lookup(&rule.id),
    };
    match (lookup, indexed) {
        (Lookup::Group(group), Indexed::Committed(_, path))
            if concern::shared_group(&group).is_none() =>
        {
            Some(StandardsWarning::new(
                "unknown_concern",
                line,
                format!(
                    "{} is in the concern group {group} in the index {}, which trew's list of concern groups lacks, so the report shows it only under {}; fix the index if it was edited by hand, or write it again with scripts/write-index, and if the group is new, a trew release with a newer list of groups puts it there",
                    rule.name(),
                    path.display(),
                    rule.group
                ),
            ))
        }
        (Lookup::Group(group), _) => {
            rule.concern = Some(group);
            None
        }
        (Lookup::Missing { commit }, Indexed::Embedded) => Some(StandardsWarning::new(
            "not_indexed",
            line,
            format!(
                "{} is not in trew's index of {} at commit {commit}, so the report shows it only under {}; a trew release with a newer index puts it in its concern group",
                rule.name(),
                rule.group,
                rule.group
            ),
        )),
        (Lookup::Missing { commit }, Indexed::Committed(_, path)) => Some(StandardsWarning::new(
            "not_indexed",
            line,
            format!(
                "{} is not in the index {} of {} at commit {commit}, so the report shows it only under {}; write the index again from a newer commit of the standard to put it in its concern group",
                rule.name(),
                path.display(),
                rule.group,
                rule.group
            ),
        )),
        (Lookup::NoIndex, _) => None,
    }
}

/// Returns the top-level `schema` string of the TOML `text`.
fn schema_of(text: &str) -> Option<String> {
    let table: toml::Table = text.parse().ok()?;
    table.get("schema")?.as_str().map(str::to_owned)
}
