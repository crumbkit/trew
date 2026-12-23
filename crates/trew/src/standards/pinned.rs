//! The version and commit of each adopted standard, which the report
//! writes as `standards` (ADR 14). An adoption map's `standards` key names
//! them; a map without the key takes the commit of its standard's index.

use super::adoption::MapPin;
use crate::rule::is_word;

/// The fewest and the most hex digits of a commit that an adoption map
/// names, from git's short form to a SHA-256 commit.
const COMMIT_DIGITS: std::ops::RangeInclusive<usize> = 7..=64;

/// The version of a standard that a repository pins: what one or more of
/// the repository's adoption maps name.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct PinnedStandard {
    /// The standard, such as `acme-standards`.
    pub standard: String,
    /// The repository the standard comes from, such as
    /// `acme/acme-standards`, as the standard's index names it, or `None`
    /// when no map of the standard names an index or the index's `source`
    /// is not `<owner>/<name>`.
    pub source: Option<String>,
    /// The version the map names, such as `0.1.0` or `draft`, or `None`
    /// when it names none that trew can read.
    pub version: Option<String>,
    /// The commit of `source`, as 7 to 64 lowercase hex digits: the one the
    /// map names, or the index's when the map has no `standards` key. It is
    /// `None` when the map's is not such a commit, and when a map without
    /// the key has no index.
    pub commit: Option<String>,
}

/// Returns the pin of a map of `standard` that names `map`, where `index`
/// is the source and the commit of the standard's index.
pub(super) fn pinned(
    standard: String,
    map: Option<MapPin>,
    index: Option<(&str, &str)>,
) -> PinnedStandard {
    let MapPin { version, commit } = map.unwrap_or_else(|| MapPin {
        version: None,
        commit: index.map(|(_, commit)| commit.to_owned()),
    });
    PinnedStandard {
        standard,
        source: index
            .map(|(source, _)| source)
            .filter(|source| is_source(source))
            .map(str::to_owned),
        version,
        commit,
    }
}

/// Returns true when `text` is `<owner>/<name>`, each a word.
fn is_source(text: &str) -> bool {
    text.split_once('/')
        .is_some_and(|(owner, name)| is_word(owner) && is_word(name))
}

/// Returns true when `text` is a version: letters, digits, `.`, `_`, `-`
/// and `+`, starting with a letter or a digit.
pub(super) fn is_version(text: &str) -> bool {
    text.starts_with(|first: char| first.is_ascii_alphanumeric())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-+".contains(&byte))
}

/// Returns true when `text` is a commit, whole or short, in lowercase hex
/// digits.
pub(super) fn is_commit(text: &str) -> bool {
    COMMIT_DIGITS.contains(&text.len())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}
