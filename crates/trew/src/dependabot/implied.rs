//! Which ecosystems a repository's files imply, and in which folders.

use std::collections::{BTreeMap, BTreeSet};

use super::EcosystemEntry;
use super::glob::{matches_name, matches_rooted};

/// Returns each ecosystem and folder that `files`, paths from the
/// repository's root joined by `/`, imply, with the first file that
/// implies it. A folder is written as [`super::glob::normal`] writes it.
pub(super) fn implied(
    files: &BTreeSet<String>,
    ecosystems: &[EcosystemEntry],
) -> BTreeMap<(String, String), String> {
    let mut implied = BTreeMap::new();
    for file in files {
        let (dir, name) = file.rsplit_once('/').unwrap_or(("", file.as_str()));
        for ecosystem in ecosystems {
            let Some(folder) = folder_of(ecosystem, files, file, dir, name) else {
                continue;
            };
            implied
                .entry((ecosystem.name.clone(), folder))
                .or_insert_with(|| file.clone());
        }
    }
    implied
}

/// Returns the folder in which `file`, in the folder `dir` with the name
/// `name`, implies `ecosystem`, or `None` when it implies nothing.
fn folder_of(
    ecosystem: &EcosystemEntry,
    files: &BTreeSet<String>,
    file: &str,
    dir: &str,
    name: &str,
) -> Option<String> {
    let mut named = false;
    for pattern in &ecosystem.files {
        if let Some(rooted) = pattern.strip_prefix('/') {
            if matches_rooted(rooted, file) {
                return Some("/".to_owned());
            }
        } else if matches_name(pattern, name) {
            named = true;
        }
    }
    if !named
        || ecosystem
            .unless
            .iter()
            .any(|unless| files.contains(&joined(dir, unless)))
    {
        return None;
    }
    let root = if ecosystem.roots.is_empty() {
        dir
    } else {
        ancestors(dir)
            .find(|folder| {
                ecosystem
                    .roots
                    .iter()
                    .any(|root| files.contains(&joined(folder, root)))
            })
            .unwrap_or(dir)
    };
    Some(format!("/{root}"))
}

/// Returns `dir` and each folder above it, the root last as `""`.
fn ancestors(dir: &str) -> impl Iterator<Item = &str> {
    let mut next = Some(dir);
    std::iter::from_fn(move || {
        let current = next?;
        next = match current.rsplit_once('/') {
            Some((parent, _)) => Some(parent),
            None if current.is_empty() => None,
            None => Some(""),
        };
        Some(current)
    })
}

/// Returns the path of `name` in the folder `dir`.
fn joined(dir: &str, name: &str) -> String {
    if dir.is_empty() {
        name.to_owned()
    } else {
        format!("{dir}/{name}")
    }
}
