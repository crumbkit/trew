//! The adoption map of any standard (`<standard>/adoption/v1`), read into
//! one rule per `[[binding]]`. Every standard's map shares the shape of a
//! `[[binding]]`; trew names no standard of its own (ADR 7).

use serde::Deserialize;

use crate::Rule;
use crate::rule::is_word;

#[cfg(test)]
mod tests;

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
    /// How the rule is checked: commands that start with `$ `, and prose.
    #[serde(default)]
    checks: Vec<String>,
    /// How the files meet the rule.
    #[serde(default)]
    note: Option<String>,
}

/// Why an adoption map was not read: it breaks its schema, as the
/// sentence says.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Invalid(pub(super) String);

/// The end of every adoption map's `schema`, after its standard.
const ADOPTION_V1: &str = "/adoption/v1";

/// Returns the standard that `schema` names when it is
/// `<standard>/adoption/v1` and `<standard>` is a word.
pub(super) fn standard_of(schema: &str) -> Option<&str> {
    schema
        .strip_suffix(ADOPTION_V1)
        .filter(|standard| is_word(standard))
}

/// Reads `text`, an adoption map of `standard`, into one rule per
/// `[[binding]]`: the rule `<standard>/<rule>`, such as
/// `acme-standards/BASE-50`, whose text is the binding's `note`, or its
/// owners when it has none, and whose check is its `checks`, joined. The
/// map's other tables, such as decisions and exceptions, are not read, and
/// a profile rule with no binding is not reported.
pub(super) fn read(standard: &str, text: &str) -> Result<Vec<Rule>, Invalid> {
    let map: Map = toml::from_str(text)
        .map_err(|error| Invalid(format!("it is not an adoption map: {}", error.message())))?;
    map.binding
        .into_iter()
        .map(|binding| rule(standard, binding))
        .collect()
}

/// Returns the rule of `binding` in `group`.
fn rule(group: &str, binding: Binding) -> Result<Rule, Invalid> {
    if !is_word(&binding.rule) {
        return Err(Invalid(format!(
            "it binds the rule {:?}, and a rule's id is letters, digits, `.`, `_` and `-`",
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
    Ok(Rule::new(
        group,
        binding.rule,
        text,
        binding.checks.join("; "),
    ))
}
