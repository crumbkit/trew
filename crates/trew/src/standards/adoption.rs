//! The adoption map of any standard (`<standard>/adoption/v1`), read into
//! one rule per rule id that its `[[binding]]`s name, the word limits that
//! an `[[exception]]` replaces (ADR 10), and the paths that an
//! `[[exception]]` with `paths` and no `max_words` leaves out of a
//! Dependabot ecosystems check (ADR 12). It also reads the version and the
//! commit of the standard that the map's `standards` key names (ADR 14).
//! Every standard's map shares the shape of these; trew names no standard
//! of its own (ADR 7).

use serde::Deserialize;

use super::pinned::{is_commit, is_version};
use crate::Rule;
use crate::rule::is_word;

#[cfg(test)]
mod tests;

/// The parts of an adoption map that trew reads.
#[derive(Deserialize)]
struct Map {
    /// The version and the commit of the standard that the map was last
    /// reviewed against. Any shape is read, so a value that names neither
    /// never refuses the map.
    #[serde(default)]
    standards: Option<toml::Value>,
    /// The profiles the map adopts, or `None` when it names none and so
    /// adopts every rule of its standard.
    #[serde(default)]
    profiles: Option<Vec<String>>,
    /// Each binding of a rule to the files that meet it.
    #[serde(default)]
    binding: Vec<Binding>,
    /// The map's departures, of which trew reads those that set
    /// `max_words` and those that name `paths` of a rule with a Dependabot
    /// ecosystems check, so any other shape is left alone.
    #[serde(default)]
    exception: Option<toml::Value>,
}

/// One `[[exception]]` that sets `max_words`. Its other keys are not read.
#[derive(Deserialize)]
struct Exception {
    /// The rule's id, such as `BASE-50`.
    rule: String,
    /// The files whose limit it replaces, from the map's folder.
    #[serde(default)]
    paths: Vec<String>,
    /// The most words each of the files may hold.
    max_words: u32,
    /// Why.
    #[serde(default)]
    reason: String,
}

/// An adoption map as trew reads it.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Adoption {
    /// What the map's `standards` key names, or `None` when the map has no
    /// such key.
    pub(super) pin: Option<MapPin>,
    /// The profiles the map adopts, or `None` when it has no `profiles`.
    pub(super) profiles: Option<Vec<String>>,
    /// One rule per rule id that a `[[binding]]` names.
    pub(super) rules: Vec<Rule>,
    /// Each word limit an `[[exception]]` replaces, one per path.
    pub(super) raises: Vec<Raise>,
    /// Each path an `[[exception]]` with no `max_words` names.
    pub(super) leaves: Vec<Leave>,
}

/// What the `standards` key of an adoption map names. A part that is
/// missing or that trew cannot read is `None`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct MapPin {
    /// The standard's version, such as `0.1.0` or `draft`.
    pub(super) version: Option<String>,
    /// The standard's commit, whole or short, in lowercase hex digits.
    pub(super) commit: Option<String>,
}

impl MapPin {
    /// Reads `standards`, the value of a map's `standards` key.
    fn of(standards: &toml::Value) -> Self {
        let text = |key: &str, reads: fn(&str) -> bool| {
            standards
                .get(key)
                .and_then(toml::Value::as_str)
                .filter(|text| reads(text))
                .map(str::to_owned)
        };
        Self {
            version: text("version", is_version),
            commit: text("commit", is_commit),
        }
    }
}

/// A path that an `[[exception]]` with `paths` and no `max_words` names.
/// trew reads it only for a rule with a Dependabot ecosystems check, which
/// leaves the path out.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Leave {
    /// The rule's id, such as `REPO-2`.
    rule: String,
    /// The file or folder, from the map's folder.
    path: String,
    /// Why.
    reason: String,
}

/// One `[[exception]]` with `paths` and no `max_words`. Its other keys are
/// not read.
#[derive(Deserialize)]
struct PathsException {
    /// The rule's id.
    rule: String,
    /// The files or folders it names, from the map's folder.
    paths: Vec<String>,
    /// Why.
    #[serde(default)]
    reason: String,
}

/// The word limit that an exception sets for one file.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Raise {
    /// The rule's id, such as `BASE-50`.
    rule: String,
    /// The file, from the map's folder.
    path: String,
    /// The most words the file may hold.
    max_words: u32,
    /// Why.
    reason: String,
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

/// Reads `text`, an adoption map of `standard`, into one rule per rule id
/// that its `[[binding]]`s name: the rule `<standard>/<rule>`, such as
/// `acme-standards/BASE-50`, whose text is each binding's `note`, or its
/// owners when it has none, and whose check is their `checks`, joined. Of
/// the map's `[[exception]]`s only those with `max_words` are read, and its
/// `profiles` is read as a list of words. Its `standards` gives the pin,
/// and never refuses the map. Its other tables, such as decisions, are not
/// read.
pub(super) fn read(standard: &str, text: &str) -> Result<Adoption, Invalid> {
    let map: Map = toml::from_str(text)
        .map_err(|error| Invalid(format!("it is not an adoption map: {}", error.message())))?;
    if let Some(profile) = map
        .profiles
        .iter()
        .flatten()
        .find(|profile| !is_word(profile))
    {
        return Err(Invalid(format!(
            "it adopts the profile {profile:?}, and a profile is letters, digits, `.`, `_` and `-`"
        )));
    }
    Ok(Adoption {
        pin: map.standards.as_ref().map(MapPin::of),
        profiles: map.profiles,
        rules: rules(standard, map.binding)?,
        raises: raises(map.exception.as_ref())?,
        leaves: leaves(map.exception.as_ref()),
    })
}

