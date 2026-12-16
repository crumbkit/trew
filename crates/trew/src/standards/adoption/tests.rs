use std::path::Path;

use super::{Invalid, read, standard_of};
use crate::Rule;

/// Reads the fixture example-standards.toml as a map of example-standards.
fn fixture() -> Vec<Rule> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/adoption/example-standards.toml");
    #[expect(clippy::disallowed_methods, reason = "the test reads its fixture file")]
    let text = std::fs::read_to_string(&path).unwrap();
    read("example-standards", &text).unwrap().rules
}

#[test]
fn a_real_adoption_map_gives_one_rule_per_binding_with_its_checks_as_text() {
    let rules = fixture();
    let names: Vec<String> = rules.iter().map(Rule::name).collect();
    assert_eq!(
        names,
        ["example-standards/PROC-1", "example-standards/BASE-50"]
    );
    let proc_1 = rules.first().unwrap();
    assert!(
        proc_1.check.ends_with("; $ test -f src/spawn.rs"),
        "{}",
        proc_1.check
    );
}

#[test]
fn a_binding_without_a_note_says_its_owners() {
    let text = "[[binding]]\nrule = \"BASE-1\"\nowners = [\"src/a.rs\", \"src/b.rs\"]\n";
    let rules = read("example-standards", text).unwrap().rules;
    assert_eq!(
        rules.first().unwrap().text,
        "BASE-1 is met in src/a.rs, src/b.rs."
    );
}

#[test]
fn any_standard_named_by_a_version_1_adoption_schema_is_read_and_another_schema_is_not() {
    assert_eq!(
        standard_of("acme-standards/adoption/v1"),
        Some("acme-standards")
    );
    assert_eq!(standard_of("acme-standards/adoption/v2"), None);
    assert_eq!(standard_of("-acme/adoption/v1"), None);
    assert_eq!(standard_of("adoption/v1"), None);
}

#[test]
fn a_rule_id_that_is_not_a_word_is_refused_and_its_twin_is_read() {
    let refused = read("example-standards", "[[binding]]\nrule = \"BASE 1\"\n");
    assert!(matches!(refused, Err(Invalid(_))), "{refused:?}");
    assert!(read("example-standards", "[[binding]]\nrule = \"BASE-1\"\n").is_ok());
}

#[test]
fn a_maps_profiles_are_read_and_a_map_without_them_names_none() {
    let text = "profiles = [\"base\", \"cli\"]\n";
    assert_eq!(
        read("example-standards", text).unwrap().profiles,
        Some(vec!["base".to_owned(), "cli".to_owned()])
    );
    assert_eq!(read("example-standards", "").unwrap().profiles, None);
}

#[test]
fn a_profile_that_is_not_a_word_is_refused_and_its_twin_is_read() {
    let refused = read("example-standards", "profiles = [\"child process\"]\n");
    assert!(matches!(refused, Err(Invalid(_))), "{refused:?}");
    assert!(read("example-standards", "profiles = [\"child-process\"]\n").is_ok());
}

#[test]
fn a_rule_bound_twice_is_one_rule_whose_text_and_check_join_both_bindings_in_map_order() {
    let text = "[[binding]]\nrule = \"SVC-1\"\nowners = [\"src/store.rs\"]\nchecks = [\"$ test -f src/store.rs\"]\nnote = \"src/store.rs owns the store.\"\n\
[[binding]]\nrule = \"BASE-1\"\nchecks = [\"$ true\"]\n\
[[binding]]\nrule = \"SVC-1\"\nowners = [\"src/queue.rs\"]\nchecks = [\"$ test -f src/queue.rs\", \"the queue tests\"]\n";
    let rules = read("example-standards", text).unwrap().rules;
    let names: Vec<String> = rules.iter().map(Rule::name).collect();
    assert_eq!(
        names,
        ["example-standards/SVC-1", "example-standards/BASE-1"]
    );
    let svc_1 = rules.first().unwrap();
    assert_eq!(
        svc_1.text,
        "src/store.rs owns the store. SVC-1 is met in src/queue.rs."
    );
    assert_eq!(
        svc_1.check,
        "$ test -f src/store.rs; $ test -f src/queue.rs; the queue tests"
    );
}

#[test]
fn a_binding_without_checks_adds_nothing_to_the_check_of_a_rule_bound_twice() {
    let text = "[[binding]]\nrule = \"SVC-1\"\nnote = \"One.\"\n[[binding]]\nrule = \"SVC-1\"\nnote = \"Two.\"\nchecks = [\"$ true\"]\n";
    let rules = read("example-standards", text).unwrap().rules;
    let [svc_1] = rules.as_slice() else {
        panic!("{rules:?}");
    };
    assert_eq!(svc_1.text, "One. Two.");
    assert_eq!(svc_1.check, "$ true");
}
