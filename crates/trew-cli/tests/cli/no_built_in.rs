//! trew knows no language and no standard: every standard reaches it
//! through an index the repository commits (ADR 7). This test reads every
//! file under crates/ and fails on the name of a standard or of a pin file
//! that trew once built in. The names are spelled in parts here, so this
//! file does not name them either. It leaves out crates/trew-cli/skill,
//! the skill for agents, which names crumbkit's standards as ones to look
//! for and which the binary does not embed, and
//! crates/trew-cli/tests/fixtures/compliance-results, which holds other
//! repositories' scripts byte for byte for the golden test of `trew
//! results from-jobs`, and their tables.

use std::path::{Path, PathBuf};

/// The names trew no longer holds, each in two parts.
const FORMER: [(&str, &str); 8] = [
    ("rust", "-standards"),
    ("typescript", "-standards"),
    ("swift", "-standards"),
    ("rust-", "toolchain"),
    (".node", "-version"),
    (".xcode", "-version"),
    ("Package", ".swift"),
    ("go", ".mod"),
];

/// Returns every file under `dir`, at any depth.
fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(next) = pending.pop() {
        for entry in std::fs::read_dir(&next).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

#[test]
fn no_file_under_crates_names_a_standard_or_a_pin_file_that_trew_once_built_in() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let crates = manifest.parent().unwrap();
    let skill = manifest.join("skill");
    let copies = manifest.join("tests/fixtures/compliance-results");
    let mut named = Vec::new();
    for file in files_under(crates) {
        if file.starts_with(&skill) || file.starts_with(&copies) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        for (first, second) in FORMER {
            let name = format!("{first}{second}");
            if text.contains(&name) || file.to_string_lossy().contains(&name) {
                named.push(format!("{} names {name}", file.display()));
            }
        }
    }
    assert!(named.is_empty(), "{}", named.join("\n"));
}
