//! The patterns a Dependabot check reads: the file patterns of an index's
//! `[[ecosystem]]`, in which `*` matches any characters within a name, and
//! the `directory` and `directories` of `.github/dependabot.yml`, in which
//! `*` also matches within a name and `**` matches any number of folders.

/// The characters of a glob that trew does not read.
const UNREAD: [char; 7] = ['?', '[', ']', '{', '}', '!', '\\'];

/// Refuses `pattern`, a file pattern of an `[[ecosystem]]`, unless it is a
/// name, or a path from the root that starts with `/`, whose names hold
/// no glob syntax but `*`.
pub(super) fn check_file_pattern(pattern: &str) -> Result<(), String> {
    let names: Vec<&str> = match pattern.strip_prefix('/') {
        Some(path) => path.split('/').collect(),
        None if pattern.contains('/') => {
            return Err(
                "a pattern with a folder starts with `/`, from the repository's root".to_owned(),
            );
        }
        None => vec![pattern],
    };
    if names
        .iter()
        .any(|name| name.is_empty() || *name == "." || *name == ".." || name.contains("**"))
    {
        return Err("each name is a name, without `.`, `..` or `**`".to_owned());
    }
    if pattern.contains(UNREAD) {
        return Err("the only pattern character is `*`".to_owned());
    }
    Ok(())
}

/// Returns true when `name` matches `pattern`, in which `*` matches any
/// characters, none included.
pub(super) fn matches_name(pattern: &str, name: &str) -> bool {
    let mut parts = pattern.split('*');
    let Some(first) = parts.next() else {
        return pattern == name;
    };
    let Some(mut rest) = name.strip_prefix(first) else {
        return false;
    };
    let parts: Vec<&str> = parts.collect();
    let Some((last, middle)) = parts.split_last() else {
        return rest.is_empty();
    };
    for part in middle {
        match rest.find(part) {
            Some(at) => rest = rest.get(at + part.len()..).unwrap_or_default(),
            None => return false,
        }
    }
    rest.len() >= last.len() && rest.ends_with(last)
}

/// Returns true when the path `path`, of names joined by `/` from the
/// root, matches the rooted pattern `pattern` without its leading `/`,
/// name by name.
pub(super) fn matches_rooted(pattern: &str, path: &str) -> bool {
    let patterns: Vec<&str> = pattern.split('/').collect();
    let names: Vec<&str> = path.split('/').collect();
    patterns.len() == names.len()
        && patterns
            .iter()
            .zip(&names)
            .all(|(pattern, name)| matches_name(pattern, name))
}

/// Returns `directory` as trew compares folders: `/` and then its names
/// joined by `/`, with no `/` at the end, or `/` for the root.
pub(super) fn normal(directory: &str) -> String {
    let names: Vec<&str> = directory
        .split('/')
        .filter(|name| !name.is_empty() && *name != ".")
        .collect();
    format!("/{}", names.join("/"))
}

/// Returns whether `folder`, a normal folder such as `/deploy/web`, matches
/// `pattern`, a `directories` value of `.github/dependabot.yml`, or why
/// trew cannot read the pattern.
pub(super) fn matches_directory(pattern: &str, folder: &str) -> Result<bool, String> {
    if pattern.contains(UNREAD) {
        return Err(format!(
            "the directories value {pattern:?} uses glob syntax that trew does not read; use `*` and `**`, or list each folder"
        ));
    }
    let pattern = normal(pattern);
    let patterns: Vec<&str> = names(&pattern);
    let folders: Vec<&str> = names(folder);
    Ok(match_names(&patterns, &folders))
}

/// Returns the names of a normal folder, none for the root.
fn names(folder: &str) -> Vec<&str> {
    folder.split('/').filter(|name| !name.is_empty()).collect()
}

/// Returns true when `folders` matches `patterns`, in which `**` matches
/// any number of names.
fn match_names(patterns: &[&str], folders: &[&str]) -> bool {
    match (patterns.split_first(), folders.split_first()) {
        (None, None) => true,
        (Some((&"**", rest)), _) => {
            match_names(rest, folders)
                || folders
                    .split_first()
                    .is_some_and(|(_, after)| match_names(patterns, after))
        }
        (Some((pattern, rest)), Some((folder, after))) => {
            matches_name(pattern, folder) && match_names(rest, after)
        }
        (Some(_), None) | (None, Some(_)) => false,
    }
}
