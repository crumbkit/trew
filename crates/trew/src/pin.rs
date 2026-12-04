//! [`Pin`], where a repository pins the release of a tool or a language,
//! as a standard's index or a `[[group]]` of standards.toml declares it,
//! and how `trew report` judges it against the repository's files.
//!
//! A pin names a rule, a file, the place in the file where the release
//! sits and the release's shape. Its format and its reading are the ones a
//! standard's `profiles/pins.toml` describes:
//!
//! - The file is read as UTF-8 and split into lines at `\n`, and each line
//!   loses its `\r` characters. Whitespace means space, tab, vertical tab
//!   and form feed.
//! - `key`: the value at the dotted key path is a string, and the whole
//!   string is the release.
//! - `line = "first"`: the release starts the first line, and only
//!   whitespace follows it.
//! - `prefix`: the line starts with the prefix, in which each run of
//!   whitespace matches any run of whitespace, including none. Whitespace
//!   after the prefix is skipped, the release follows, and anything may
//!   follow the release. With `line = "first"` only the first line counts;
//!   otherwise the first line that starts with the prefix counts.
//! - A missing file, a file that is not a regular file and a file that
//!   cannot be read fail the pin.

use std::fmt;
use std::path::{Path, PathBuf};

use schemars::JsonSchema;
use serde::Deserialize;

use crate::rule::is_word;
use crate::standards::{Inside, inside};
use crate::{Found, Outcome, Standards};

mod release;
#[cfg(test)]
mod tests;

use self::release::Release;

/// Judges each rule of `standards` that has a pin against the files of the
/// repository at `root`, and returns its result: `pass` when every pin
/// holds, and otherwise `fail` with an output that names each file whose
/// pin fails and why. A results file never gives these rules a result;
/// [`crate::Supplied::add_document`] refuses one that does.
#[must_use]
pub fn judge_pins(root: &Path, standards: &Standards) -> Vec<Found> {
    standards
        .rules
        .iter()
        .filter(|rule| !rule.pins.is_empty())
        .map(|rule| {
            let failures: Vec<String> = rule
                .pins
                .iter()
                .filter_map(|pin| pin.judge(root).err())
                .collect();
            let outcome = if failures.is_empty() {
                Outcome::Pass
            } else {
                Outcome::Fail {
                    output: failures.join("; "),
                }
            };
            Found::new(rule.group.clone(), rule.id.clone(), None, outcome)
        })
        .collect()
}

/// One `[[pin]]` entry, as an index or a `[[group]]` writes it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct PinEntry {
    /// The rule the pin judges: an id of the index's `[rules]`, or of the
    /// group's rules, such as `BASE-58`.
    pub(crate) rule: String,
    /// The file, relative to the folder of the adoption map, or to the
    /// repository's root for a `[[group]]`, as `/`-separated names. No
    /// name is empty, `.` or `..`, and the path holds no backslash and
    /// starts with no drive letter.
    pub(crate) file: String,
    /// A dotted path of bare TOML keys, such as `toolchain.channel`, whose
    /// string is the release. It takes neither `line` nor `prefix`.
    #[serde(default)]
    pub(crate) key: Option<String>,
    /// `first`: the release sits on the file's first line.
    #[serde(default)]
    #[schemars(extend("const" = "first"))]
    pub(crate) line: Option<String>,
    /// Text that starts the line before the release, such as
    /// `// swift-tools-version:`.
    #[serde(default)]
    pub(crate) prefix: Option<String>,
    /// The release's shape: `x.y.z`, `x.y` or `x.y[.z]`, each letter a run
    /// of ASCII digits, optionally led by letters in brackets that may or
    /// may not be present, such as `[v]x.y.z`.
    #[schemars(regex(pattern = r"^(\[[A-Za-z]+\])?(x\.y\.z|x\.y|x\.y\[\.z\])$"))]
    pub(crate) release: String,
}

/// Where a pin's release sits in its file.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Place {
    /// The string at this dotted key path.
    Key(String),
    /// The start of the first line.
    FirstLine,
    /// After this prefix, on the first line when `first_line` is true, or
    /// on the first line that starts with it.
    Prefix {
        /// The prefix as declared.
        prefix: String,
        /// Whether only the first line counts.
        first_line: bool,
    },
}

