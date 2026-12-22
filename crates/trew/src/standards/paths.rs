//! The check of each path that standards.toml names: a person can see every
//! character of it, so no path adds a line or hides text where trew, or a
//! tool that reads trew's documents, prints it.

use std::path::Path;

use super::file::{File, line_of};
use super::{STANDARDS_FILE, StandardsError};
use crate::characters::refused_in_path;

/// Refuses the first path of `file`, the standards.toml whose text is
/// `text`, that holds a control character, a line or paragraph separator,
/// or a format character other than the zero-width joiner and non-joiner.
/// The error is at the line of the entry that names the path.
pub(super) fn check(file: &File, text: &str) -> Result<(), StandardsError> {
    let mut named: Vec<(usize, &str, &str)> = Vec::new();
    if let Some(layout) = &file.layout {
        let start = layout.span().start;
        let entry = layout.get_ref();
        for (setting, folder) in [
            ("`plans` of `[layout]`", &entry.plans),
            ("`adrs` of `[layout]`", &entry.adrs),
            ("`docs` of `[layout]`", &entry.docs),
        ] {
            named.extend(folder.iter().map(|path| (start, setting, path.as_str())));
        }
    }
    for adopt in &file.adopt {
        let start = adopt.span().start;
        let entry = adopt.get_ref();
        named.push((start, "`file` of `[[adopt]]`", &entry.file));
        let index = entry.index.iter();
        named.extend(index.map(|path| (start, "`index` of `[[adopt]]`", path.as_str())));
    }
    for group in &file.group {
        let entry = group.get_ref();
        let start = entry.name.span().start;
        let pins = entry.pin.iter().map(|pin| pin.file.as_str());
        named.extend(pins.map(|path| (start, "`file` of `[[group.pin]]`", path)));
        let limits = entry.limit.iter().map(|limit| limit.files.as_str());
        named.extend(limits.map(|path| (start, "`files` of `[[group.limit]]`", path)));
    }
    for (start, setting, path) in named {
        if let Some(character) = refused_in_path(path) {
            return Err(StandardsError::new(
                "invalid",
                Path::new(STANDARDS_FILE),
                Some(line_of(text, start)),
                format!(
                    "{setting} holds the character {}, and it takes a path without control or invisible characters; write the path without it, and rename the file or folder when its name holds it",
                    character.escape_unicode()
                ),
            ));
        }
    }
    Ok(())
}
