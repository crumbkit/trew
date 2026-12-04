use super::{Index, is_commit, parse};
use crate::standards::concern::Lookup;

/// A valid index of `example-standards` with one rule.
const VALID: &str = "standard = \"example-standards\"\nsource = \"acme/example-standards\"\ncommit = \"1111111111111111111111111111111111111111\"\ngroups_commit = \"2222222222222222222222222222222222222222\"\n\n[rules]\n\"EX-1\" = \"language-version\"\n";

#[test]
fn a_valid_index_is_read_with_its_rules_and_looks_up_each_one() {
    let index: Index = parse(VALID).unwrap();
    assert_eq!(index.standard, "example-standards");
    assert_eq!(index.source, "acme/example-standards");
    assert_eq!(
        index.lookup("EX-1"),
        Lookup::Group("language-version".to_owned())
    );
    assert_eq!(
        index.lookup("EX-2"),
        Lookup::Missing {
            commit: "1111111111111111111111111111111111111111".to_owned()
        }
    );
}

#[test]
fn an_unknown_key_is_refused_and_its_twin_without_it_is_read() {
    let unknown = VALID.replace("[rules]", "colour = \"red\"\n[rules]");
    assert!(parse(&unknown).unwrap_err().contains("colour"));
    assert!(parse(VALID).is_ok());
}

#[test]
fn a_missing_source_is_refused_and_its_twin_with_one_is_read() {
    let missing = VALID.replace("source = \"acme/example-standards\"\n", "");
    assert!(parse(&missing).unwrap_err().contains("source"));
    assert!(parse(VALID).is_ok());
}

#[test]
fn a_short_or_uppercase_commit_is_refused_and_its_twin_of_40_lowercase_digits_is_read() {
    let short = VALID.replace("1111111111111111111111111111111111111111", "1111");
    assert!(parse(&short).unwrap_err().contains("`commit`"));
    let upper = VALID.replace(
        "2222222222222222222222222222222222222222",
        "ABCDEF2222222222222222222222222222222222",
    );
    assert!(parse(&upper).unwrap_err().contains("`groups_commit`"));
    assert!(is_commit("2222222222222222222222222222222222222222"));
    assert!(parse(VALID).is_ok());
}

#[test]
fn a_rule_or_group_id_that_is_not_a_word_is_refused_and_its_word_twin_is_read() {
    for bad in [
        VALID.replace("\"EX-1\"", "\"EX 1\""),
        VALID.replace("\"language-version\"", "\"language version\""),
        VALID.replace("\"example-standards\"\nsource", "\"-example\"\nsource"),
    ] {
        assert!(parse(&bad).is_err(), "{bad}");
    }
    assert!(parse(VALID).is_ok());
}

#[test]
fn text_that_is_not_toml_is_refused() {
    assert!(
        parse("standard = \"x\n")
            .unwrap_err()
            .starts_with("it is not an index")
    );
}
