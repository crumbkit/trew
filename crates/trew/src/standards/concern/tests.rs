use super::{Lookup, groups_commit, indexes, lookup, shared_group, shared_groups};
use crate::rule::is_word;

/// Returns true when `text` is a commit as 40 lowercase hex digits.
fn is_commit(text: &str) -> bool {
    text.len() == 40
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

#[test]
fn the_shared_list_is_read_with_its_titles_and_names_its_commit() {
    assert!(shared_groups().len() >= 2, "{:?}", shared_groups());
    assert_eq!(
        shared_group("language-version").map(|group| group.title.as_str()),
        Some("Language version")
    );
    assert_eq!(shared_group("scan"), None);
    assert!(is_commit(&groups_commit()), "{:?}", groups_commit());
}

#[test]
fn each_standard_trew_reads_has_an_index_that_names_its_source_commit() {
    let standards: Vec<&str> = indexes()
        .iter()
        .map(|index| index.standard.as_str())
        .collect();
    assert_eq!(
        standards,
        ["rust-standards", "typescript-standards", "swift-standards"]
    );
    for index in indexes() {
        assert!(is_commit(&index.commit), "{index:?}");
        assert_eq!(index.groups_commit, groups_commit(), "{}", index.standard);
        assert!(!index.rules.is_empty(), "{}", index.standard);
    }
}

#[test]
fn every_group_an_index_names_is_in_the_shared_list_and_every_id_is_a_word() {
    for index in indexes() {
        for (id, group) in &index.rules {
            assert!(is_word(id), "{}: {id:?}", index.standard);
            assert!(
                shared_group(group).is_some(),
                "{}/{id} names {group}, which the shared list lacks",
                index.standard
            );
        }
    }
}

#[test]
fn a_rule_in_the_index_has_its_group_and_its_twin_missing_from_the_index_names_the_commit() {
    assert_eq!(
        lookup("rust-standards", "BASE-58"),
        Lookup::Group("language-version".to_owned())
    );
    let commit = indexes()
        .iter()
        .find(|index| index.standard == "rust-standards")
        .map(|index| index.commit.clone())
        .unwrap();
    assert_eq!(
        lookup("rust-standards", "BASE-9999"),
        Lookup::Missing { commit }
    );
}

#[test]
fn a_standard_without_an_index_has_no_lookup_and_its_indexed_twin_has_one() {
    assert_eq!(lookup("go-standards", "BASE-1"), Lookup::NoIndex);
    assert!(matches!(
        lookup("swift-standards", "BASE-44"),
        Lookup::Group(_)
    ));
}
