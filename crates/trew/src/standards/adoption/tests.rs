use std::path::Path;

use super::{Invalid, MapPin, read, standard_of};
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

/// Returns the pin of a map whose text before its bindings is `head`.
fn pin(head: &str) -> Option<MapPin> {
    read("example-standards", head).unwrap().pin
}

/// Returns a pin of `version` and `commit`.
fn map_pin(version: Option<&str>, commit: Option<&str>) -> Option<MapPin> {
    Some(MapPin {
        version: version.map(str::to_owned),
        commit: commit.map(str::to_owned),
    })
}

#[test]
fn a_maps_standards_key_gives_its_version_and_commit_and_a_map_without_the_key_gives_no_pin() {
    let commit = "7c9a7577fed4fe5ba0682960c0380af0a75dace4";
    for version in ["0.1.0", "draft", "1.0.0-rc.1+build.7"] {
        assert_eq!(
            pin(&format!(
                "standards = {{ version = \"{version}\", commit = \"{commit}\" }}\n"
            )),
            map_pin(Some(version), Some(commit)),
        );
    }
    assert_eq!(
        pin("standards = { version = \"0.1.0\", commit = \"9068676\" }\n"),
        map_pin(Some("0.1.0"), Some("9068676"))
    );
    assert_eq!(pin("profiles = [\"base\"]\n"), None);
}

#[test]
fn a_part_of_the_standards_key_that_is_no_version_or_commit_is_left_out_and_the_rest_is_kept() {
    for (value, expected) in [
        (
            "{ version = \"0.1.0\", commit = \"main\" }",
            map_pin(Some("0.1.0"), None),
        ),
        (
            "{ version = \"0.1.0\", commit = \"906867\" }",
            map_pin(Some("0.1.0"), None),
        ),
        ("{ version = \"0.1.0\" }", map_pin(Some("0.1.0"), None)),
        (
            "{ version = \"\", commit = \"9068676\" }",
            map_pin(None, Some("9068676")),
        ),
        (
            "{ version = \"the newest\", commit = \"9068676\" }",
            map_pin(None, Some("9068676")),
        ),
        (
            "{ version = 1, commit = \"9068676\" }",
            map_pin(None, Some("9068676")),
        ),
        ("\"0.1.0\"", map_pin(None, None)),
    ] {
        assert_eq!(pin(&format!("standards = {value}\n")), expected, "{value}");
    }
}
