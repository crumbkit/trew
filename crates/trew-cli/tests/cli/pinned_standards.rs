//! The `standards` list of the report `trew report --out` writes: the
//! source, version and commit of each standard the repository adopts, from
//! its adoption map or, when the map has no `standards`, from its index.
//! Every report here also meets the report's JSON Schema.

use serde_json::{Value, json};

use crate::support::{
    HEAD, assert_exit, assert_valid_report, fixture_repository, json_file, repository, rule, trew,
};

/// The commit the example index was written from.
const INDEX_COMMIT: &str = "1111111111111111111111111111111111111111";

/// A commit that an example map names, which is not the index's.
const MAP_COMMIT: &str = "3333333333333333333333333333333333333333";

/// Returns an index of example-standards whose `source` is `source`.
fn index(source: &str) -> String {
    format!(
        "schema = \"trew/index/v3\"\nstandard = \"example-standards\"\nsource = \"{source}\"\ncommit = \"{INDEX_COMMIT}\"\ngroups_commit = \"2222222222222222222222222222222222222222\"\n\n[groups]\n\"testing\" = \"Tests\"\n\n[rules]\n\"EX-1\" = {{ group = \"testing\", profile = \"base\" }}\n\"EX-2\" = {{ group = \"testing\", profile = \"base\" }}\n"
    )
}

/// Returns a map of example-standards that binds `rule` and holds the line
/// `pin` before its binding.
fn map(pin: &str, rule: &str) -> String {
    format!(
        "schema = \"example-standards/adoption/v1\"\n{pin}\n\n[[binding]]\nrule = \"{rule}\"\nowners = [\"Makefile\"]\n"
    )
}

/// Returns the line of a map that pins `version` and `commit`.
fn pin(version: &str, commit: &str) -> String {
    format!("standards = {{ version = \"{version}\", commit = \"{commit}\" }}")
}

/// Writes a repository of `files` and returns the `standards` of its
/// report, which meets the report's schema.
fn standards_of(files: &[(&str, &str)]) -> Value {
    let dir = repository(files);
    assert_exit(&trew(dir.path(), &["report", "--out", "report.json"]), 0);
    let report = json_file(&dir.path().join("report.json"));
    assert_valid_report(&report);
    report["standards"].clone()
}

/// Returns the `standards` of the report of a repository that adopts one
/// map per item of `pins`, each with that line, all with one index.
fn standards_with(pins: &[&str]) -> Value {
    let mut toml = HEAD.to_owned();
    let mut maps = Vec::new();
    for (number, pin) in (1..).zip(pins) {
        let name = format!("map-{number}.toml");
        toml.push_str(&format!(
            "[[adopt]]\nfile = \"{name}\"\nindex = \"example-index.toml\"\n"
        ));
        maps.push((name, map(pin, &format!("EX-{number}"))));
    }
    let index = index("acme/example-standards");
    let mut files = vec![
        ("standards.toml", toml.as_str()),
        ("example-index.toml", index.as_str()),
    ];
    files.extend(
        maps.iter()
            .map(|(name, text)| (name.as_str(), text.as_str())),
    );
    standards_of(&files)
}

/// Returns the entry of example-standards with `version` and `commit`.
fn entry(version: Option<&str>, commit: Option<&str>) -> Value {
    json!({
        "standard": "example-standards",
        "source": "acme/example-standards",
        "version": version,
        "commit": commit,
    })
}

#[test]
fn a_map_gives_the_report_its_named_version_and_its_commit_and_not_the_indexs() {
    assert_eq!(
        standards_with(&[&pin("0.1.0", MAP_COMMIT)]),
        json!([entry(Some("0.1.0"), Some(MAP_COMMIT))])
    );
}

