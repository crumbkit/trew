//! The adoption maps of crumbkit's Rust, TypeScript and Swift standards
//! (`rust-standards/adoption/v1`, `typescript-standards/adoption/v1` and
//! `swift-standards/adoption/v1`), read into one rule per binding. The three
//! share the shape of a `[[binding]]`.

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
    let Some((_, group)) = SCHEMAS.iter().find(|(known, _)| *known == schema) else {
        return Err(Unread::UnknownSchema(schema.to_owned()));
    };
    let map: Map = toml::from_str(text).map_err(|error| {
        Unread::Invalid(format!("it is not an adoption map: {}", error.message()))
    })?;
    map.binding
        .into_iter()
        .map(|binding| rule(group, binding))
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
