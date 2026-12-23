//! Reading and linting `standards.toml` (`trew/standards/v3`) and the
//! files it adopts into [`Standards`]. Nothing here runs a rule's check.

mod adopt;
mod adoption;
mod declared;
mod entries;
pub(crate) mod file;
pub(crate) mod index;
mod jobs;
mod layout;
mod paths;
mod pinned;
mod set_commit;
mod starter;
mod suites;

use std::fmt;
use std::io;
use std::path::{Component, Path, PathBuf};

pub use self::layout::{LAYOUT_WARN_PERCENT, Layout, SizeWarning, size_warnings};
pub use self::pinned::PinnedStandard;
pub use self::starter::STARTER;
use crate::{Code, Group, Job, Rule, Suite, Unbound};

#[cfg(test)]
mod tests;

/// The name of the file trew reads at the repository's root.
pub const STANDARDS_FILE: &str = "standards.toml";

/// The `schema` standards.toml holds.
pub const STANDARDS_SCHEMA: &str = "trew/standards/v3";

/// The `schema` of the earlier standards.toml, which trew still reads and
/// which has no `[[job]]`.
pub(crate) const STANDARDS_SCHEMA_V2: &str = "trew/standards/v2";

/// The `schema` of the first standards.toml, which trew still reads and
/// which has no `[[job]]`, no `[[opt_out]]` and no `[[not_applicable]]`.
pub(crate) const STANDARDS_SCHEMA_V1: &str = "trew/standards/v1";

/// The group of the rules standards.toml writes itself.
pub const LOCAL_GROUP: &str = "local";

/// The name no group may take: the report names each group
/// `/rules/groups/<name>`, so the rules of a group `groups` would share
/// their ids with the groups.
pub(crate) const RESERVED_GROUP: &str = "groups";

/// What standards.toml declares, with the rules of every file it adopts.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Standards {
    /// The repository's name, such as `acme/widgets`.
    pub repository: String,
    /// The standards set, such as `acme/standards`.
    pub set: String,
    /// Each adopted file, from the repository's root, in `[[adopt]]` order.
    pub adopted: Vec<PathBuf>,
    /// The version and commit of each adopted standard, in `[[adopt]]`
    /// order. Two maps of one standard give one entry when they pin the
    /// same version and commit, and otherwise one each.
    pub pinned: Vec<PinnedStandard>,
    /// Every declared rule: each adopted file's, in `[[adopt]]` order, then
    /// the `[[rule]]` entries, then the rule of each `[[group]]` pin and
    /// limit.
    pub rules: Vec<Rule>,
    /// Every rule of an adopted standard that no binding measures, in the
    /// order of the standards and then of their indexes' rule ids: each
    /// that `[[opt_out]]` or `[[not_applicable]]` declares and, from a
    /// `trew/index/v3` or `v4` index, each of a profile that no map adopts and each
    /// of an adopted profile that nothing accounts for.
    pub unbound: Vec<Unbound>,
    /// Every group: each adopted standard, each concern group that an
    /// adopted rule or a suite names and no `[[group]]` declares, each
    /// `[[group]]`, then `local`.
    pub groups: Vec<Group>,
    /// Each `[[suite]]`, in the order of the entries.
    pub suites: Vec<Suite>,
    /// Each `[[job]]`, in the order of the entries.
    pub jobs: Vec<Job>,
    /// The commit of `set` that the adopted indexes were written from, when
    /// `set` is `crumbkit/standards`, whose commit each index names, and
    /// every index names the same one.
    pub set_commit: Option<String>,
    /// The `[layout]` table, if any.
    pub layout: Option<Layout>,
    /// What standards.toml declares that trew reads but warns about, in
    /// the order trew found it. A warning never refuses the file.
    pub warnings: Vec<StandardsWarning>,
}

/// Something standards.toml declares that trew reads but warns about: an
/// adopted map that names no index, an adopted rule missing from its
/// standard's index, a concern group that two indexes, or an index and
/// a `[[group]]`, title differently, or indexes written from different
/// commits of the standards set.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct StandardsWarning {
    /// Why, such as `trew::standards::not_indexed`.
    pub code: Code,
    /// The file, from the repository's root.
    pub file: PathBuf,
    /// The line, from 1.
    pub line: Option<usize>,
    /// What trew did and what to do next, as one or two sentences.
    pub message: String,
}

