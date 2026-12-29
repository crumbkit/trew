//! [`CliError`], why a run of trew's command line ended without a result.

use std::fmt;
use std::path::{Path, PathBuf};

use crumbkit::{Call, Code, Failure, Field, Recovery, Then};
use trew::__private::escaped;
use trew::{CiJobsError, NeedsError, ResultsError, STARTER, StandardsError};

/// Why a run of trew's command line ended without a result. Every one
/// exits with 1 and leaves any earlier report.
#[derive(Debug)]
#[non_exhaustive]
pub enum CliError {
    /// standards.toml, or a file it adopts, is refused.
    Standards(StandardsError),
    /// There is no standards.toml in the run's directory.
    NoStandards {
        /// The run's directory.
        dir: PathBuf,
        /// The `trew::standards::missing` error.
        error: StandardsError,
    },
    /// A results file is refused.
    Results(ResultsError),
    /// The `needs` document of `trew results from-jobs` is refused.
    Needs {
        /// The file `--needs` named, `-` for standard input.
        path: PathBuf,
        /// Why.
        error: NeedsError,
    },
    /// The job records of `trew ci cost` are refused.
    CiJobs {
        /// The file `--jobs` named, `-` for standard input.
        path: PathBuf,
        /// Why.
        error: CiJobsError,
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

/// The code of [`CliError::NoStandards`].
const MISSING: &str = "trew::standards::missing";

impl CliError {
    /// Returns the error of reading standards.toml in `dir`: a missing file
    /// is [`CliError::NoStandards`], which names `dir` in a field.
    pub(crate) fn reading(dir: &Path) -> impl FnOnce(StandardsError) -> Self + '_ {
        move |error| {
            if error.code.as_str() == MISSING {
                Self::NoStandards {
                    dir: dir.to_path_buf(),
                    error,
                }
            } else {
                Self::Standards(error)
            }
        }
    }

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
                Self::NoStandards { dir, error } => {
                    *dir = path(dir);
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
                Self::CiJobs { path: file, error } => {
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
            Self::Standards(error) | Self::NoStandards { error, .. } => write!(f, "{error}"),
            Self::Results(error) => write!(f, "{error}"),
            Self::Needs { path, error } => write!(f, "{}: {error}", path.display()),
            Self::CiJobs { path, error } => write!(f, "{}: {error}", path.display()),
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
            Self::Standards(error) | Self::NoStandards { error, .. } => {
                Code::from_spelling(error.code.as_str())
            }
            Self::Results(error) => Code::from_spelling(error.code.as_str()),
            Self::Needs { error, .. } => Code::from_spelling(error.code.as_str()),
            Self::CiJobs { error, .. } => Code::from_spelling(error.code.as_str()),
            Self::StdinUnreadable { .. } => super::codes::JOBS_UNREADABLE,
            Self::Out { .. } => super::codes::OUT_FAILED,
        }
    }

    fn causes(&self) -> Vec<String> {
        match self {
            Self::NoStandards { .. } => {
                std::iter::once("a standards.toml to start from:".to_owned())
                    .chain(STARTER.lines().map(str::to_owned))
                    .collect()
            }
            Self::Standards(_)
            | Self::Results(_)
            | Self::Needs { .. }
            | Self::CiJobs { .. }
            | Self::StdinUnreadable { .. }
            | Self::Out { .. } => Vec::new(),
        }
    }

    fn recovery(&self) -> Recovery {
        match self {
            Self::NoStandards { .. } => Recovery::after(
                "write standards.toml at the repository's root, starting from the file above",
                Then::Run(Call::new(&["validate"])),
            ),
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
            Self::CiJobs { error, .. } if error.code.as_str() == "trew::ci::too_large" => {
                Recovery::after(
                    "export a shorter window of jobs, with a later SINCE in the gh recipe that the help of --jobs gives",
                    Then::Retry,
                )
            }
            Self::CiJobs { .. } => Recovery::after(
                "export the jobs with the gh recipe that the help of --jobs gives, one GitHub job object per line",
                Then::Retry,
            ),
            Self::Out { .. } => Recovery::after(
                "create the file's folder or make it writable; the earlier report is unchanged",
                Then::Retry,
            ),
        }
    }

    fn fields(&self) -> Vec<Field<'_>> {
        match self {
            Self::Standards(error) => vec![Field::new("file", error.file.to_string_lossy())],
            Self::NoStandards { dir, error } => vec![
                Field::new("file", error.file.to_string_lossy()),
                Field::new("dir", dir.to_string_lossy()),
            ],
            Self::Results(error) => vec![Field::new("file", error.file.to_string_lossy())],
            Self::Needs { path, .. } => vec![Field::new("file", path.to_string_lossy())],
            Self::CiJobs { path, error } => {
                std::iter::once(Field::new("file", path.to_string_lossy()))
                    .chain(error.line.map(|line| Field::new("line", line)))
                    .collect()
            }
            Self::StdinUnreadable { .. } => Vec::new(),
            Self::Out { path, error } => {
                let target = error
                    .get_ref()
                    .and_then(|inner| inner.downcast_ref::<crumbkit_durable::WriteError>())
                    .map(|write| write.path.to_string_lossy());
                std::iter::once(Field::new("file", path.to_string_lossy()))
                    .chain(target.map(|target| Field::new("target", target)))
                    .collect()
            }
        }
    }
}
