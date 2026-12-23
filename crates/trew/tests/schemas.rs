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
    assert_committed("trew-standards-v3.schema.json", &trew::standards_schema());
}

#[test]
fn the_committed_results_schema_equals_the_generated_one() {
    assert_committed("trew-results-v1.schema.json", &trew::results_schema());
}

#[test]
fn the_committed_index_schema_equals_the_generated_one() {
    assert_committed("trew-index-v5.schema.json", &trew::index_schema());
}

#[test]
fn the_committed_secrets_schema_equals_the_generated_one() {
    assert_committed("trew-secrets-v1.schema.json", &trew::secrets_schema());
}

#[test]
fn the_secrets_schema_refuses_unknown_keys_and_marks_what_a_full_record_needs() {
    let schema = trew::secrets_schema();
    assert_eq!(schema["additionalProperties"], Value::from(false));
    let text = schema.to_string();
    for key in [
        "\"reason\"",
        "\"access\"",
        "\"rotate_days\"",
        "\"person_step\"",
        "\"remove_when\"",
    ] {
        assert!(text.contains(key), "{key} is missing from {text}");
    }
    assert!(!text.contains("\"value\""), "{text}");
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
        "opt_out",
        "not_applicable",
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

/// Reads the file `name` in `schemas/`.
fn committed(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../schemas")
        .join(name);
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// Returns the schema of `trew/compliance-report/v1`: the pinned copy of
/// `rules/report/v3` with trew's own id, the results `not_reported`,
/// `opted_out` and `not_applicable`, each rule's `reason`, `link` and
/// `declared_by`, a group's counts of the three results, and the optional
/// list `standards`.
fn trew_compliance_report_v1_schema() -> Value {
    let mut schema = committed("rules-report-v3.schema.json");
    schema["title"] = Value::from("trew/compliance-report/v1");
    schema["description"] = Value::from(
        "`trew/compliance-report/v1`: what `trew report --out` writes for one repository. It is Board's `rules/report/v3`, which schemas/rules-report-v3.schema.json copies, with three more results for a rule of an adopted standard that no binding measures: `not_reported` for a rule of an adopted profile that nothing accounts for, `opted_out` for one that standards.toml's `[[opt_out]]` names, and `not_applicable` for one that `[[not_applicable]]` names or whose profile the map does not adopt. Each rule also has `reason`, `link` and `declared_by`, and a group counts the three results. `standards`, which trew 0.8.0 and older did not write, lists the version of each adopted standard. `board.version` is `trew <version>`.",
    );
    schema["properties"]["$type"]["const"] = Value::from("trew/compliance-report/v1");
    schema["$defs"]["BoardRead"]["properties"]["version"]["pattern"] =
        Value::from("^trew [0-9]+(\\.[0-9]+)*$");
    let added = [
        (
            "not_reported",
            "Rules of an adopted profile that no binding, opt-out or not-applicable entry names.",
        ),
        (
            "opted_out",
            "Rules that standards.toml's `[[opt_out]]` names.",
        ),
        (
            "not_applicable",
            "Rules that standards.toml's `[[not_applicable]]` names, or whose profile the map does not adopt.",
        ),
    ];
    let row = &mut schema["$defs"]["Row"];
    for (word, _) in added {
        row["properties"]["result"]["enum"]
            .as_array_mut()
            .unwrap()
            .push(Value::from(word));
    }
    row["properties"]["result"]["description"] = Value::from(format!(
        "{} `not_reported`, `opted_out` and `not_applicable` are a rule of an adopted standard that no binding measures; its `requirement` is null.",
        row["properties"]["result"]["description"].as_str().unwrap()
    ));
    let nullable = |description: &str, kind: Value| {
        serde_json::json!({
            "anyOf": [kind, {"type": "null"}],
            "description": description,
        })
    };
    row["properties"]["reason"] = nullable(
        "Why the rule is opted out or not applicable, from 1 to 1,000 characters; null for any other result.",
        serde_json::json!({"type": "string", "minLength": 1, "maxLength": 1000, "x-board-prose": true}),
    );
    row["properties"]["link"] = nullable(
        "The decision or issue that an opt-out or a not-applicable entry links, as an https address; null when it links none and for any other result.",
        serde_json::json!({"type": "string", "pattern": "^https://\\S+$"}),
    );
    row["properties"]["declared_by"] = nullable(
        "`standards.toml` when its entry declares the rule opted out or not applicable, `profile` when the map adopts no profile that holds it; null for any other result.",
        serde_json::json!({"type": "string", "enum": ["standards.toml", "profile"]}),
    );
    for key in ["reason", "link", "declared_by"] {
        row["required"]
            .as_array_mut()
            .unwrap()
            .push(Value::from(key));
    }
    let counts = &mut schema["$defs"]["Counts"];
    for (word, description) in added {
        counts["properties"][word] =
            serde_json::json!({"description": description, "minimum": 0, "type": "integer"});
        counts["required"]
            .as_array_mut()
            .unwrap()
            .push(Value::from(word));
    }
    // `standards` is not in the root's `required`, because the reports of
    // trew 0.8.0 and older have the same id and lack it (ADR 14).
    schema["properties"]["standards"] = serde_json::json!({
        "type": "array",
        "items": {"$ref": "#/$defs/PinnedStandard"},
        "description": "Each standard that standards.toml adopts, with the version and the commit that its adoption map names, in `[[adopt]]` order; empty when it adopts none, and absent in a report of trew 0.8.0 or older. Two maps of one standard give one entry when they name the same version and commit, and otherwise one each.",
    });
    schema["$defs"]["PinnedStandard"] = serde_json::json!({
        "type": "object",
        "description": "The version of a standard that a repository pins.",
        "additionalProperties": false,
        "properties": {
            "standard": {
                "type": "string",
                "pattern": "^[A-Za-z0-9][A-Za-z0-9._-]*$",
                "description": "The standard's name, from the `schema` of its adoption map.",
            },
            "source": nullable(
                "The repository the standard comes from, as its index names it; null when the standard has no index or the index names no `<owner>/<name>`.",
                serde_json::json!({"type": "string", "pattern": "^[A-Za-z0-9][A-Za-z0-9._-]*/[A-Za-z0-9][A-Za-z0-9._-]*$"}),
            ),
            "version": nullable(
                "The version that the map names, such as `0.1.0` or `draft`; null when it names none that trew can read.",
                serde_json::json!({"type": "string", "pattern": "^[A-Za-z0-9][A-Za-z0-9._+-]*$"}),
            ),
            "commit": nullable(
                "The commit of `source` that the map names, whole or short, or the index's commit when the map has no `standards` key; null when the map's is not a commit, or when a map without the key has no index.",
                serde_json::json!({"type": "string", "pattern": "^[0-9a-f]{7,64}$"}),
            ),
        },
        "required": ["standard", "source", "version", "commit"],
    });
    schema
}

#[test]
fn the_report_schema_describes_standards_and_does_not_require_it() {
    let schema = trew_compliance_report_v1_schema();
    assert_eq!(schema["additionalProperties"], Value::from(false));
    assert_eq!(schema["properties"]["standards"]["type"], "array");
    let required = schema["required"].as_array().unwrap();
    assert!(
        !required.contains(&Value::from("standards")),
        "{required:?}"
    );
    let entry = &schema["$defs"]["PinnedStandard"];
    assert_eq!(entry["additionalProperties"], Value::from(false));
    assert_eq!(
        entry["required"],
        serde_json::json!(["standard", "source", "version", "commit"])
    );
}

#[test]
fn the_committed_trew_report_schema_is_the_rules_report_v3_copy_with_what_trew_adds() {
    assert_committed(
        "trew-compliance-report-v1.schema.json",
        &trew_compliance_report_v1_schema(),
    );
}
