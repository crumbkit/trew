use super::{Registry, Sort};
use crate::checks::{CommandCheck, ReviewCheck};
use crate::formats::Adoption;

#[test]
fn the_builtin_registry_holds_no_duplicate() {
    let registry = Registry::builtin();
    assert!(registry.duplicates().is_empty());
    assert_eq!(registry.check_names(), ["command", "review"]);
    assert_eq!(registry.writer_names(), ["rules/report/v3", "trew/rows/v1"]);
    assert!(registry.find_format("rust-standards/adoption/v1").is_some());
    assert!(registry.find_source("command").is_some());
}

#[test]
fn a_second_extension_with_a_taken_name_is_listed_and_not_added() {
    let registry = Registry::builtin()
        .check(CommandCheck)
        .format(Adoption::rust());
    let duplicates: Vec<(Sort, &str)> = registry
        .duplicates()
        .iter()
        .map(|duplicate| (duplicate.sort, duplicate.name.as_str()))
        .collect();
    assert_eq!(
        duplicates,
        [
            (Sort::Check, "command"),
            (Sort::Format, "rust-standards/adoption/v1")
        ]
    );
    assert_eq!(registry.check_names(), ["command", "review"]);
}

#[test]
fn an_empty_registry_takes_each_extension_once() {
    let registry = Registry::empty().check(ReviewCheck).check(CommandCheck);
    assert!(registry.duplicates().is_empty());
    assert_eq!(registry.check_names(), ["review", "command"]);
}

#[test]
fn each_sort_has_a_duplicate_code_in_its_own_area() {
    assert_eq!(
        Sort::Check.duplicate_code().as_str(),
        "trew::checks::duplicate_kind"
    );
    assert_eq!(
        Sort::Format.duplicate_code().as_str(),
        "trew::standards::duplicate_format"
    );
    assert_eq!(
        Sort::Source.duplicate_code().as_str(),
        "trew::imports::duplicate_kind"
    );
    assert_eq!(
        Sort::Writer.duplicate_code().as_str(),
        "trew::reports::duplicate_writer"
    );
}
