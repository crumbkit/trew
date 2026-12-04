//! Reading `standards.toml` (`trew/standards/v1`) and the files it adopts
//! into [`Declarations`].

mod adopt;
mod entries;
mod file;
mod starter;

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

pub use self::starter::STARTER;
use crate::{Code, Group, Import, Registry, Rule};

#[cfg(test)]
mod tests;

/// The name of the file trew reads at the repository's root.
pub const STANDARDS_FILE: &str = "standards.toml";

/// The `schema` standards.toml holds.
pub const STANDARDS_SCHEMA: &str = "trew/standards/v1";

/// The group of the rules standards.toml writes itself.
pub const LOCAL_GROUP: &str = "local";

/// The name no group may take: the report names each group
/// `/rules/groups/<name>`, so the rules of a group `groups` would share
/// their ids with the groups.
pub(crate) const RESERVED_GROUP: &str = "groups";

/// What standards.toml declares, with the rules of every file it adopts.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Declarations {
    /// The repository's name, such as `acme/widgets`.
    pub repository: String,
    /// The standards set, such as `acme/standards`.
    pub set: String,
    /// Every rule: each adopted file's, in `[[adopt]]` order, then the
    /// `[[rule]]` entries.
    pub rules: Vec<Rule>,
    /// Every `[[import]]` entry.
    pub imports: Vec<Import>,
    /// Every group: each adopted standard, each import, then `local`.
    pub groups: Vec<Group>,
}

/// Why standards.toml, or a file it adopts, cannot be read. Nothing runs.
#[derive(Debug)]
#[non_exhaustive]
pub struct StandardsError {
    /// Why, such as `trew::standards::duplicate_id`.
    pub code: Code,
    /// The file, from the repository's root.
    pub file: PathBuf,
    /// The line, from 1, when the problem has one.
    pub line: Option<usize>,
    /// What is wrong, as one sentence.
    pub message: String,
}

impl StandardsError {
    /// Returns the error `trew::standards::<reason>` in `file` at `line`.
    pub(crate) fn new(reason: &str, file: &Path, line: Option<usize>, message: String) -> Self {
        Self {
            code: Code::trew("standards", reason),
            file: file.to_path_buf(),
            line,
            message,
        }
    }
}

impl fmt::Display for StandardsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "{}:{line}: {}", self.file.display(), self.message),
            None => write!(f, "{}: {}", self.file.display(), self.message),
        }
    }
}

impl std::error::Error for StandardsError {}

/// Reads `standards.toml` at `root`, and each file it adopts with the
/// format of `registry` that its `schema` names.
///
/// # Errors
///
/// Returns a [`StandardsError`] with the code `trew::standards::<reason>`:
/// `missing` when there is no standards.toml, `unreadable` when it cannot
/// be read, `invalid` when it is not TOML, holds an unknown key or a
/// wrong value, or names an import `groups`, `layout_unsupported` for a
/// `[layout]` table, `unknown_kind` for a check kind and `unknown_source`
/// for an import kind that `registry` lacks, `duplicate_id` for a rule id
/// given twice in a group, `adopted_outside` for an adopted file whose
/// path is absolute, has a `..` component or resolves outside `root`,
/// `adopted_missing` for an adopted file that does not exist,
/// `unknown_format` for one whose `schema` no format reads, and
/// `adopted_invalid` for one its format refuses.
pub fn read(root: &Path, registry: &Registry) -> Result<Declarations, StandardsError> {
    let name = Path::new(STANDARDS_FILE);
    let text = match crate::files::read_text(&root.join(name)) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Err(StandardsError::new(
                "missing",
                name,
                None,
                format!(
                    "there is no {STANDARDS_FILE} in {}, so trew has no rules to check",
                    root.display()
                ),
            ));
        }
        Err(error) => {
            return Err(StandardsError::new(
                "unreadable",
                name,
                None,
                format!("{STANDARDS_FILE} cannot be read: {error}"),
            ));
        }
    };
    let file = file::parse(&text, name)?;
    let mut adopted = adopt::read_all(root, &file, &text, registry)?;
    let local = entries::rules(&file, &text, registry)?;
    let imports = entries::imports(&file, &text, registry, &adopted.groups)?;
    entries::apply_reviews(&file, &text, &mut adopted.rules)?;
    let mut groups: Vec<Group> = adopted
        .groups
        .iter()
        .map(|group| Group::new(group.clone(), group.clone()))
        .collect();
    groups.extend(
        imports
            .iter()
            .map(|import| Group::new(import.name.clone(), import.name.clone())),
    );
    groups.push(Group::new(LOCAL_GROUP, "Local rules"));
    let mut rules = adopted.rules;
    rules.extend(local);
    Ok(Declarations {
        repository: file.repository.into_inner(),
        set: file.set.into_inner(),
        rules,
        imports,
        groups,
    })
}
