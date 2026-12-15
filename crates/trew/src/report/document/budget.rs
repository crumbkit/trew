//! The budget fields of a report's rule, which a rule with a word limit
//! fills and any other rule leaves empty.

use serde_json::{Value, json};

use crate::{CountedFile, Judged, Verdict};

/// The most files each list of a rule holds, as the report's schema says.
const LISTED: usize = 20;

/// The budget fields of one rule.
#[derive(Default)]
pub(super) struct Budget {
    /// The limit as declared.
    pub(super) checker: Value,
    /// The words of the first file.
    pub(super) used: Option<u64>,
    /// The limit of the first file.
    pub(super) max: Option<u32>,
    /// The files that were counted.
    pub(super) files: List,
    /// The files over their limit, with their words.
    pub(super) over: List,
}

/// A list of files, cut to what the schema allows.
#[derive(Default)]
pub(super) struct List {
    /// The files listed.
    pub(super) listed: Vec<Value>,
    /// How many files are left out.
    pub(super) omitted: usize,
}

impl Budget {
    /// Returns the budget fields of `result`.
    pub(super) fn of(result: &Judged) -> Self {
        let Some(counted) = &result.counted else {
            return Self::default();
        };
        let first = counted
            .files
            .first()
            .filter(|_| result.verdict != Verdict::Unreadable);
        Self {
            checker: json!({
                "check": "budget",
                "unit": "words",
                "max": counted.max_words,
                "per": "file",
            }),
            used: first.map(|file| file.words),
            max: Some(first.map_or(counted.max_words, |file| file.max_words)),
            files: List::of(counted.files.iter(), |_, path| Value::from(path)),
            over: List::of(
                counted.files.iter().filter(|file| file.is_over()),
                |file, path| json!({ "file": path, "used": file.words }),
            ),
        }
    }
}

impl List {
    /// Returns the first files of `files`, each as `value` writes it with
    /// its path, and the number left out: those past [`LISTED`], and those
    /// whose path the schema refuses.
    fn of<'a>(
        files: impl Iterator<Item = &'a CountedFile>,
        value: impl Fn(&CountedFile, String) -> Value,
    ) -> Self {
        let mut list = Self::default();
        for file in files {
            match path(file) {
                Some(path) if list.listed.len() < LISTED => list.listed.push(value(file, path)),
                Some(_) | None => list.omitted += 1,
            }
        }
        list
    }
}

/// Returns the path of `file` as the report writes one, from the
/// repository's root with a leading `/`, or `None` when it is not UTF-8 or
/// holds whitespace, `{` or `}`, which the schema refuses.
fn path(file: &CountedFile) -> Option<String> {
    let path = file.file.to_str()?;
    (!path.contains(|character: char| character.is_whitespace() || "{}".contains(character)))
        .then(|| format!("/{path}"))
}
