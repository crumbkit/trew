//! The concern groups that crumbkit's language standards share, such as
//! `language-version`, and trew's index of the group each rule of a
//! standard names.
//!
//! trew embeds crates/trew/standards/groups.toml, a copy of
//! crumbkit/standards' groups.toml, and one index per standard,
//! `crates/trew/standards/<standard>.toml`, which maps each rule id to its
//! group. scripts/refresh-standards writes all of them from named commits,
//! with scripts/write-index for each index, and each file names its commit.
//! A rule added to a standard after that commit reaches reports only after
//! the script runs again and trew is released. A standard trew does not
//! embed is looked up in the index its repository commits (index.rs).
//!
//! The files are read once, on first use. A copy that does not parse reads
//! as empty, so no rule gets a concern group; the tests read every copy and
//! fail first, and the next step is to run the script again.

use std::sync::LazyLock;

use serde::Deserialize;

use super::index::Index;

#[cfg(test)]
mod tests;

/// The embedded copy of crumbkit/standards' groups.toml.
const GROUPS: &str = include_str!("../../standards/groups.toml");

/// Each standard trew reads, with its embedded index, in the order of the
/// adoption schemas.
const INDEXES: [(&str, &str); 3] = [
    (
        "rust-standards",
        include_str!("../../standards/rust-standards.toml"),
    ),
    (
        "typescript-standards",
        include_str!("../../standards/typescript-standards.toml"),
    ),
    (
        "swift-standards",
        include_str!("../../standards/swift-standards.toml"),
    ),
];

/// One shared concern group, as crumbkit/standards' groups.toml lists it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub(crate) struct SharedGroup {
    /// The group's id, such as `language-version`.
    pub(crate) id: String,
    /// The group's title, such as `Language version`.
    pub(crate) title: String,
}

/// The embedded groups.toml.
#[derive(Debug, Default, Deserialize)]
struct GroupsFile {
    /// Each shared group, in the file's order.
    #[serde(default)]
    group: Vec<SharedGroup>,
}

/// What trew's index says about one rule of a standard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Lookup {
    /// The index names the rule's concern group.
    Group(String),
    /// The index of the standard, written from `commit`, lacks the rule.
    Missing {
        /// The standard's commit that the index was written from.
        commit: String,
    },
    /// trew holds no index of the standard.
    NoIndex,
}

/// The embedded groups.toml, read once.
static SHARED: LazyLock<GroupsFile> = LazyLock::new(|| toml::from_str(GROUPS).unwrap_or_default());

/// The embedded indexes, read once. An index that does not parse, or
/// names another standard than its file, is left out.
static READ_INDEXES: LazyLock<Vec<Index>> = LazyLock::new(|| {
    INDEXES
        .iter()
        .filter_map(|(standard, text)| {
            toml::from_str::<Index>(text)
                .ok()
                .filter(|index| index.standard == *standard)
        })
        .collect()
});

/// Returns the shared concern groups, in groups.toml's order.
pub(crate) fn shared_groups() -> &'static [SharedGroup] {
    &SHARED.group
}

/// Returns the commit of crumbkit/standards that groups.toml was copied
/// from, or an empty string when the copy names none.
#[cfg(test)]
pub(super) fn groups_commit() -> String {
    GROUPS
        .parse::<toml::Table>()
        .ok()
        .and_then(|table| table.get("commit")?.as_str().map(str::to_owned))
        .unwrap_or_default()
}

/// Returns trew's index of each standard it reads.
pub(super) fn indexes() -> &'static [Index] {
    &READ_INDEXES
}

/// Returns the shared concern group `id`.
pub(crate) fn shared_group(id: &str) -> Option<&'static SharedGroup> {
    shared_groups().iter().find(|group| group.id == id)
}

/// Returns what trew's index of `standard` says about the rule `id`.
pub(super) fn lookup(standard: &str, id: &str) -> Lookup {
    let Some(index) = indexes().iter().find(|index| index.standard == standard) else {
        return Lookup::NoIndex;
    };
    index.lookup(id)
}
