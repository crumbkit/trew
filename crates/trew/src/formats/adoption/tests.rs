use std::path::Path;

use super::Adoption;
use crate::{AdoptedFile, Format, Rule};

/// Reads the fixture `name` with `format`.
fn read(format: Adoption, name: &str) -> Vec<Rule> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/adoption")
        .join(name);
    #[expect(clippy::disallowed_methods, reason = "the test reads its fixture file")]
    let text = std::fs::read_to_string(&path).unwrap();
    format
        .read(&AdoptedFile::new(Path::new(name), &text))
        .unwrap()
}

/// Returns the kinds of `rule`'s checks and each command.
fn checks(rule: &Rule) -> Vec<(String, Option<String>)> {
    rule.checks
        .iter()
        .map(|check| {
            (
                check.kind.clone(),
                check
                    .params
                    .get("command")
                    .and_then(toml::Value::as_str)
                    .map(str::to_owned),
            )
        })
        .collect()
}

#[test]
fn a_real_rust_standards_map_gives_one_rule_per_binding_with_commands_and_a_review() {
    let rules = read(Adoption::rust(), "rust-standards.toml");
    let names: Vec<String> = rules.iter().map(Rule::name).collect();
    assert_eq!(names, ["rust-standards/PROC-1", "rust-standards/BASE-50"]);
    let proc_1 = rules.first().unwrap();
    assert_eq!(
        checks(proc_1),
        [
            (
                "command".to_owned(),
                Some("test -f src/spawn.rs".to_owned())
            ),
            ("review".to_owned(), None),
        ]
    );
    let items = proc_1.checks.get(1).unwrap().params.get("items").unwrap();
    assert_eq!(items.as_array().unwrap().len(), 4);
    assert!(proc_1.text.starts_with("spawn has three operations"));
    let base_50 = rules.get(1).unwrap();
    assert_eq!(checks(base_50), [("review".to_owned(), None)]);
}

#[test]
fn a_real_typescript_standards_map_gives_its_rules_in_their_own_group() {
    let rules = read(Adoption::typescript(), "typescript-standards.toml");
    let names: Vec<String> = rules.iter().map(Rule::name).collect();
    assert_eq!(
        names,
        ["typescript-standards/BASE-7", "typescript-standards/EMB-5"]
    );
    assert_eq!(
        checks(rules.get(1).unwrap()),
        [
            (
                "command".to_owned(),
                Some("test -f dist/compliance.html".to_owned())
            ),
            ("review".to_owned(), None),
        ]
    );
}

#[test]
fn a_binding_with_no_checks_or_note_is_reviewed_and_names_its_owners() {
    let text = "schema = \"rust-standards/adoption/v1\"\n[[binding]]\nrule = \"BASE-3\"\nowners = [\"src/a.rs\"]\n";
    let rules = Adoption::rust()
        .read(&AdoptedFile::new(Path::new("x.toml"), text))
        .unwrap();
    let rule = rules.first().unwrap();
    assert_eq!(rule.text, "BASE-3 is met in src/a.rs.");
    assert_eq!(checks(rule), [("review".to_owned(), None)]);
}

#[test]
fn a_map_that_is_not_toml_is_refused_and_its_twin_that_is_is_read() {
    let error = Adoption::rust()
        .read(&AdoptedFile::new(Path::new("x.toml"), "binding = ["))
        .unwrap_err();
    assert_eq!(error.code.as_str(), "trew::standards::adopted_invalid");
    assert!(
        Adoption::rust()
            .read(&AdoptedFile::new(Path::new("x.toml"), "binding = []"))
            .unwrap()
            .is_empty()
    );
}
