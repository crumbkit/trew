//! Declarative, pull-based fact scanner for cross-repo standards.

mod eval;
mod semver;
mod source;
mod spec;

#[cfg(test)]
mod tests;

pub use crate::eval::{
    FactResult, MatrixReport, RepoReport, Verdict, evaluate_matrix, evaluate_repo,
};
pub use crate::source::RepoSource;
pub use crate::spec::{Applies, CentralWaiver, Check, Fact, LocalWaiver, Spec};

use std::fmt;

/// Error returned when loading a standards spec or reading a repository fails.
#[derive(Debug)]
pub struct Error {
    message: String,
}

impl Error {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}
