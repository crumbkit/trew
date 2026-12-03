//! [`Format`], the extension that reads one declaration or adoption file
//! into rules.

use std::path::Path;

use crate::{ExtensionError, Rule};

/// Reads one file that standards.toml adopts with `[[adopt]] file = ...`
/// into rules. trew picks the format by the file's top-level `schema` key,
/// so a format serves the files whose `schema` equals [`Format::schema`].
///
/// ```
/// use trew::{AdoptedFile, Check, ExtensionError, Format, Rule};
///
/// /// Reads `team/checklist/v1`: one line per rule, `id: command`.
/// struct Checklist;
///
/// impl Format for Checklist {
///     fn schema(&self) -> &str {
///         "team/checklist/v1"
///     }
///
///     fn read(&self, file: &AdoptedFile<'_>) -> Result<Vec<Rule>, ExtensionError> {
///         let table: toml::Table = file.text().parse().map_err(|error| {
///             ExtensionError::new(trew::Code::new("team::formats::invalid").unwrap(), format!("{error}"))
///         })?;
///         Ok(table
///             .iter()
///             .filter(|(key, _)| key.as_str() != "schema")
///             .filter_map(|(id, command)| {
///                 let command = command.as_str()?;
///                 Some(Rule::new("checklist", id.clone(), command).check(Check::command(command)))
///             })
///             .collect())
///     }
/// }
/// ```
pub trait Format: Send + Sync {
    /// The `schema` value of the files this format reads, such as
    /// `rust-standards/adoption/v1`.
    fn schema(&self) -> &str;

    /// Reads `file` into its rules.
    ///
    /// # Errors
    ///
    /// Returns an [`ExtensionError`] when the file breaks the format, which
    /// refuses the declarations with the error's code.
    fn read(&self, file: &AdoptedFile<'_>) -> Result<Vec<Rule>, ExtensionError>;
}

/// One adopted file, as a [`Format`] reads it.
#[derive(Clone, Copy, Debug)]
pub struct AdoptedFile<'a> {
    /// The path standards.toml gives, from the repository's root.
    path: &'a Path,
    /// The file's text.
    text: &'a str,
}

impl<'a> AdoptedFile<'a> {
    /// Returns the file at `path`, from the repository's root, holding
    /// `text`.
    #[must_use]
    pub const fn new(path: &'a Path, text: &'a str) -> Self {
        Self { path, text }
    }

    /// Returns the path standards.toml gives, from the repository's root.
    #[must_use]
    pub const fn path(&self) -> &'a Path {
        self.path
    }

    /// Returns the file's text.
    #[must_use]
    pub const fn text(&self) -> &'a str {
        self.text
    }
}
