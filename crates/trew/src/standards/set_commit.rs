//! The commit of the standards set, which comes from the indexes (ADR 9).

use super::StandardsWarning;
use super::adopt::AdoptedIndex;
use super::index::GROUPS_REPOSITORY;

/// Returns the commit of `set` that every one of `indexes` was written
/// from. `None` when `set` is not the repository that an index's
/// `groups_commit` is a commit of, when there is no index, and when two
/// indexes name different commits, which adds a warning to `warnings`.
pub(super) fn set_commit(
    set: &str,
    indexes: &[AdoptedIndex],
    warnings: &mut Vec<StandardsWarning>,
) -> Option<String> {
    let first = indexes.first().filter(|_| set == GROUPS_REPOSITORY)?;
    let Some(other) = indexes
        .iter()
        .find(|index| index.groups_commit != first.groups_commit)
    else {
        return Some(first.groups_commit.clone());
    };
    let named: Vec<String> = indexes
        .iter()
        .map(|index| format!("{} names {}", index.path.display(), index.groups_commit))
        .collect();
    warnings.push(StandardsWarning::new(
        "mixed_commits",
        other.line,
        format!(
            "the indexes were written from different commits of {GROUPS_REPOSITORY}, so the report names no commit of the set: {}; write the older ones again with crumbkit/trew's scripts/write-index at the newest of these commits, keeping each standard's own commit",
            named.join(", ")
        ),
    ));
    None
}
