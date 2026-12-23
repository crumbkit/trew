//! The JSON Schemas of the files trew reads, generated from the types that
//! read them. `schemas/` at the repository's root holds a copy of each,
//! which a test keeps equal to these.

use schemars::Schema;
use schemars::generate::SchemaSettings;
use schemars::transform::RecursiveTransform;
use serde_json::Value;

/// Returns the settings of standards.toml's schema: draft 2020-12, with an optional
/// key that may be left out but never holds `null`, which TOML cannot
/// write.
fn settings() -> SchemaSettings {
    SchemaSettings::draft2020_12().with_transform(RecursiveTransform(without_null))
}

/// Removes `null` from `schema`'s types and alternatives, and a `null`
/// default.
fn without_null(schema: &mut Schema) {
    let kept = match schema.get_mut("anyOf") {
        Some(Value::Array(alternatives)) => {
            alternatives
                .retain(|alternative| alternative.get("type") != Some(&Value::from("null")));
            match alternatives.as_slice() {
                [Value::Object(only)] => Some(only.clone()),
                _ => None,
            }
        }
        _ => None,
    };
    if let Some(only) = kept {
        schema.remove("anyOf");
        for (key, value) in only {
            schema.insert(key, value);
        }
    }
    let only = match schema.get_mut("type") {
        Some(Value::Array(types)) => {
            types.retain(|kind| kind != "null");
            match types.as_slice() {
                [only] => Some(only.clone()),
                _ => None,
            }
        }
        _ => None,
    };
    if let Some(only) = only {
        schema.insert("type".to_owned(), only);
    }
    if schema.get("default") == Some(&Value::Null) {
        schema.remove("default");
    }
}

/// Returns the JSON Schema of standards.toml, `trew/standards/v3`, as an
/// editor that reads TOML through JSON Schema reads it.
#[must_use]
pub fn standards_schema() -> Value {
    settings()
        .into_generator()
        .into_root_schema_for::<crate::standards::file::File>()
        .to_value()
}

/// Returns the JSON Schema of a standard's index, `trew/index/v5`, which
/// a repository commits and names in `[[adopt]] index`. trew still reads a
/// `trew/index/v4` index, which has no secrets checks, a `trew/index/v3`
/// index, which has no Dependabot checks either, and a `trew/index/v2`
/// index, whose rules name no profile.
#[must_use]
pub fn index_schema() -> Value {
    settings()
        .into_generator()
        .into_root_schema_for::<crate::standards::index::IndexFile<crate::standards::index::IndexedRule>>()
        .to_value()
}

/// Returns the JSON Schema of `secrets.toml`, `trew/secrets/v1`, the record
/// of each secret a repository uses or stores, as an editor that reads TOML
/// through JSON Schema reads it. It marks the keys a full record needs;
/// trew reads a record without them and fails its rule, naming each one.
#[must_use]
pub fn secrets_schema() -> Value {
    settings()
        .into_generator()
        .into_root_schema_for::<crate::secrets::SecretsFile>()
        .to_value()
}

/// Returns the JSON Schema of a results file, `trew/results/v1`: draft
/// 2020-12, where an optional key may also hold `null`, which trew reads
/// as absent.
#[must_use]
pub fn results_schema() -> Value {
    SchemaSettings::draft2020_12()
        .into_generator()
        .into_root_schema_for::<crate::results::ResultsFile>()
        .to_value()
}
