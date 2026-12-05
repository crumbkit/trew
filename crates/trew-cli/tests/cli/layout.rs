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

/// The crumbkit rules that trew binds in crumbkit-standards.toml: the rules
/// of the crumbkit, crumbkit-durable and crumbkit-process profiles, one for
/// each crumbkit crate that trew's packages name as a dependency.
const CRUMBKIT_RULES: [&str; 10] = [
    "crumbkit/KIT-1",
    "crumbkit/KIT-2",
    "crumbkit/KIT-3",
    "crumbkit/KIT-4",
    "crumbkit/KIT-5",
    "crumbkit/KIT-6",
    "crumbkit/KIT-7",
    "crumbkit/KIT-DUR-1",
    "crumbkit/KIT-DUR-2",
    "crumbkit/KIT-PROC-1",
];

#[test]
fn trews_own_rules_include_the_crumbkit_rules_of_each_crumbkit_crate_it_uses() {
    let output = trew(&root(), &["list", "--json", "--all"]);
    assert_exit(&output, 0);
    let document = json_of(&output);
    let listed: Vec<&str> = document["data"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|row| row["rule"].as_str())
        .collect();
    for rule in CRUMBKIT_RULES {
        assert!(
            listed.contains(&rule),
            "trew list names no {rule}; crumbkit-standards.toml binds it: {listed:?}"
        );
    }
}

#[test]
fn a_doc_near_trews_max_words_warns() {
    let standards = std::fs::read_to_string(root().join("standards.toml")).unwrap();
    let long = vec!["word"; 961].join(" ");
    let mut files = vec![
        ("standards.toml".to_owned(), standards.clone()),
        ("docs/plans/a-plan.md".to_owned(), long),
        ("docs/adr/README.md".to_owned(), "decisions\n".to_owned()),
    ];
    for path in adopted_paths(&standards) {
        let text = std::fs::read_to_string(root().join(&path)).unwrap();
        files.push((path, text));
    }
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let dir = repository(&files);
    let output = trew(dir.path(), &["validate", "--json"]);
    assert_exit(&output, 0);
    let warnings = json_of(&output)["data"]["warnings"].to_string();
    assert!(warnings.contains("docs/plans/a-plan.md"), "{warnings}");
}

/// Returns the file and the index of each `[[adopt]]` entry of the
/// standards.toml `text`, read from its `file = "..."` and
/// `index = "..."` lines, which only `[[adopt]]` entries hold.
fn adopted_paths(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            let (key, value) = line.split_once('=')?;
            ["file", "index"]
                .contains(&key.trim())
                .then(|| value.trim().trim_matches('"').to_owned())
        })
        .collect()
}
