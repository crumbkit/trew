//! [`Registry`], the formats, rule sources, check kinds and report writers
//! that one trew binary knows.

use std::fmt;

use crate::checks::{CommandCheck, ReviewCheck};
use crate::formats::Adoption;
use crate::sources::CommandImport;
use crate::writers::{RowsWriter, RulesReportV3};
use crate::{CheckKind, Code, Format, ReportWriter, RuleSource};

#[cfg(test)]
mod tests;

/// The extensions one trew binary knows. [`Registry::builtin`] holds
/// trew's own, and a team's binary adds its own to it:
///
/// ```no_run
/// # struct Scanner;
/// # impl trew::CheckKind for Scanner {
/// #     fn name(&self) -> &str { "scanner" }
/// #     fn run(&self, _: &trew::Check, _: &trew::Rule, _: &trew::CheckContext<'_>) -> Result<trew::Outcome, trew::ExtensionError> { Ok(trew::Outcome::Pass) }
/// # }
/// fn main() -> std::process::ExitCode {
///     trew::cli::run(trew::Registry::builtin().check(Scanner))
/// }
/// ```
///
/// Each extension has a name: a format its `schema`, a rule source its
/// `kind`, a check kind and a writer their `name`. A second extension of
/// the same sort with a name the registry already holds is not added, and
/// [`Registry::duplicates`] lists it, which `trew::cli::run` refuses before
/// it reads anything.
#[derive(Default)]
pub struct Registry {
    /// The formats, by schema.
    formats: Vec<Box<dyn Format>>,
    /// The rule sources, by kind.
    sources: Vec<Box<dyn RuleSource>>,
    /// The check kinds, by name.
    checks: Vec<Box<dyn CheckKind>>,
    /// The report writers, by name.
    writers: Vec<Box<dyn ReportWriter>>,
    /// Each extension that was not added because its name was taken.
    duplicates: Vec<Duplicate>,
}

/// An extension that was not added to a registry, because one of the same
/// sort already had its name.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Duplicate {
    /// The sort of extension.
    pub sort: Sort,
    /// The name both extensions have.
    pub name: String,
}

/// A sort of extension.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    /// A [`Format`], named by its schema.
    Format,
    /// A [`RuleSource`], named by its kind.
    Source,
    /// A [`CheckKind`], named by its name.
    Check,
    /// A [`ReportWriter`], named by its name.
    Writer,
}

impl Registry {
    /// Returns a registry with no extensions.
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// Returns a registry with trew's own extensions: the formats
    /// `rust-standards/adoption/v1` and `typescript-standards/adoption/v1`,
    /// the `command` rule source, the `command` and `review` check kinds,
    /// and the `rules/report/v3` and `trew/rows/v1` writers.
    /// `trew/standards/v1` itself is read by trew, not by a format.
    #[must_use]
    pub fn builtin() -> Self {
        Self::empty()
            .format(Adoption::rust())
            .format(Adoption::typescript())
            .source(CommandImport)
            .check(CommandCheck)
            .check(ReviewCheck)
            .writer(RulesReportV3)
            .writer(RowsWriter)
    }

    /// Adds `format`, unless the registry has a format with its schema.
    #[must_use]
    pub fn format(mut self, format: impl Format + 'static) -> Self {
        if self.find_format(format.schema()).is_some() {
            self.duplicate(Sort::Format, format.schema());
        } else {
            self.formats.push(Box::new(format));
        }
        self
    }

    /// Adds `source`, unless the registry has a source of its kind.
    #[must_use]
    pub fn source(mut self, source: impl RuleSource + 'static) -> Self {
        if self.find_source(source.kind()).is_some() {
            self.duplicate(Sort::Source, source.kind());
        } else {
            self.sources.push(Box::new(source));
        }
        self
    }

    /// Adds `check`, unless the registry has a check kind with its name.
    #[must_use]
    pub fn check(mut self, check: impl CheckKind + 'static) -> Self {
        if self.find_check(check.name()).is_some() {
            self.duplicate(Sort::Check, check.name());
        } else {
            self.checks.push(Box::new(check));
        }
        self
    }

    /// Adds `writer`, unless the registry has a writer with its name.
    #[must_use]
    pub fn writer(mut self, writer: impl ReportWriter + 'static) -> Self {
        if self.find_writer(writer.name()).is_some() {
            self.duplicate(Sort::Writer, writer.name());
        } else {
            self.writers.push(Box::new(writer));
        }
        self
    }

    /// Returns each extension that was not added because its name was
    /// taken, in the order they were offered.
    #[must_use]
    pub fn duplicates(&self) -> &[Duplicate] {
        &self.duplicates
    }

    /// Returns the format for files whose `schema` is `schema`.
    #[must_use]
    pub fn find_format(&self, schema: &str) -> Option<&dyn Format> {
        self.formats
            .iter()
            .find(|format| format.schema() == schema)
            .map(AsRef::as_ref)
    }

    /// Returns the rule source of `kind`.
    #[must_use]
    pub fn find_source(&self, kind: &str) -> Option<&dyn RuleSource> {
        self.sources
            .iter()
            .find(|source| source.kind() == kind)
            .map(AsRef::as_ref)
    }

    /// Returns the check kind named `name`.
    #[must_use]
    pub fn find_check(&self, name: &str) -> Option<&dyn CheckKind> {
        self.checks
            .iter()
            .find(|check| check.name() == name)
            .map(AsRef::as_ref)
    }

    /// Returns the writer named `name`.
    #[must_use]
    pub fn find_writer(&self, name: &str) -> Option<&dyn ReportWriter> {
        self.writers
            .iter()
            .find(|writer| writer.name() == name)
            .map(AsRef::as_ref)
    }

    /// Returns the names of the check kinds, in the order they were added.
    #[must_use]
    pub fn check_names(&self) -> Vec<&str> {
        self.checks.iter().map(|check| check.name()).collect()
    }

    /// Returns the names of the writers, in the order they were added.
    #[must_use]
    pub fn writer_names(&self) -> Vec<&str> {
        self.writers.iter().map(|writer| writer.name()).collect()
    }

    /// Records that an extension of `sort` named `name` was not added.
    fn duplicate(&mut self, sort: Sort, name: &str) {
        self.duplicates.push(Duplicate {
            sort,
            name: name.to_owned(),
        });
    }
}

impl fmt::Debug for Registry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Registry")
            .field(
                "formats",
                &self.formats.iter().map(|f| f.schema()).collect::<Vec<_>>(),
            )
            .field(
                "sources",
                &self.sources.iter().map(|s| s.kind()).collect::<Vec<_>>(),
            )
            .field("checks", &self.check_names())
            .field("writers", &self.writer_names())
            .field("duplicates", &self.duplicates)
            .finish()
    }
}

impl Sort {
    /// Returns the failure code of a duplicate of this sort, such as
    /// `trew::checks::duplicate_kind`.
    #[must_use]
    pub fn duplicate_code(self) -> Code {
        match self {
            Self::Format => Code::trew("standards", "duplicate_format"),
            Self::Source => Code::trew("imports", "duplicate_kind"),
            Self::Check => Code::trew("checks", "duplicate_kind"),
            Self::Writer => Code::trew("reports", "duplicate_writer"),
        }
    }

    /// Returns the sort's name in a sentence, such as `check kind`.
    #[must_use]
    pub const fn noun(self) -> &'static str {
        match self {
            Self::Format => "format",
            Self::Source => "rule source",
            Self::Check => "check kind",
            Self::Writer => "report writer",
        }
    }
}