#[test]
fn the_version_draft_and_a_short_commit_are_written_as_the_map_holds_them() {
    assert_eq!(
        standards_with(&[&pin("draft", MAP_COMMIT)]),
        json!([entry(Some("draft"), Some(MAP_COMMIT))])
    );
    assert_eq!(
        standards_with(&[&pin("0.1.0", "9068676")]),
        json!([entry(Some("0.1.0"), Some("9068676"))])
    );
}

#[test]
fn a_map_without_standards_gives_the_indexs_commit_and_no_version() {
    assert_eq!(
        standards_with(&[""]),
        json!([entry(None, Some(INDEX_COMMIT))])
    );
}

#[test]
fn a_map_whose_commit_cannot_be_read_gives_no_commit_and_not_the_indexs() {
    assert_eq!(
        standards_with(&[&pin("0.1.0", "main")]),
        json!([entry(Some("0.1.0"), None)])
    );
}

#[test]
fn two_maps_of_one_standard_give_one_entry_when_their_pins_are_equal_and_else_one_each() {
    let same = pin("0.1.0", MAP_COMMIT);
    assert_eq!(
        standards_with(&[&same, &same]),
        json!([entry(Some("0.1.0"), Some(MAP_COMMIT))])
    );
    assert_eq!(
        standards_with(&[&same, &pin("0.2.0", "9068676")]),
        json!([
            entry(Some("0.1.0"), Some(MAP_COMMIT)),
            entry(Some("0.2.0"), Some("9068676"))
        ])
    );
}

#[test]
fn a_map_with_no_index_takes_the_index_that_another_map_of_its_standard_names() {
    let toml = format!(
        "{HEAD}[[adopt]]\nfile = \"map-1.toml\"\n[[adopt]]\nfile = \"map-2.toml\"\nindex = \"example-index.toml\"\n"
    );
    assert_eq!(
        standards_of(&[
            ("standards.toml", &toml),
            ("map-1.toml", &map("", "EX-1")),
            ("map-2.toml", &map("", "EX-2")),
            ("example-index.toml", &index("acme/example-standards")),
        ]),
        json!([entry(None, Some(INDEX_COMMIT))])
    );
}

#[test]
fn a_standard_with_no_index_has_no_source_and_no_commit_but_what_its_map_names() {
    let toml = format!("{HEAD}[[adopt]]\nfile = \"map.toml\"\n");
    for (line, version, commit) in [
        (pin("0.1.0", MAP_COMMIT), Some("0.1.0"), Some(MAP_COMMIT)),
        (String::new(), None, None),
    ] {
        assert_eq!(
            standards_of(&[("standards.toml", &toml), ("map.toml", &map(&line, "EX-1"))]),
            json!([{
                "standard": "example-standards",
                "source": null,
                "version": version,
                "commit": commit,
            }])
        );
    }
}

#[test]
fn an_index_whose_source_is_not_an_owner_and_a_name_gives_no_source() {
    let toml = format!("{HEAD}[[adopt]]\nfile = \"map.toml\"\nindex = \"example-index.toml\"\n");
    let written = standards_of(&[
        ("standards.toml", &toml),
        ("map.toml", &map("", "EX-1")),
        ("example-index.toml", &index("a folder of standards")),
    ]);
    assert_eq!(written[0]["source"], Value::Null);
    assert_eq!(written[0]["commit"], INDEX_COMMIT);
}

#[test]
fn a_repository_that_adopts_no_standard_writes_an_empty_list() {
    let toml = format!("{HEAD}{}", rule("readme"));
    assert_eq!(standards_of(&[("standards.toml", &toml)]), json!([]));
}

#[test]
fn a_report_without_standards_as_trew_0_8_0_wrote_it_still_meets_the_schema() {
    let dir = fixture_repository();
    assert_exit(&trew(dir.path(), &["report", "--out", "report.json"]), 0);
    let mut report = json_file(&dir.path().join("report.json"));
    let removed = report.as_object_mut().unwrap().remove("standards");
    assert!(removed.is_some(), "{report:#}");
    assert_valid_report(&report);
}
