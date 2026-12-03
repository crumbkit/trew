//! [`CliError`], why a run of trew's command line ended without a result.

use std::fmt;
use std::path::PathBuf;

use crumbkit::{Call, Code, Failure, Recovery, Then};

use crate::{Duplicate, ExtensionError, STARTER, StandardsError};

/// Why a run of trew's command line ended without a result.
#[derive(Debug)]
#[non_exhaustive]
pub enum CliError {
    /// standards.toml, or a file it adopts, cannot be read. Exits with 2.
    Standards(StandardsError),
    /// The binary registers two extensions of one sort with one name.
    Duplicate(Duplicate),
    /// `--rule` names no rule that standards.toml declares.
    UnknownRule(String),
    /// `--format` names no writer of this trew.
    UnknownFormat {
        /// The name `--format` gave.
        name: String,
        /// The writers this trew has.
        known: Vec<String>,
    },
    /// The writer could not make the output.
    Writer(ExtensionError),
    /// The output could not be written to `--out`.
    Out {
        /// The file `--out` named.
        path: PathBuf,
        /// Why.
        error: std::io::Error,
    },
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Standards(error) => write!(f, "{error}"),
            Self::Duplicate(duplicate) => write!(
                f,
                "this trew registers two of the {} {:?}, so it reads nothing",
                duplicate.sort.noun(),
                duplicate.name
            ),
            Self::UnknownRule(name) => {
                write!(f, "standards.toml declares no rule {name}")
            }
            Self::UnknownFormat { name, known } => write!(
                f,
                "this trew has no writer {name:?}; it has {}",
                known.join(", ")
            ),
            Self::Writer(error) => write!(f, "the report could not be made: {error}"),
            Self::Out { path, error } => {
                write!(f, "{} could not be written: {error}", path.display())
            }
        }
    }
}

impl std::error::Error for CliError {}

impl Failure for CliError {
    fn code(&self) -> Code<'_> {
        match self {
            Self::Standards(error) => Code::from_spelling(error.code.as_str()),
            Self::Duplicate(duplicate) => match duplicate.sort {
                crate::Sort::Format => super::codes::DUPLICATE_FORMAT,
                crate::Sort::Source => super::codes::DUPLICATE_SOURCE,
                crate::Sort::Check => super::codes::DUPLICATE_CHECK,
                crate::Sort::Writer => super::codes::DUPLICATE_WRITER,
            },
            Self::UnknownRule(_) => super::codes::UNKNOWN_RULE,
            Self::UnknownFormat { .. } => super::codes::UNKNOWN_FORMAT,
            Self::Writer(_) => super::codes::WRITE_FAILED,
            Self::Out { .. } => super::codes::OUT_FAILED,
        }
    }

    fn causes(&self) -> Vec<String> {
        match self {
            Self::Standards(error) if error.code.as_str() == "trew::standards::missing" => {
                std::iter::once("a standards.toml to start from:".to_owned())
                    .chain(STARTER.lines().map(str::to_owned))
                    .collect()
            }
            Self::Standards(_)
            | Self::Duplicate(_)
            | Self::UnknownRule(_)
            | Self::UnknownFormat { .. }
            | Self::Writer(_)
            | Self::Out { .. } => Vec::new(),
        }
    }

    fn recovery(&self) -> Recovery {
        match self {
            Self::Standards(error) if error.code.as_str() == "trew::standards::missing" => {
                Recovery::after(
                    "write standards.toml at the repository's root, starting from the file above",
                    Then::Run(Call::new(&["validate"])),
                )
            }
            Self::Standards(_) => Recovery::after(
                "fix the file at the line named",
                Then::Run(Call::new(&["validate"])),
            ),
            Self::Duplicate(_) => Recovery::hint(
                "register each extension once, under a name no other extension of its sort has",
            ),
            Self::UnknownRule(_) => Recovery::Run(Call::new(&["list"])),
            Self::UnknownFormat { .. } => {
                Recovery::hint("give --format one of the writers the message names")
            }
            Self::Writer(_) => Recovery::hint(
                "fix the writer, or pick another with --format; the earlier file is unchanged",
            ),
            Self::Out { .. } => Recovery::after(
                "create the file's directory or make it writable; the earlier file is unchanged",
                Then::Retry,
            ),
        }
    }
}
