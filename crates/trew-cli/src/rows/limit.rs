//! The `limit` field of a row that `trew report --json` prints: what a
//! rule's word limit counted, taken from the library's [`Counted`].

use schemars::JsonSchema;
use serde::Serialize;
use trew::{Counted, Judged};

/// The word limit of a rule and what it counted.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[non_exhaustive]
pub struct RowLimit {
    /// The limit as the standard or the `[[group]]` declares it, which an
    /// exception may replace for a file.
    pub max_words: u32,
    /// Each file that was counted, the one furthest over its limit first, or
    /// else the one nearest to it. An empty file is here with 0 words.
    pub files: Vec<LimitedFile>,
    /// Each file that could not be counted. It is absent when there is none.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub uncounted: Vec<UncountedFile>,
    /// Why the rule is `not_readable`: `trew::limits::no_file` when no file
    /// has the limit's name, `trew::limits::unlisted` when git cannot list
    /// the files, or `trew::limits::unreadable` when a file could not be
    /// counted and none is over. It is absent in any other state.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
}

/// One file that a word limit counted.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[non_exhaustive]
pub struct LimitedFile {
    /// The file, from the repository's root.
    pub file: String,
    /// The words it holds, separated by whitespace.
    pub words: u64,
    /// The most words it may hold.
    pub max_words: u32,
    /// Why an exception of the adoption map replaces the declared limit for
    /// this file. It is absent when none does.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
}

/// One file that a word limit covers and trew could not count.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[non_exhaustive]
pub struct UncountedFile {
    /// The file, from the repository's root.
    pub file: String,
    /// Why it could not be counted, such as `docs/NOTES.md is not UTF-8`.
    pub why: String,
}

impl RowLimit {
    /// Returns the field of `rule`, or `None` when it has no word limit.
    pub(super) fn of(rule: &Judged) -> Option<Self> {
        let Counted {
            max_words,
            files,
            uncounted,
            ..
        } = rule.counted.as_ref()?;
        Some(Self {
            max_words: *max_words,
            files: files
                .iter()
                .map(|counted| LimitedFile {
                    file: counted.file.display().to_string(),
                    words: counted.words,
                    max_words: counted.max_words,
                    reason: counted.reason.clone(),
                })
                .collect(),
            uncounted: uncounted
                .iter()
                .map(|uncounted| UncountedFile {
                    file: uncounted.file.display().to_string(),
                    why: uncounted.why.clone(),
                })
                .collect(),
            code: rule.code().map(|code| code.as_str().to_owned()),
        })
    }
}
