//! [`ExtensionError`], what a format, rule source, check kind or report
//! writer returns when it cannot do its work.

use std::fmt;

use crate::Code;

/// Why an extension could not do its work: a failure code and a sentence.
///
/// A check kind's error makes its rule `unreadable` with the code; a rule
/// source's error refuses the import; a format's error refuses the
/// declarations; a writer's error ends the run.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ExtensionError {
    /// The failure code, such as `team::checks::no_token`.
    pub code: Code,
    /// What went wrong, as one sentence.
    pub message: String,
}

impl ExtensionError {
    /// Returns the error with `code` and `message`.
    #[must_use]
    pub fn new(code: Code, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl fmt::Display for ExtensionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.message, self.code)
    }
}

impl std::error::Error for ExtensionError {}
