//! [`RuleSource`], the extension that supplies rules with their outcomes
//! at run time, such as a scanner's results.

use std::path::Path;
use std::time::Duration;

use crate::{ExtensionError, Outcome};

/// Supplies rules that something else has already judged. standards.toml
/// names one with `[[import]] name = "<name>"`, and `kind = "<kind>"` picks
/// the source; the built-in `command` source runs `command` and reads the
/// `trew/results/v1` it prints. The other keys are the import's
/// parameters.
pub trait RuleSource: Send + Sync {
    /// The source's kind, as `[[import]] kind = "<kind>"` gives it.
    fn kind(&self) -> &str;

    /// Checks an import's parameters when standards.toml is read. The
    /// default accepts any parameters.
    ///
    /// # Errors
    ///
    /// Returns a sentence that says what is wrong, which refuses the
    /// declarations at the import's line.
    fn validate(&self, params: &toml::Table) -> Result<(), String> {
        let _ = params;
        Ok(())
    }

    /// Returns the rules of `import` with their outcomes.
    ///
    /// # Errors
    ///
    /// Returns an [`ExtensionError`] when the source cannot supply them.
    /// The import is then refused: the report names it in `refused`, its
    /// rules are absent, and `trew check` exits with 1.
    fn collect(
        &self,
        import: &Import,
        context: &SourceContext<'_>,
    ) -> Result<Vec<SourcedRule>, ExtensionError>;
}

/// One `[[import]]` entry of standards.toml.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Import {
    /// The import's name, which is also its rules' group.
    pub name: String,
    /// The kind of source that serves it.
    pub kind: String,
    /// The entry's other keys.
    pub params: toml::Table,
}

/// One rule that a source supplies, with its outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SourcedRule {
    /// The rule's id within the import.
    pub id: String,
    /// What the rule requires.
    pub text: String,
    /// What the source found.
    pub outcome: Outcome,
}

impl Import {
    /// Returns the import `name` served by `kind`, with no parameters.
    #[must_use]
    pub fn new(name: impl Into<String>, kind: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            kind: kind.into(),
            params: toml::Table::new(),
        }
    }
}

impl SourcedRule {
    /// Returns the rule `id`, requiring `text`, that the source found to be
    /// `outcome`.
    #[must_use]
    pub fn new(id: impl Into<String>, text: impl Into<String>, outcome: Outcome) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            outcome,
        }
    }
}

/// What a rule source runs with.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct SourceContext<'a> {
    /// The repository's root, where standards.toml lives and commands run.
    pub root: &'a Path,
    /// The timeout of an import that sets no `timeout_s`.
    pub default_timeout: Duration,
}

impl<'a> SourceContext<'a> {
    /// Returns the context of a run in `root`, with the default timeout.
    #[must_use]
    pub const fn new(root: &'a Path) -> Self {
        Self {
            root,
            default_timeout: crate::check::DEFAULT_TIMEOUT,
        }
    }
}
