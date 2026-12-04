//! The adoption maps of crumbkit's Rust, TypeScript and Swift standards
//! (`rust-standards/adoption/v1`, `typescript-standards/adoption/v1` and
//! `swift-standards/adoption/v1`), and of any other standard whose index
//! the repository commits (`<standard>/adoption/v1`), read into one rule
//! per binding. They all share the shape of a `[[binding]]`.

use serde::Deserialize;

use crate::Rule;
use crate::rule::is_word;

#[cfg(test)]
mod tests;

/// The adoption schemas trew reads, each with the group of its rules,
/// which is also the standard whose index (concern.rs) names each rule's
/// concern group.
const SCHEMAS: [(&str, &str); 3] = [
    ("rust-standards/adoption/v1", "rust-standards"),
    ("typescript-standards/adoption/v1", "typescript-standards"),
    ("swift-standards/adoption/v1", "swift-standards"),
];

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

/// Why an adoption map was not read.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Unread {
    /// No reader of this trew reads the map's `schema`.
    UnknownSchema(String),
    /// The map breaks its schema, as the sentence says.
    Invalid(String),
}

/// The end of every adoption map's `schema`, after its standard.
const ADOPTION_V1: &str = "/adoption/v1";

/// Returns the built-in standard whose adoption schema is `schema`, such
/// as `rust-standards` for `rust-standards/adoption/v1`.
pub(super) fn built_in(schema: &str) -> Option<&'static str> {
    SCHEMAS
        .iter()
        .find(|(known, _)| *known == schema)
        .map(|(_, standard)| *standard)
}

/// Returns true when `standard` is one of trew's built-in standards.
pub(super) fn is_built_in(standard: &str) -> bool {
    SCHEMAS.iter().any(|(_, known)| *known == standard)
}

/// Returns the standard that `schema` names when it is
/// `<standard>/adoption/v1` and `<standard>` is a word.
pub(super) fn standard_of(schema: &str) -> Option<&str> {
    schema
        .strip_suffix(ADOPTION_V1)
        .filter(|standard| is_word(standard))
}

/// Returns the names of the schemas trew reads, for a refusal.
pub(super) fn known() -> String {
    SCHEMAS
        .iter()
        .map(|(schema, _)| *schema)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Reads `text`, an adoption map whose top-level `schema` is `schema`, into
/// one rule per `[[binding]]`: the rule `<standard>/<rule>`, such as
/// `rust-standards/BASE-50`, whose text is the binding's `note`, or its
/// owners when it has none, and whose check is its `checks`, joined. The
/// map's other tables, such as decisions and exceptions, are not read, and
/// a profile rule with no binding is not reported.
pub(super) fn read(schema: &str, text: &str) -> Result<Vec<Rule>, Unread> {
    let Some(group) = built_in(schema) else {
        return Err(Unread::UnknownSchema(schema.to_owned()));
    };
    read_as(group, text)
}

/// Reads `text`, an adoption map of `standard`, as [`read`] does, into
/// rules of the group `standard`.
pub(super) fn read_as(standard: &str, text: &str) -> Result<Vec<Rule>, Unread> {
    let map: Map = toml::from_str(text).map_err(|error| {
        Unread::Invalid(format!("it is not an adoption map: {}", error.message()))
    })?;
    map.binding
        .into_iter()
        .map(|binding| rule(standard, binding))
        .collect()
}

/// Returns the rule of `binding` in `group`.
fn rule(group: &str, binding: Binding) -> Result<Rule, Unread> {
    if !is_word(&binding.rule) {
        return Err(Unread::Invalid(format!(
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
