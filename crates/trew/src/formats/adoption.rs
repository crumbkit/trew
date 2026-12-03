//! The adoption maps of crumbkit's Rust and TypeScript standards
//! (`rust-standards/adoption/v1` and `typescript-standards/adoption/v1`),
//! read into one rule per binding.

use serde::Deserialize;

use crate::rule::is_word;
use crate::{AdoptedFile, Check, Code, ExtensionError, Format, Rule};

#[cfg(test)]
mod tests;

/// Reads an adoption map: each `[[binding]]` becomes the rule
/// `<standard>/<rule>`, such as `rust-standards/BASE-50`. A `checks` entry
/// that starts with `$ ` is a shell command; every other entry is prose
/// that a person reviews, so the rule gets one `review` check for them. A
/// binding with no checks gets a `review` check. The rule's text is the
/// binding's `note`, or its owners when it has none. The map's other
/// tables, such as decisions and exceptions, are not read, and a profile
/// rule with no binding is not reported.
#[derive(Clone, Copy, Debug)]
pub struct Adoption {
    /// The `schema` the format reads.
    schema: &'static str,
    /// The group of the rules, the standard's name.
    group: &'static str,
}

/// The parts of an adoption map that trew reads.
#[derive(Deserialize)]
struct Map {
    /// Each binding of a rule to the files that meet it.
    #[serde(default)]
    binding: Vec<Binding>,
}

/// One binding of an adoption map.
#[derive(Deserialize)]
struct Binding {
    /// The rule's id, such as `BASE-50`.
    rule: String,
    /// The files that meet the rule.
    #[serde(default)]
    owners: Vec<String>,
    /// The checks that show the rule is met.
    #[serde(default)]
    checks: Vec<String>,
    /// How the files meet the rule.
    #[serde(default)]
    note: Option<String>,
}

impl Adoption {
    /// Returns the format of `rust-standards/adoption/v1`, whose rules are
    /// in the group `rust-standards`.
    #[must_use]
    pub const fn rust() -> Self {
        Self {
            schema: "rust-standards/adoption/v1",
            group: "rust-standards",
        }
    }

    /// Returns the format of `typescript-standards/adoption/v1`, whose rules
    /// are in the group `typescript-standards`.
    #[must_use]
    pub const fn typescript() -> Self {
        Self {
            schema: "typescript-standards/adoption/v1",
            group: "typescript-standards",
        }
    }
}

impl Format for Adoption {
    fn schema(&self) -> &str {
        self.schema
    }

    fn read(&self, file: &AdoptedFile<'_>) -> Result<Vec<Rule>, ExtensionError> {
        let map: Map = toml::from_str(file.text()).map_err(|error| {
            invalid(format!(
                "{} is not an adoption map: {}",
                file.path().display(),
                error.message()
            ))
        })?;
        map.binding
            .into_iter()
            .map(|binding| self.rule(binding, file))
            .collect()
    }
}

impl Adoption {
    /// Returns the rule of `binding`.
    fn rule(&self, binding: Binding, file: &AdoptedFile<'_>) -> Result<Rule, ExtensionError> {
        if !is_word(&binding.rule) {
            return Err(invalid(format!(
                "{} binds the rule {:?}, and a rule's id is letters, digits, `.`, `_` and `-`",
                file.path().display(),
                binding.rule
            )));
        }
        let text = binding.note.clone().unwrap_or_else(|| {
            if binding.owners.is_empty() {
                format!("{} is met.", binding.rule)
            } else {
                format!("{} is met in {}.", binding.rule, binding.owners.join(", "))
            }
        });
        let mut rule = Rule::new(self.group, binding.rule, text);
        let mut prose = Vec::new();
        for entry in binding.checks {
            match entry.strip_prefix("$ ") {
                Some(command) => rule = rule.check(Check::command(command.trim())),
                None => prose.push(toml::Value::String(entry)),
            }
        }
        if !prose.is_empty() || rule.checks.is_empty() {
            rule = rule.check(Check::review().param("items", toml::Value::Array(prose)));
        }
        Ok(rule)
    }
}

/// Returns the error of an adoption map that cannot be read.
fn invalid(message: String) -> ExtensionError {
    ExtensionError::new(Code::trew("standards", "adopted_invalid"), message)
}