/// Where a repository pins a release, and the rule the pin judges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pin {
    /// The rule's id within its group, such as `BASE-58`.
    rule: String,
    /// The file as the pin names it.
    named: String,
    /// The file from the repository's root.
    file: PathBuf,
    /// Where the release sits.
    place: Place,
    /// The release's shape as declared, such as `[v]x.y.z`.
    shape: String,
    /// The release's shape, read.
    release: Release,
}

/// Returns true when `character` is whitespace as a pin reads it: space,
/// tab, vertical tab or form feed.
const fn is_space(character: char) -> bool {
    matches!(character, ' ' | '\t' | '\u{b}' | '\u{c}')
}

impl Pin {
    /// Reads `entry`, whose file is relative to `folder` from the
    /// repository's root.
    pub(crate) fn from_entry(entry: &PinEntry, folder: &Path) -> Result<Self, String> {
        if !is_word(&entry.rule) {
            return Err(format!(
                "a pin names the rule {:?}, and a rule's id is letters, digits, `.`, `_` and `-`",
                entry.rule
            ));
        }
        if !is_plain(&entry.file) {
            return Err(format!(
                "the pin of {} names the file {:?}, which is not a relative path of `/`-separated names without an empty name, `.` or `..`, a backslash or a drive letter",
                entry.rule, entry.file
            ));
        }
        let place = place_of(entry)?;
        let release = Release::parse(&entry.release).ok_or_else(|| {
            format!(
                "the pin of {} has the release {:?}, which is not x.y.z, x.y or x.y[.z], optionally led by letters in brackets such as [v]",
                entry.rule, entry.release
            )
        })?;
        Ok(Self {
            rule: entry.rule.clone(),
            named: entry.file.clone(),
            file: folder.join(&entry.file),
            place,
            shape: entry.release.clone(),
            release,
        })
    }

    /// Returns the rule's id within its group.
    #[must_use]
    pub fn rule(&self) -> &str {
        &self.rule
    }

    /// Returns the file the pin reads, from the repository's root.
    #[must_use]
    pub fn file(&self) -> &Path {
        &self.file
    }

    /// Judges the pin in the repository at `root`, returning why it fails.
    pub(crate) fn judge(&self, root: &Path) -> Result<(), String> {
        let file = self.file.display();
        let resolved = match inside(root, &self.file) {
            Inside::Yes(resolved) => resolved,
            Inside::Outside => return Err(format!("{file} resolves outside the repository")),
            Inside::Io(error) => return Err(format!("{file} cannot be read: {error}")),
        };
        if !crate::files::is_file(&resolved) {
            return Err(format!("{file} is not a regular file"));
        }
        let bytes = crate::files::read_bytes(&resolved)
            .map_err(|error| format!("{file} cannot be read: {error}"))?;
        let text = String::from_utf8(bytes).map_err(|_| format!("{file} is not UTF-8"))?;
        if self.holds(&text) {
            Ok(())
        } else {
            Err(format!(
                "{file} does not hold a release {} {}",
                self.shape,
                self.place_words()
            ))
        }
    }

    /// Returns where the pin reads, as words after "a release".
    fn place_words(&self) -> String {
        match &self.place {
            Place::Key(key) => format!("at {key}"),
            Place::FirstLine => "on its first line".to_owned(),
            Place::Prefix {
                prefix,
                first_line: true,
            } => format!("after {prefix:?} on its first line"),
            Place::Prefix {
                prefix,
                first_line: false,
            } => format!("after {prefix:?}"),
        }
    }

    /// Returns true when `text` holds the release where the pin says.
    fn holds(&self, text: &str) -> bool {
        match &self.place {
            Place::Key(key) => {
                // The toml crate skips a leading byte order mark, and the
                // standards' bin/pins, which reads the file with Python's
                // tomllib, refuses one; a pin reads the same in both.
                if text.starts_with('\u{feff}') {
                    return false;
                }
                let Ok(table) = text.parse::<toml::Table>() else {
                    return false;
                };
                let mut parts = key.split('.');
                let Some(first) = parts.next() else {
                    return false;
                };
                let mut value = table.get(first);
                for part in parts {
                    value = value.and_then(|value| value.as_table()?.get(part));
                }
                value
                    .and_then(toml::Value::as_str)
                    .and_then(|value| self.release.after(value))
                    .is_some_and(str::is_empty)
            }
            Place::FirstLine => {
                let line = lines(text).next().unwrap_or_default();
                self.release
                    .after(&line)
                    .is_some_and(|rest| rest.chars().all(is_space))
            }
            Place::Prefix { prefix, first_line } => {
                let mut candidates = lines(text);
                let line = if *first_line {
                    candidates
                        .next()
                        .filter(|line| after_prefix(line, prefix).is_some())
                } else {
                    candidates.find(|line| after_prefix(line, prefix).is_some())
                };
                line.and_then(|line| {
                    let rest = after_prefix(&line, prefix)?;
                    self.release.after(rest).map(|_| ())
                })
                .is_some()
            }
        }
    }
}

