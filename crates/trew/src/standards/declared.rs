//! The rules of the adopted standards that no binding measures: those
//! standards.toml's `[[opt_out]]` and `[[not_applicable]]` declare, those
//! of a profile the maps do not adopt, and those of an adopted profile that
//! nothing accounts for (ADR 11).

use std::collections::BTreeMap;
use std::path::Path;

use toml::Spanned;

use super::adopt::Catalogue;
use super::file::{DeclarationEntry, File, line_of};
use super::{STANDARDS_FILE, StandardsError};
use crate::rule::is_word;
use crate::{Declaration, DeclaredBy, Rule, Stance, Unbound};

#[cfg(test)]
mod tests;

/// The most characters a declaration's `reason` holds.
pub(crate) const REASON_MAX_CHARS: usize = 1000;

/// One declaration of standards.toml, checked.
struct Declared {
    /// The rule's standard.
    standard: String,
    /// The rule's id.
    id: String,
    /// What the entry says.
    stance: Stance,
}

/// Returns every rule of `catalogues` that no rule of `bound` is, in the
/// order of the catalogues and, within one, of its index's rule ids, or of
/// the entries when it has no index: each that `file` declares, then, for
/// a `trew/index/v3` or `v4` index, each of a profile no map adopts as
/// `not_applicable` and each of an adopted profile as `not_reported`.
///
/// It refuses, at the entry's line of `text`, a declaration of a rule that
/// is not in a profile an adopted map adopts (`unknown_rule`), one whose
/// reason is blank or longer than 1,000 characters or whose link is not an
/// https address (`invalid`), and one of a rule that a map binds or that is
/// declared twice (`declared_twice`).
pub(super) fn unbound(
    file: &File,
    text: &str,
    catalogues: &[Catalogue],
    bound: &[Rule],
) -> Result<Vec<Unbound>, StandardsError> {
    let mut declared: Vec<Declared> = Vec::new();
    let entries = file.opt_out.iter().map(|entry| ("opt_out", entry)).chain(
        file.not_applicable
            .iter()
            .map(|entry| ("not_applicable", entry)),
    );
    for (table, entry) in entries {
        let one = check(table, entry, text, catalogues, bound)?;
        if declared
            .iter()
            .any(|other| other.standard == one.standard && other.id == one.id)
        {
            return Err(at(
                text,
                entry,
                "declared_twice",
                format!(
                    "{}/{} is declared twice; keep one `[[opt_out]]` or `[[not_applicable]]` entry for it",
                    one.standard, one.id
                ),
            ));
        }
        declared.push(one);
    }
    let mut unbound = Vec::new();
    for catalogue in catalogues {
        let (of_standard, rest): (Vec<Declared>, Vec<Declared>) = declared
            .into_iter()
            .partition(|one| one.standard == catalogue.standard);
        declared = rest;
        let Some(rules) = &catalogue.rules else {
            unbound.extend(of_standard.into_iter().map(|one| Unbound {
                group: one.standard,
                id: one.id,
                concern: None,
                stance: one.stance,
            }));
            continue;
        };
        let mut by_id: BTreeMap<String, Stance> = of_standard
            .into_iter()
            .map(|one| (one.id, one.stance))
            .collect();
        for (id, indexed) in rules {
            let stance = match (by_id.remove(id), &indexed.profile) {
                (Some(stance), _) => stance,
                (None, _) if is_bound(bound, &catalogue.standard, id) || catalogue.v2 => continue,
                (None, Some(profile)) if !catalogue.adopts(profile) => {
                    Stance::NotApplicable(Declaration {
                        reason: format!("The map adopts no {profile} profile."),
                        link: None,
                        by: DeclaredBy::Profile,
                    })
                }
                (None, _) => Stance::NotReported,
            };
            unbound.push(Unbound {
                group: catalogue.standard.clone(),
                id: id.clone(),
                concern: Some(indexed.group.clone()),
                stance,
            });
        }
    }
    Ok(unbound)
}

/// Checks the declaration `entry` of the table `table` against the adopted
/// `catalogues` and the `bound` rules, and returns what it declares.
fn check(
    table: &str,
    entry: &Spanned<DeclarationEntry>,
    text: &str,
    catalogues: &[Catalogue],
    bound: &[Rule],
) -> Result<Declared, StandardsError> {
    let declaration = entry.get_ref();
    let rule = declaration.rule.as_str();
    let unknown = |why: &str| {
        at(
            text,
            entry,
            "unknown_rule",
            format!("the `[[{table}]]` entry names {rule}, {why}"),
        )
    };
    let (standard, id) = rule
        .split_once('/')
        .filter(|(_, id)| is_word(id))
        .ok_or_else(|| {
            unknown("which is not a rule's full name, such as acme-standards/BASE-50")
        })?;
    let catalogue = catalogues
        .iter()
        .find(|catalogue| catalogue.standard == standard)
        .ok_or_else(|| unknown("whose standard no `[[adopt]]` entry adopts"))?;
    if let Some(rules) = &catalogue.rules {
        let indexed = rules
            .get(id)
            .ok_or_else(|| unknown("which the index of its standard lacks"))?;
        if let Some(profile) = &indexed.profile
            && !catalogue.adopts(profile)
        {
            return Err(unknown(&format!(
                "which is in the profile {profile}, and the map adopts no {profile} profile, so the rule is already not_applicable"
            )));
        }
    }
    let reason = declaration.reason.trim();
    let chars = declaration.reason.chars().count();
    if reason.is_empty() || chars > REASON_MAX_CHARS {
        return Err(at(
            text,
            entry,
            "invalid",
            format!(
                "the `[[{table}]]` entry of {rule} has a reason of {chars} characters; say why in 1 to {REASON_MAX_CHARS} characters"
            ),
        ));
    }
    if let Some(link) = &declaration.link
        && !is_https(link)
    {
        return Err(at(
            text,
            entry,
            "invalid",
            format!(
                "the `[[{table}]]` entry of {rule} links {link:?}, and a link is an https address, such as https://github.com/acme/widgets/issues/1"
            ),
        ));
    }
    if is_bound(bound, standard, id) {
        return Err(at(
            text,
            entry,
            "declared_twice",
            format!(
                "{rule} is bound in its adoption map and declared in `[[{table}]]`; remove the binding or the entry"
            ),
        ));
    }
    let declared = Declaration {
        reason: declaration.reason.clone(),
        link: declaration.link.clone(),
        by: DeclaredBy::StandardsToml,
    };
    Ok(Declared {
        standard: standard.to_owned(),
        id: id.to_owned(),
        stance: if table == "opt_out" {
            Stance::OptedOut(declared)
        } else {
            Stance::NotApplicable(declared)
        },
    })
}

/// Returns true when a rule of `bound` is `standard`'s rule `id`.
fn is_bound(bound: &[Rule], standard: &str, id: &str) -> bool {
    bound
        .iter()
        .any(|rule| rule.group == standard && rule.id == id)
}

/// Returns true when `link` is an https address: `https://`, then at least
/// one character and no whitespace.
fn is_https(link: &str) -> bool {
    link.strip_prefix("https://")
        .is_some_and(|rest| !rest.is_empty() && !rest.contains(char::is_whitespace))
}

/// Returns the error `trew::standards::<reason>` at the line of `entry`.
fn at<T>(text: &str, entry: &Spanned<T>, reason: &str, message: String) -> StandardsError {
    StandardsError::new(
        reason,
        Path::new(STANDARDS_FILE),
        Some(line_of(text, entry.span().start)),
        message,
    )
}
