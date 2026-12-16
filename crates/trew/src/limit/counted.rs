//! [`Counted`], the words that a limit's files hold, and how a row of
//! `trew report` says them.

use std::cmp::Reverse;
use std::fmt;
use std::path::PathBuf;

/// The most further files over their limit that the text names.
const NAMED_FILES: usize = 20;

/// The files that a word limit counted.
///
/// Its text is the row that `trew report` prints: a first line for the
/// first file, then a line for each further file over its limit, one for
/// the files that could not be counted, and two for each file whose limit
/// an exception replaces, with the reason.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Counted {
    /// The limit as declared, which an exception may replace for a file.
    pub max_words: u32,
    /// Each counted file, the one furthest over its limit first, or else
    /// the one nearest to it.
    pub files: Vec<CountedFile>,
    /// Each file that could not be counted, in path order.
    pub uncounted: Vec<Uncounted>,
}

/// One file that a word limit counted.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CountedFile {
    /// The file, from the repository's root.
    pub file: PathBuf,
    /// The words it holds, separated by whitespace.
    pub words: u64,
    /// The most words it may hold.
    pub max_words: u32,
    /// Why an exception of the adoption map replaces the declared limit for
    /// this file, in one line, or `None` when none does.
    pub reason: Option<String>,
}

/// One file that a word limit covers and trew could not count.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Uncounted {
    /// The file, from the repository's root.
    pub file: PathBuf,
    /// Why, as a sentence without a full stop that names the file.
    pub why: String,
}

impl CountedFile {
    /// Returns true when the file holds more words than it may.
    #[must_use]
    pub fn is_over(&self) -> bool {
        self.words > u64::from(self.max_words)
    }
}

impl fmt::Display for CountedFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let side = if self.is_over() { "over" } else { "within" };
        write!(
            f,
            "{} holds {} words, {side} its limit of {}",
            self.file.display(),
            self.words,
            self.max_words
        )
    }
}

impl Counted {
    /// Returns the count of no file against `max_words`.
    pub(super) const fn new(max_words: u32) -> Self {
        Self {
            max_words,
            files: Vec::new(),
            uncounted: Vec::new(),
        }
    }

    /// Sorts the files, the one furthest over its limit first, and of two
    /// as far from it in path order.
    pub(super) fn sort(&mut self) {
        self.files.sort_by(|a, b| {
            let past = |file: &CountedFile| i128::from(file.words) - i128::from(file.max_words);
            (Reverse(past(a)), &a.file).cmp(&(Reverse(past(b)), &b.file))
        });
    }

    /// Returns why the first file that could not be counted could not, and
    /// how many more there are, or `None` when every file was counted.
    pub(super) fn uncounted_words(&self) -> Option<String> {
        let (first, rest) = self.uncounted.split_first()?;
        Some(match rest.len() {
            0 => first.why.clone(),
            1 => format!("{}, and 1 more file cannot be counted", first.why),
            more => format!("{}, and {more} more files cannot be counted", first.why),
        })
    }

    /// Returns the lines of the text. One may name a path that holds a line
    /// feed, so splitting the text does not always give these lines.
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        let mut lines: Vec<String> = self
            .files
            .first()
            .map(ToString::to_string)
            .into_iter()
            .collect();
        let over: Vec<&CountedFile> = self
            .files
            .iter()
            .skip(1)
            .filter(|file| file.is_over())
            .collect();
        lines.extend(over.iter().take(NAMED_FILES).map(ToString::to_string));
        match over.len().saturating_sub(NAMED_FILES) {
            0 => {}
            1 => lines.push("1 more file is over its limit.".to_owned()),
            more => lines.push(format!("{more} more files are over their limit.")),
        }
        lines.extend(self.uncounted_words());
        for file in &self.files {
            if let Some(reason) = &file.reason {
                lines.push(format!(
                    "The shared limit is {}, and this repository sets {} for {}.",
                    self.max_words,
                    file.max_words,
                    file.file.display()
                ));
                lines.push(format!("Reason: {reason}"));
            }
        }
        lines
    }
}

impl fmt::Display for Counted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.lines().join("\n"))
    }
}