impl fmt::Display for Pin {
    /// Writes what the pin requires, such as `tool.toml's tool.channel is
    /// a release x.y.z`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let file = &self.named;
        let shape = &self.shape;
        match &self.place {
            Place::Key(key) => write!(f, "{file}'s {key} is a release {shape}"),
            Place::FirstLine => write!(f, "the first line of {file} is a release {shape}"),
            Place::Prefix {
                prefix,
                first_line: true,
            } => write!(
                f,
                "the first line of {file} starts with {prefix:?} and a release {shape}"
            ),
            Place::Prefix {
                prefix,
                first_line: false,
            } => write!(
                f,
                "a line of {file} starts with {prefix:?} and a release {shape}"
            ),
        }
    }
}

/// Returns each line of `text`, split at `\n`, with its `\r` characters
/// removed.
fn lines(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split('\n').map(|line| line.replace('\r', ""))
}

/// Returns what follows `prefix` and the whitespace after it at the start
/// of `line`, or `None` when `line` does not start with it. Each run of
/// whitespace in `prefix` matches any run of whitespace, including none.
fn after_prefix<'a>(line: &'a str, prefix: &str) -> Option<&'a str> {
    let mut rest = line;
    for (index, word) in prefix
        .split(is_space)
        .filter(|word| !word.is_empty())
        .enumerate()
    {
        if index > 0 {
            rest = rest.trim_start_matches(is_space);
        }
        rest = rest.strip_prefix(word)?;
    }
    Some(rest.trim_start_matches(is_space))
}

/// Returns the place `entry` names, refusing a pin that names none, `key`
/// with `line` or `prefix`, a key path that is not dotted bare keys, a
/// `line` other than `first` and a prefix that is empty or only
/// whitespace.
fn place_of(entry: &PinEntry) -> Result<Place, String> {
    let rule = &entry.rule;
    if let Some(line) = &entry.line
        && line != "first"
    {
        return Err(format!(
            "the pin of {rule} has line = {line:?}, and the only line is \"first\""
        ));
    }
    if let Some(prefix) = &entry.prefix
        && prefix.chars().all(is_space)
    {
        return Err(format!(
            "the pin of {rule} has a prefix that is empty or only whitespace"
        ));
    }
    match (&entry.key, entry.line.is_some(), &entry.prefix) {
        (Some(_), true, _) | (Some(_), _, Some(_)) => Err(format!(
            "the pin of {rule} names key with another place; key takes neither line nor prefix"
        )),
        (Some(key), false, None) => {
            if key.split('.').all(|part| {
                !part.is_empty()
                    && part
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || b"_-".contains(&byte))
            }) {
                Ok(Place::Key(key.clone()))
            } else {
                Err(format!(
                    "the pin of {rule} has the key path {key:?}, which is not dotted bare keys"
                ))
            }
        }
        (None, true, None) => Ok(Place::FirstLine),
        (None, first_line, Some(prefix)) => Ok(Place::Prefix {
            prefix: prefix.clone(),
            first_line,
        }),
        (None, false, None) => Err(format!(
            "the pin of {rule} names no place; give key, line, prefix, or line and prefix"
        )),
    }
}

/// Returns true when `file` is a relative path of `/`-separated names, none
/// of them empty, `.` or `..`, with no backslash and no drive letter.
fn is_plain(file: &str) -> bool {
    let drive = matches!(file.as_bytes(), [letter, b':', ..] if letter.is_ascii_alphabetic());
    !file.contains('\\')
        && !drive
        && file
            .split('/')
            .all(|name| !name.is_empty() && name != "." && name != "..")
}
