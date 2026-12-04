//! trew's own standards.toml: its layout folders exist and no Markdown file
//! in them is near `max_words`, so `trew validate` passes on trew's tree
//! with no warning.

use std::path::{Path, PathBuf};

use serde_json::json;

use crate::support::{assert_exit, json_of, repository, trew};

/// The repository's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

#[test]
fn trews_own_standards_toml_validates_with_no_warning() {
    let output = trew(&root(), &["validate", "--json"]);
    assert_exit(&output, 0);
    let data = &json_of(&output)["data"];
    assert_eq!(data["layout"], json!(["docs/plans", "docs/adr", "docs"]));
    assert_eq!(
        data["warnings"],
        json!([]),
        "a doc is near max_words; make it a folder of the same name with an index.md"
    );
}

#[test]
fn a_doc_near_trews_max_words_warns() {
    let standards = std::fs::read_to_string(root().join("standards.toml")).unwrap();
    let adopted = std::fs::read_to_string(root().join("rust-standards.toml")).unwrap();
    let long = vec!["word"; 961].join(" ");
    let dir = repository(&[
        ("standards.toml", &standards),
        ("rust-standards.toml", &adopted),
        ("docs/plans/a-plan.md", &long),
        ("docs/adr/README.md", "decisions\n"),
    ]);
    let output = trew(dir.path(), &["validate", "--json"]);
    assert_exit(&output, 0);
    let warnings = json_of(&output)["data"]["warnings"].to_string();
    assert!(warnings.contains("docs/plans/a-plan.md"), "{warnings}");
}
