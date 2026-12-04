//! Reading the files that standards.toml adopts, each with the reader its
//! `schema` names.

use std::collections::BTreeSet;
use std::io;
use std::path::Path;

use super::adoption::{self, Unread};
use super::concern::{self, Lookup};
use super::file::{File, line_of};
use super::{Inside, LOCAL_GROUP, RESERVED_GROUP, StandardsError, StandardsWarning, inside};
use crate::Rule;

/// The rules of every adopted file and their groups, in `[[adopt]]` order.
pub(super) struct Adopted {
    /// Every adopted rule.
    pub(super) rules: Vec<Rule>,
    /// Each group, once, in the order its first rule came.
    pub(super) groups: Vec<String>,
    /// Each adopted rule that trew's index of its standard lacks.
    pub(super) warnings: Vec<StandardsWarning>,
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
    for entry in &file.adopt {
        let line = Some(line_of(text, entry.span().start));
        let path = Path::new(&entry.get_ref().file);
        let at =
            |reason: &str, message: String| StandardsError::new(reason, standards, line, message);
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
        let adopted_text = crate::files::read_text(&resolved).map_err(|error| {
            at(
                "unreadable",
                format!(
                    "the adopted file {} cannot be read: {error}",
                    path.display()
                ),
            )
        })?;
        let schema = schema_of(&adopted_text).ok_or_else(|| {
            at(
                "adopted_invalid",
                format!(
                    "the adopted file {} is not TOML with a top-level `schema` string",
                    path.display()
                ),
            )
        })?;
        let rules = adoption::read(&schema, &adopted_text).map_err(|unread| match unread {
            Unread::UnknownSchema(schema) => at(
                "unknown_format",
                format!(
                    "the adopted file {} has the schema {schema:?}, and trew reads {}",
                    path.display(),
                    adoption::known()
                ),
            ),
            Unread::Invalid(message) => at(
                "adopted_invalid",
                format!("the adopted file {}: {message}", path.display()),
            ),
        })?;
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
            match concern::lookup(&rule.group, &rule.id) {
                Lookup::Group(group) => rule.concern = Some(group),
                Lookup::Missing { commit } => adopted.warnings.push(StandardsWarning::new(
                    "not_indexed",
                    line_of(text, entry.span().start),
                    format!(
                        "{} is not in trew's index of {} at commit {commit}, so the report shows it only under {}; a trew release with a newer index puts it in its concern group",
                        rule.name(),
                        rule.group,
                        rule.group
                    ),
                )),
                Lookup::NoIndex => {}
            }
            adopted.rules.push(rule);
        }
    }
    Ok(adopted)
}

/// Returns the top-level `schema` string of the TOML `text`.
fn schema_of(text: &str) -> Option<String> {
    let table: toml::Table = text.parse().ok()?;
    table.get("schema")?.as_str().map(str::to_owned)
}
