//! The `trew/compliance-report/v1` document that compliance-site builds its page
//! from, the earlier `rules/report/v3`, and [`About`], the facts about the
//! run that they carry.

mod document;

#[cfg(test)]
pub(crate) mod fixtures;

use jiff::Timestamp;

#[expect(deprecated, reason = "the library still offers rules/report/v3")]
pub use self::document::rules_report_v3;
pub use self::document::trew_compliance_report_v1;

/// The facts about a run that a report carries besides its results.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct About {
    /// The repository's name, such as `acme/widgets`, from standards.toml.
    pub repository: String,
    /// The standards set, such as `acme/standards`, from standards.toml.
    pub set: String,
    /// When the run began.
    pub generated: Timestamp,
    /// The commit `HEAD` names, or `None` outside git or when `git status`
    /// fails.
    pub commit: Option<String>,
    /// When that commit was made.
    pub committed: Option<Timestamp>,
    /// Whether a tracked file differs from the commit.
    pub uncommitted: bool,
    /// The GitHub Actions run that made the report, if any.
    pub source_run: Option<SourceRun>,
    /// The program that made the report, such as `trew 0.1.0`.
    pub program: String,
}

/// The GitHub Actions run that made a report, from its variables.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SourceRun {
    /// `GITHUB_REPOSITORY`, such as `acme/widgets`.
    pub repository: String,
    /// `GITHUB_RUN_ID`.
    pub run_id: u64,
    /// `GITHUB_RUN_NUMBER`.
    pub run_number: u64,
    /// `GITHUB_SHA`.
    pub commit: String,
}

impl About {
    /// Returns the facts of a run of `repository` against `set` that began
    /// at `generated`, outside git and outside GitHub Actions, made by
    /// `program`.
    #[must_use]
    pub fn new(
        repository: impl Into<String>,
        set: impl Into<String>,
        generated: Timestamp,
        program: impl Into<String>,
    ) -> Self {
        Self {
            repository: repository.into(),
            set: set.into(),
            generated,
            commit: None,
            committed: None,
            uncommitted: false,
            source_run: None,
            program: program.into(),
        }
    }
}

impl SourceRun {
    /// Reads the run from the values of `GITHUB_REPOSITORY`,
    /// `GITHUB_RUN_ID`, `GITHUB_RUN_NUMBER` and `GITHUB_SHA`, or returns
    /// `None` when one is missing or malformed.
    #[must_use]
    pub fn from_values(
        repository: Option<&str>,
        run_id: Option<&str>,
        run_number: Option<&str>,
        commit: Option<&str>,
    ) -> Option<Self> {
        let repository = repository?;
        let (owner, name) = repository.split_once('/')?;
        let word = |text: &str| {
            !text.is_empty()
                && text
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"-._".contains(&byte))
        };
        let commit = commit?;
        let hex = matches!(commit.len(), 40 | 64)
            && commit
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
        (word(owner) && word(name) && hex).then_some(())?;
        Some(Self {
            repository: repository.to_owned(),
            run_id: run_id?.parse().ok()?,
            run_number: run_number?.parse().ok()?,
            commit: commit.to_owned(),
        })
    }
}
