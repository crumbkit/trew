//! [`Code`], the failure code that names why trew refused an input, such
//! as `trew::results::unknown_id`, or why a script could not judge a rule,
//! such as `team::scans::timeout`.

use std::fmt;

#[cfg(test)]
mod tests;

/// A failure code: three segments joined by `::`, such as
/// `team::scans::timeout`. The first segment holds lowercase ASCII
/// letters, digits and `-`, and the other two hold lowercase ASCII
/// letters, digits and `_`, which is the form the compliance report
/// accepts.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Code(String);

/// The text given to [`Code::new`] is not a failure code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidCode {
    /// The text that was refused.
    pub text: String,
}

impl fmt::Display for InvalidCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:?} is not a failure code such as `team::scans::timeout`: three segments joined by `::`, of lowercase letters, digits, `-` in the first and `_` in the others",
            self.text
        )
    }
}

impl std::error::Error for InvalidCode {}

impl Code {
    /// Reads `text` as a failure code.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidCode`] when `text` is not three segments joined by
    /// `::` of the characters the type's documentation names.
    pub fn new(text: impl Into<String>) -> Result<Self, InvalidCode> {
        let text = text.into();
        if is_code(&text) {
            Ok(Self(text))
        } else {
            Err(InvalidCode { text })
        }
    }

    /// Returns one of trew's own codes, `trew::<area>::<reason>`. The
    /// tests check every code trew spells.
    pub(crate) fn trew(area: &str, reason: &str) -> Self {
        Self(format!("trew::{area}::{reason}"))
    }

    /// Returns the code's text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Returns true when `text` is a failure code.
fn is_code(text: &str) -> bool {
    let mut segments = text.split("::");
    let (Some(component), Some(area), Some(reason), None) = (
        segments.next(),
        segments.next(),
        segments.next(),
        segments.next(),
    ) else {
        return false;
    };
    segment(component, b'-') && segment(area, b'_') && segment(reason, b'_')
}

/// Returns true when `segment` is not empty and holds only lowercase ASCII
/// letters, digits and `extra`.
fn segment(segment: &str, extra: u8) -> bool {
    !segment.is_empty()
        && segment
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == extra)
}