impl StandardsWarning {
    /// Returns the warning `trew::standards::<reason>` in standards.toml
    /// at `line`.
    pub(crate) fn new(reason: &str, line: usize, message: String) -> Self {
        Self {
            code: Code::trew("standards", reason),
            file: PathBuf::from(STANDARDS_FILE),
            line: Some(line),
            message,
        }
    }
}

impl fmt::Display for StandardsWarning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "{}:{line}: {}", self.file.display(), self.message),
            None => write!(f, "{}: {}", self.file.display(), self.message),
        }
    }
}

/// Why standards.toml, or a file it adopts, is refused.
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

impl Standards {
    /// Returns the declared rule named `name`, such as `local/readme`.
    #[must_use]
    pub fn rule(&self, name: &str) -> Option<&Rule> {
        self.rules.iter().find(|rule| rule.name() == name)
    }

    /// Returns the group `name`.
    #[must_use]
    pub fn group(&self, name: &str) -> Option<&Group> {
        self.groups.iter().find(|group| group.name == name)
    }

    /// Returns the suite `name`.
    #[must_use]
    pub fn suite(&self, name: &str) -> Option<&Suite> {
        self.suites.iter().find(|suite| suite.name == name)
    }
}

/// Reads and lints `standards.toml` at `root` and each file it adopts,
/// running nothing it names.
///
/// # Errors
///
/// Returns a [`StandardsError`] with the code `trew::standards::<reason>`:
/// `missing` when there is no standards.toml; `unreadable` when it, an
/// adopted file, an index or a layout folder cannot be read; `invalid` when it is
/// not TOML, holds an unknown key or a wrong value, names a layout
/// folder outside the repository, names a path with a control character, a
/// line or paragraph separator or a format character other than the
/// zero-width joiner and non-joiner, or declares a malformed `[[group]]` pin,
/// `[[group]]` limit, `[[suite]]` or `[[job]]`, a `[[job]]` in a file
/// older than `trew/standards/v3`, or a `[[job]]` that judges a rule trew
/// report judges itself; `duplicate_id` for a rule id, group name, suite
/// name or job name given twice; `unknown_group` for a suite in a group that no index titles
/// and no `[[group]]` declares; `adopted_outside` for an adopted file whose
/// path is absolute, has a `..` component or resolves outside `root`, and
/// the same for an index;
/// `adopted_missing` for an adopted file that does not exist;
/// `unknown_format` for one whose `schema` is not
/// `<standard>/adoption/v1`; `index_missing` for an index that does not
/// exist; `index_invalid` for one of version 1 or one that breaks its
/// schema; `index_mismatch` for one of another standard than its map's, or
/// a second index of one standard; `adopted_invalid` for an adopted file
/// that breaks its schema, holds a malformed `[[exception]]` with
/// `max_words`, or whose standard has a name trew keeps or a concern
/// group's; `unknown_rule` for a
/// review that names no declared rule, or a `[[job]]` that judges an id
/// which is neither a declared rule nor a case of a `[[suite]]`; and
/// `layout_missing` for a layout
/// folder that does not exist.
pub fn read(root: &Path) -> Result<Standards, StandardsError> {
    let name = Path::new(STANDARDS_FILE);
    let text = match crate::files::read_text(&root.join(name)) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Err(StandardsError::new(
                "missing",
                name,
                None,
                format!(
                    "there is no {STANDARDS_FILE} in {}, so trew has no rules to read",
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
    parse(root, &text)
}

/// Parses `text`, the standards.toml of the repository at `root`, and lints
/// it as [`read`] does. Each adopted file and layout folder is still read
/// under `root`, because standards.toml names them by path; a caller that
/// already holds standards.toml's text passes it here instead of having
/// trew read it again.
///
/// # Errors
///
/// Returns a [`StandardsError`] with each code [`read`] gives except
/// `missing`, and `unreadable` only for an adopted file or a layout folder.
pub fn parse(root: &Path, text: &str) -> Result<Standards, StandardsError> {
    let name = Path::new(STANDARDS_FILE);
    let file = file::parse(text, name)?;
    paths::check(&file, text)?;
    let layout = file
        .layout
        .as_ref()
        .map(|entry| layout::read(root, entry.get_ref(), text, entry.span().start))
        .transpose()?;
    let adopted = adopt::read_all(root, &file, text)?;
    let local = entries::rules(&file, text)?;
    let mut warnings = adopted.warnings;
    let (supplied, judged) =
        entries::groups(&file, text, &adopted.groups, &adopted.titles, &mut warnings)?;
    let suites = suites::suites(&file, text, &adopted.standards, &adopted.titles, &supplied)?;
    let set_commit = set_commit::set_commit(file.set.get_ref(), &adopted.indexes, &mut warnings);
    let unbound = declared::unbound(&file, text, &adopted.catalogues, &adopted.rules)?;
    let mut rules = adopted.rules;
    rules.extend(local);
    rules.extend(judged);
    entries::apply_reviews(&file, text, &mut rules)?;
    let jobs = jobs::jobs(&file, text, &rules, &suites)?;
    let mut standards = adopted.groups;
    for rule in &unbound {
        if !standards.contains(&rule.group) {
            standards.push(rule.group.clone());
        }
    }
    let mut groups: Vec<Group> = standards
        .iter()
        .map(|group| Group::new(group.clone(), group.clone(), false))
        .collect();
    let concerns = rules
        .iter()
        .map(|rule| &rule.concern)
        .chain(unbound.iter().map(|rule| &rule.concern))
        .filter_map(Option::as_deref);
    groups.extend(concern_groups(
        concerns,
        &suites,
        &supplied,
        &adopted.titles,
    ));
    groups.extend(supplied);
    groups.push(Group::new(LOCAL_GROUP, "Local rules", false));
    Ok(Standards {
        repository: file.repository.into_inner(),
        set: file.set.into_inner(),
        adopted: file
            .adopt
            .iter()
            .map(|entry| PathBuf::from(&entry.get_ref().file))
            .collect(),
        pinned: adopted.pinned,
        rules,
        unbound,
        groups,
        suites,
        jobs,
        set_commit,
        layout,
        warnings,
    })
}

/// Returns each concern group of `named`, the concern groups of the rules,
/// or that a suite of `suites` names, that no group of `declared` is, in
/// the order of the first rule, and then the first suite, that names it,
/// with its title from `titles`. A concern group that neither names is left
/// out, so the report lists no empty row.
fn concern_groups<'a>(
    named: impl Iterator<Item = &'a str>,
    suites: &'a [Suite],
    declared: &[Group],
    titles: &std::collections::BTreeMap<String, String>,
) -> Vec<Group> {
    let mut groups: Vec<Group> = Vec::new();
    let by_suites = suites.iter().flat_map(|suite| &suite.groups);
    for concern in named.chain(by_suites.map(String::as_str)) {
        if groups.iter().any(|group| group.name == concern)
            || declared.iter().any(|group| group.name == concern)
        {
            continue;
        }
        let title = titles.get(concern).map_or(concern, String::as_str);
        groups.push(Group::new(concern, title, false));
    }
    groups
}

/// Where a path that standards.toml names resolves.
pub(crate) enum Inside {
    /// Inside the repository, at this resolved path.
    Yes(PathBuf),
    /// The path is absolute, has a `..` component, or resolves outside the
    /// repository's root.
    Outside,
    /// The path could not be resolved.
    Io(io::Error),
}

/// Resolves `path` under `root`, refusing a path that leaves the root,
/// lexically or through a link. trew reads only what the repository's own
/// authors wrote, never a file beside the checkout.
pub(crate) fn inside(root: &Path, path: &Path) -> Inside {
    let lexically_inside = path
        .components()
        .all(|component| matches!(component, Component::Normal(_) | Component::CurDir));
    if !lexically_inside {
        return Inside::Outside;
    }
    let resolved_root = match crate::files::canonical(root) {
        Ok(resolved) => resolved,
        Err(error) => return Inside::Io(error),
    };
    match crate::files::canonical(&root.join(path)) {
        Ok(resolved) if resolved.starts_with(&resolved_root) => Inside::Yes(resolved),
        Ok(_) => Inside::Outside,
        Err(error) => Inside::Io(error),
    }
}

/// Reads the file at `path`, from the repository's `root`, as UTF-8, or
/// returns why it cannot, as a sentence without a full stop that names the
/// file: it leaves the repository, is missing, is not a regular file, or is
/// not UTF-8.
pub(crate) fn text_inside(root: &Path, path: &Path) -> Result<String, String> {
    let file = path.display();
    let resolved = match inside(root, path) {
        Inside::Yes(resolved) => resolved,
        Inside::Outside => return Err(format!("{file} resolves outside the repository")),
        Inside::Io(error) => return Err(format!("{file} cannot be read: {error}")),
    };
    if !crate::files::is_file(&resolved) {
        return Err(format!("{file} is not a regular file"));
    }
    let bytes = crate::files::read_bytes(&resolved)
        .map_err(|error| format!("{file} cannot be read: {error}"))?;
    String::from_utf8(bytes).map_err(|_| format!("{file} is not UTF-8"))
}
