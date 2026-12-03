//! [`CheckKind`], the extension that runs one kind of check.

use std::path::Path;
use std::time::Duration;

use jiff::civil::Date;

use crate::{Check, ExtensionError, Outcome, Rule};

/// The command timeout when a check sets no `timeout_s`: ten minutes.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(600);

/// Runs one kind of check, such as `command` or `review`. standards.toml
/// names a custom kind with `check = { kind = "<name>", ... }`, and the
/// other keys of that table are the check's parameters.
///
/// ```
/// use trew::{Check, CheckContext, CheckKind, ExtensionError, Outcome, Rule};
///
/// /// Passes when the file that `path` names exists.
/// struct FileExists;
///
/// impl CheckKind for FileExists {
///     fn name(&self) -> &str {
///         "file-exists"
///     }
///
///     fn validate(&self, params: &toml::Table) -> Result<(), String> {
///         match params.get("path") {
///             Some(toml::Value::String(_)) => Ok(()),
///             _ => Err("file-exists needs a `path` string".to_owned()),
///         }
///     }
///
///     fn run(&self, check: &Check, _rule: &Rule, context: &CheckContext<'_>) -> Result<Outcome, ExtensionError> {
///         let path = check.params.get("path").and_then(toml::Value::as_str).unwrap_or_default();
///         Ok(if context.root.join(path).exists() {
///             Outcome::Pass
///         } else {
///             Outcome::Fail { output: format!("{path} is missing") }
///         })
///     }
/// }
/// ```
pub trait CheckKind: Send + Sync {
    /// The kind's name, as `check = { kind = "<name>" }` gives it.
    fn name(&self) -> &str;

    /// Checks a check's parameters when standards.toml is read, before
    /// anything runs. The default accepts any parameters.
    ///
    /// # Errors
    ///
    /// Returns a sentence that says what is wrong, which refuses the
    /// declarations at the check's line.
    fn validate(&self, params: &toml::Table) -> Result<(), String> {
        let _ = params;
        Ok(())
    }

    /// Returns what `trew list` prints for the check, such as the command.
    /// The default is the kind's name.
    fn describe(&self, check: &Check) -> String {
        let _ = check;
        self.name().to_owned()
    }

    /// Runs `check` of `rule`.
    ///
    /// # Errors
    ///
    /// Returns an [`ExtensionError`] when the check cannot be judged, which
    /// makes the rule `unreadable` with the error's code. The other rules
    /// still run.
    fn run(
        &self,
        check: &Check,
        rule: &Rule,
        context: &CheckContext<'_>,
    ) -> Result<Outcome, ExtensionError>;
}

/// What a check kind runs with.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct CheckContext<'a> {
    /// The repository's root, where standards.toml lives and commands run.
    pub root: &'a Path,
    /// Today's date, which review ages count from.
    pub today: Date,
    /// The timeout of a command that sets no `timeout_s`.
    pub default_timeout: Duration,
}

impl<'a> CheckContext<'a> {
    /// Returns the context of a run in `root` on `today`, with the default
    /// timeout.
    #[must_use]
    pub const fn new(root: &'a Path, today: Date) -> Self {
        Self {
            root,
            today,
            default_timeout: DEFAULT_TIMEOUT,
        }
    }
}
