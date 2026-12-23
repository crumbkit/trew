//! [`CliError`], why a run of trew's command line ended without a result.

use std::fmt;
use std::path::PathBuf;

use crumbkit::{Call, Code, Failure, Recovery, Then};
use trew::__private::escaped;
use trew::{NeedsError, ResultsError, STARTER, StandardsError};

/// Why a run of trew's command line ended without a result. Every one
/// exits with 1 and leaves any earlier report.
#[derive(Debug)]
#[non_exhaustive]
pub enum CliError {
    /// standards.toml, or a file it adopts, is refused.
    Standards(StandardsError),
    /// A results file is refused.
    Results(ResultsError),
    /// The `needs` document of `trew results from-jobs` is refused.
    Needs {
        /// The file `--needs` named, `-` for standard input.
        path: PathBuf,
        /// Why.
        error: NeedsError,
    },
    /// Standard input, which `--needs -` names, could not be read.
    StdinUnreadable {
        /// Why.
        error: std::io::Error,
    },
    /// The report could not be written to `--out`.
    Out {
        /// The file `--out` named.
        path: PathBuf,
        /// Why.
        error: std::io::Error,
    },
}

impl CliError {
    /// Returns the error as the run's output shows it: the `json` document
    /// holds its file and message as they are, and the text shows their
    /// control and invisible characters escaped.
    pub(crate) fn shown(mut self, json: bool) -> Self {
        if !json {
            let path = |path: &PathBuf| PathBuf::from(&*escaped(&path.display().to_string()));
            match &mut self {
                Self::Standards(error) => {
                    error.file = path(&error.file);
                    error.message = escaped(&error.message).into_owned();
                }
                Self::Results(error) => {
                    error.file = path(&error.file);
                    error.message = escaped(&error.message).into_owned();
                }
                Self::Needs { path: file, error } => {
                    *file = path(file);
                    error.message = escaped(&error.message).into_owned();
                }
                Self::StdinUnreadable { error } => {
                    let says = escaped(&error.to_string()).into_owned();
                    *error = std::io::Error::new(error.kind(), says);
                }
                Self::Out { path: out, error } => {
                    *out = path(out);
                    let says = escaped(&error.to_string()).into_owned();
                    *error = std::io::Error::new(error.kind(), says);
                }
            }
        }
        self
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Standards(error) => write!(f, "{error}"),
            Self::Results(error) => write!(f, "{error}"),
            Self::Needs { path, error } => write!(f, "{}: {error}", path.display()),
            Self::StdinUnreadable { error } => {
                write!(
                    f,
                    "standard input, which --needs - names, cannot be read: {error}"
                )
            }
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
            Self::Results(error) => Code::from_spelling(error.code.as_str()),
            Self::Needs { error, .. } => Code::from_spelling(error.code.as_str()),
            Self::StdinUnreadable { .. } => super::codes::JOBS_UNREADABLE,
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
            | Self::Results(_)
            | Self::Needs { .. }
            | Self::StdinUnreadable { .. }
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
            Self::Results(error) if error.code.as_str() == "trew::results::unknown_id" => {
                Recovery::Run(Call::new(&["list"]))
            }
            Self::Results(_) => Recovery::after(
                "fix the results file the message names; the earlier report is unchanged",
                Then::Retry,
            ),
            Self::Needs { error, .. }
                if matches!(
                    error.code.as_str(),
                    "trew::jobs::unknown_job" | "trew::jobs::missing_job"
                ) =>
            {
                Recovery::after(
                    "give each job of the workflow's `needs` one [[job]] in standards.toml, as the message says",
                    Then::Retry,
                )
            }
            Self::Needs { .. } | Self::StdinUnreadable { .. } => Recovery::after(
                "pass GitHub's toJSON(needs) of the job that runs trew, as the message says",
                Then::Retry,
            ),
            Self::Out { .. } => Recovery::after(
                "create the file's folder or make it writable; the earlier report is unchanged",
                Then::Retry,
            ),
        }
    }
}
