use std::path::Path;

use super::{Unread, read};
use crate::Rule;

/// Reads the fixture `name`, whose schema is `schema`.
fn fixture(schema: &str, name: &str) -> Vec<Rule> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/adoption")
        .join(name);
    #[expect(clippy::disallowed_methods, reason = "the test reads its fixture file")]
    let text = std::fs::read_to_string(&path).unwrap();
    read(schema, &text).unwrap()
}

#[test]
fn a_real_rust_standards_map_gives_one_rule_per_binding_with_its_checks_as_text() {
    let rules = fixture("rust-standards/adoption/v1", "rust-standards.toml");
    let names: Vec<String> = rules.iter().map(Rule::name).collect();
    assert_eq!(names, ["rust-standards/PROC-1", "rust-standards/BASE-50"]);
    let proc_1 = rules.first().unwrap();
    assert!(
        proc_1.check.ends_with("; $ test -f src/spawn.rs"),
        "{}",
        proc_1.check
    );
}

#[test]
fn a_real_typescript_standards_map_gives_rules_in_its_own_group() {
    let rules = fixture(
        "typescript-standards/adoption/v1",
        "typescript-standards.toml",
    );
    assert!(!rules.is_empty());
    assert!(
        rules
            .iter()
            .all(|rule| rule.group == "typescript-standards")
    );
}

#[test]
fn a_binding_without_a_note_says_its_owners() {
    let text = "[[binding]]\nrule = \"BASE-1\"\nowners = [\"src/a.rs\", \"src/b.rs\"]\n";
    let rules = read("rust-standards/adoption/v1", text).unwrap();
    assert_eq!(
        rules.first().unwrap().text,
        "BASE-1 is met in src/a.rs, src/b.rs."
    );
}

#[test]
fn an_unknown_schema_is_refused_and_its_known_twin_is_read() {
    let text = "[[binding]]\nrule = \"BASE-1\"\n";
    assert_eq!(
        read("go-standards/adoption/v1", text),
        Err(Unread::UnknownSchema("go-standards/adoption/v1".to_owned()))
    );
    assert!(read("rust-standards/adoption/v1", text).is_ok());
}

#[test]
fn a_rule_id_that_is_not_a_word_is_refused_and_its_twin_is_read() {
    let refused = read(
        "rust-standards/adoption/v1",
        "[[binding]]\nrule = \"BASE 1\"\n",
    );
    assert!(matches!(refused, Err(Unread::Invalid(_))), "{refused:?}");
    assert!(
        read(
            "rust-standards/adoption/v1",
            "[[binding]]\nrule = \"BASE-1\"\n"
        )
        .is_ok()
    );
}

#[test]
fn a_swift_standards_map_is_read_into_its_own_group_and_an_unknown_schema_is_still_refused() {
    let text = "[[binding]]\nrule = \"BASE-44\"\n";
    let rules = read("swift-standards/adoption/v1", text).unwrap();
    let names: Vec<String> = rules.iter().map(Rule::name).collect();
    assert_eq!(names, ["swift-standards/BASE-44"]);
    assert_eq!(
        read("kotlin-standards/adoption/v1", text),
        Err(Unread::UnknownSchema(
            "kotlin-standards/adoption/v1".to_owned()
        ))
    );
}