/// Returns the word limits that `exceptions`, the map's `exception` key,
/// replace, refusing one with no reason, no path or 0 words.
fn raises(exceptions: Option<&toml::Value>) -> Result<Vec<Raise>, Invalid> {
    let Some(toml::Value::Array(exceptions)) = exceptions else {
        return Ok(Vec::new());
    };
    let mut raises = Vec::new();
    for value in exceptions {
        if value.get("max_words").is_none() {
            continue;
        }
        let Exception {
            rule,
            paths,
            max_words,
            reason,
        } = value.clone().try_into().map_err(|error: toml::de::Error| {
            Invalid(format!(
                "an exception that sets max_words cannot be read: {}",
                error.message()
            ))
        })?;
        let lacks = if reason.trim().is_empty() {
            Some("sets max_words without a reason; say why in `reason`")
        } else if paths.is_empty() {
            Some("sets max_words without a path; name each file in `paths`")
        } else if max_words == 0 {
            Some("sets max_words to 0, and it must be a whole number of words above 0")
        } else {
            None
        };
        if let Some(lacks) = lacks {
            return Err(Invalid(format!("the exception of {rule} {lacks}")));
        }
        raises.extend(paths.into_iter().map(|path| Raise {
            rule: rule.clone(),
            path,
            max_words,
            reason: reason.clone(),
        }));
    }
    Ok(raises)
}

/// Returns each path that `exceptions`, the map's `exception` key, names
/// in an exception with `paths` and no `max_words`. An exception of any
/// other shape is left alone.
fn leaves(exceptions: Option<&toml::Value>) -> Vec<Leave> {
    let Some(toml::Value::Array(exceptions)) = exceptions else {
        return Vec::new();
    };
    exceptions
        .iter()
        .filter(|value| value.get("max_words").is_none())
        .filter_map(|value| value.clone().try_into::<PathsException>().ok())
        .flat_map(|exception| {
            exception.paths.into_iter().map(move |path| Leave {
                rule: exception.rule.clone(),
                path,
                reason: exception.reason.clone(),
            })
        })
        .collect()
}

/// Leaves each path of `leaves` out of the Dependabot ecosystems check of
/// its rule in `rules`, refusing one with no reason or a path the check
/// cannot name. A path of a rule without that check is left alone.
pub(super) fn leave_out(leaves: &[Leave], rules: &mut [Rule]) -> Result<(), Invalid> {
    for leave in leaves {
        let Some(check) = rules
            .iter_mut()
            .find(|rule| rule.id == leave.rule)
            .and_then(|rule| rule.dependabot.as_mut())
            .filter(|check| check.checks_ecosystems())
        else {
            continue;
        };
        if leave.reason.trim().is_empty() {
            return Err(Invalid(format!(
                "the exception of {} leaves {} out without a reason; say why in `reason`",
                leave.rule, leave.path
            )));
        }
        check
            .leave_out(&leave.path, &leave.reason)
            .map_err(Invalid)?;
    }
    Ok(())
}

/// Replaces the word limit that each of `raises` names in `rules`, refusing
/// one of a rule that the map does not bind or that has no limit.
pub(super) fn apply(raises: &[Raise], rules: &mut [Rule]) -> Result<(), Invalid> {
    for raise in raises {
        let limit = rules
            .iter_mut()
            .find(|rule| rule.id == raise.rule)
            .and_then(|rule| rule.limit.as_mut())
            .ok_or_else(|| {
                Invalid(format!(
                    "the exception of {} sets max_words, and the map binds no rule {} to which its index gives a word limit",
                    raise.rule, raise.rule
                ))
            })?;
        limit
            .raise(&raise.path, raise.max_words, &raise.reason)
            .map_err(Invalid)?;
    }
    Ok(())
}

/// Returns one rule in `group` per rule id that `bindings` name, in the
/// order of each id's first binding. A rule bound more than once, as a
/// standard that asks for one binding per owning module does, joins the
/// text of each of its bindings with a space and all their checks with
/// `; `, in map order.
fn rules(group: &str, bindings: Vec<Binding>) -> Result<Vec<Rule>, Invalid> {
    let mut joined: Vec<(String, Vec<String>, Vec<String>)> = Vec::new();
    for binding in bindings {
        if !is_word(&binding.rule) {
            return Err(Invalid(format!(
                "it binds the rule {:?}, and a rule's id is letters, digits, `.`, `_` and `-`",
                binding.rule
            )));
        }
        let text = text_of(&binding);
        match joined.iter_mut().find(|(id, _, _)| *id == binding.rule) {
            Some((_, texts, checks)) => {
                texts.push(text);
                checks.extend(binding.checks);
            }
            None => joined.push((binding.rule, vec![text], binding.checks)),
        }
    }
    Ok(joined
        .into_iter()
        .map(|(id, texts, checks)| Rule::new(group, id, texts.join(" "), checks.join("; ")))
        .collect())
}

/// Returns the text of `binding`: its note, or a sentence that names its
/// owners when it has none.
fn text_of(binding: &Binding) -> String {
    binding.note.clone().unwrap_or_else(|| {
        if binding.owners.is_empty() {
            format!("{} is met.", binding.rule)
        } else {
            format!("{} is met in {}.", binding.rule, binding.owners.join(", "))
        }
    })
}
