//! The JSON Schemas in `schemas/` at the repository's root equal the ones
//! the library generates from its types. `SNAPSHOTS=overwrite` rewrites
//! them.

#![cfg(test)]
#![expect(
    clippy::disallowed_methods,
    reason = "the test reads and rewrites the committed schema files"
)]

use std::path::Path;

use serde_json::Value;

/// Compares `schema` with the file `name` in `schemas/`, or rewrites the
/// file when `SNAPSHOTS=overwrite` is set.
fn assert_committed(name: &str, schema: &Value) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../schemas")
        .join(name);
    let generated = format!("{}\n", serde_json::to_string_pretty(schema).unwrap());
    if std::env::var_os("SNAPSHOTS").is_some_and(|value| value == "overwrite") {
        std::fs::write(&path, &generated).unwrap();
        return;
    }
    let committed = std::fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(
        generated,
        committed,
        "{} differs from the generated schema; run SNAPSHOTS=overwrite cargo nextest run -p trew --test schemas to rewrite it",
        path.display()
    );
}

#[test]
fn the_committed_standards_schema_equals_the_generated_one() {
    assert_committed("trew-standards-v1.schema.json", &trew::standards_schema());
}

#[test]
fn the_committed_results_schema_equals_the_generated_one() {
    assert_committed("trew-results-v1.schema.json", &trew::results_schema());
}

#[test]
fn the_committed_index_schema_equals_the_generated_one() {
    assert_committed("trew-index-v2.schema.json", &trew::index_schema());
}

#[test]
fn the_index_schema_refuses_unknown_keys_and_requires_each_commit() {
    let index = trew::index_schema();
    assert_eq!(index["additionalProperties"], Value::from(false));
    let required: Vec<&str> = index["required"]
        .as_array()
        .unwrap()
        .iter()
        .map(|key| key.as_str().unwrap())
        .collect();
    for key in ["standard", "source", "commit", "groups_commit"] {
        assert!(
            required.contains(&key),
            "{key} is missing from {required:?}"
        );
    }
    let standards = trew::standards_schema().to_string();
    assert!(standards.contains("\"index\""), "{standards}");
}

#[test]
fn the_standards_schema_names_every_section_and_the_results_schema_its_three_results() {
    let standards = trew::standards_schema();
    let keys: Vec<&String> = standards["properties"]
        .as_object()
        .unwrap()
        .keys()
        .collect();
    for key in [
        "schema",
        "repository",
        "set",
        "layout",
        "adopt",
        "rule",
        "review",
        "group",
        "suite",
    ] {
        assert!(
            keys.iter().any(|known| *known == key),
            "{key} is missing from {keys:?}"
        );
    }
    let results = trew::results_schema().to_string();
    for word in ["\"pass\"", "\"fail\"", "\"not_run\""] {
        assert!(results.contains(word), "{word} is missing");
    }
}
