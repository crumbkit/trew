//! A standard trew does not ship, read from the rule-to-group index the
//! repository commits and names in `[[adopt]] index`. The made-up
//! `example-standards` binds EX-1 and EX-2, which its two-rule index puts
//! in `language-version` and `testing`. Each refusal has a twin whose
//! corrected input validates, and each warning a twin that does not warn.

use serde_json::Value;

use crate::support::{HEAD, assert_exit, json_file, json_of, repository, results, trew};

/// The commit the example index was written from.
const COMMIT: &str = "1111111111111111111111111111111111111111";

/// The commit of crumbkit/standards whose bin/rule-groups wrote it.
const GROUPS_COMMIT: &str = "2222222222222222222222222222222222222222";

/// Where the example repository commits the index.
const INDEX_PATH: &str = "standards/example-standards.toml";

/// Returns an index of `standard` whose `[rules]` are `rules`, each a rule
/// id and its concern group.
fn index_of(standard: &str, rules: &[(&str, &str)]) -> String {
    let mut text = format!(
        "standard = \"{standard}\"\nsource = \"acme/{standard}\"\ncommit = \"{COMMIT}\"\ngroups_commit = \"{GROUPS_COMMIT}\"\n\n[rules]\n"
    );
    for (id, group) in rules {
        text.push_str(&format!("\"{id}\" = \"{group}\"\n"));
    }
    text
}

/// The example index: EX-1 in `language-version`, EX-2 in `testing`.
fn index() -> String {
    index_of(
        "example-standards",
        &[("EX-1", "language-version"), ("EX-2", "testing")],
    )
}

/// Returns an adoption map whose schema is `schema`, binding each of
/// `rules`.
fn map_of(schema: &str, rules: &[&str]) -> String {
    let mut text = format!("schema = \"{schema}\"\n");
    for rule in rules {
        text.push_str(&format!(
            "[[binding]]\nrule = \"{rule}\"\nowners = [\"Makefile\"]\n"
        ));
    }
    text
}

/// The example map, binding EX-1 and EX-2.
fn map() -> String {
    map_of("example-standards/adoption/v1", &["EX-1", "EX-2"])
}

/// Returns a standards.toml that adopts example-standards.toml with
/// `adopt`, the rest of its `[[adopt]]` entry, and declares the
/// `language-version` group that results.json supplies a rule of.
fn standards_with(adopt: &str) -> String {
    format!(
        "{HEAD}[[adopt]]\nfile = \"example-standards.toml\"\n{adopt}\n[[group]]\nname = \"language-version\"\n"
    )
}

/// The example standards.toml, naming the index.
fn standards() -> String {
    standards_with(&format!("index = \"{INDEX_PATH}\""))
}

/// Writes a repository of the example standards.toml, map and index,
/// with each of `changed` replacing or adding a file.
fn example(changed: &[(&str, &str)]) -> tempfile::TempDir {
    let (standards, map, index) = (standards(), map(), index());
    let mut files: Vec<(&str, &str)> = vec![
        ("standards.toml", &standards),
        ("example-standards.toml", &map),
        (INDEX_PATH, &index),
    ];
    for (path, text) in changed {
        files.retain(|(kept, _)| kept != path);
        files.push((path, text));
    }
    repository(&files)
}

/// Checks that `trew validate`, `trew list` and `trew report` in `dir`
/// each exit with 1 and name `code`, and returns validate's standard error.
fn refused(dir: &std::path::Path, code: &str) -> String {
    let mut first = None;
    for command in ["validate", "list", "report"] {
        let output = trew(dir, &[command]);
        assert_exit(&output, 1);
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(stderr.contains(code), "{command}: {stderr}");
        first.get_or_insert(stderr);
    }
    first.unwrap_or_default()
}

/// Checks that `trew validate` in `dir` exits with 0 and returns its
/// `--json` data.
fn validated(dir: &std::path::Path) -> Value {
    let output = trew(dir, &["validate", "--json"]);
    assert_exit(&output, 0);
    json_of(&output)["data"].clone()
}

/// Returns the codes of the warnings `trew validate` gives in `dir`.
fn warning_codes(dir: &std::path::Path) -> Vec<String> {
    validated(dir)["group_warnings"]
        .as_array()
        .unwrap()
        .iter()
        .map(|warning| warning["code"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn a_standard_trew_does_not_ship_is_read_from_its_committed_index_end_to_end() {
    let results = results(
        "{\"id\": \"example-standards/EX-1\", \"result\": \"pass\"}, {\"id\": \"example-standards/EX-2\", \"result\": \"pass\"}, {\"id\": \"language-version/go-version\", \"text\": \"go.mod pins an exact Go release.\", \"result\": \"pass\"}",
    );
    let dir = example(&[("results.json", &results)]);
    let data = validated(dir.path());
    assert_eq!(data["group_warnings"], serde_json::json!([]));
    assert_eq!(
        data["groups"],
        serde_json::json!(["example-standards", "testing", "language-version", "local"])
    );
    let output = trew(
        dir.path(),
        &[
            "report",
            "--results",
            "results.json",
            "--out",
            "report.json",
        ],
    );
    assert_exit(&output, 0);
    let report = json_file(&dir.path().join("report.json"));
    let groups: Vec<&str> = report["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|group| group["id"].as_str().unwrap())
        .collect();
    for id in [
        "/rules/groups/example-standards",
        "/rules/groups/language-version",
        "/rules/groups/testing",
    ] {
        assert!(groups.contains(&id), "{id} is missing from {groups:?}");
    }
    let rule_groups = |id: &str| -> Value {
        report["rules"]
            .as_array()
            .unwrap()
            .iter()
            .find(|rule| rule["id"] == id)
            .unwrap_or_else(|| panic!("no rule {id}"))["groups"]
            .clone()
    };
    assert_eq!(
        rule_groups("/rules/example-standards/EX-1"),
        serde_json::json!([
            "/rules/groups/example-standards",
            "/rules/groups/language-version"
        ])
    );
    assert_eq!(
        rule_groups("/rules/example-standards/EX-2"),
        serde_json::json!(["/rules/groups/example-standards", "/rules/groups/testing"])
    );
    assert_eq!(
        rule_groups("/rules/language-version/go-version"),
        serde_json::json!(["/rules/groups/language-version"])
    );
    let language_version = report["groups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|group| group["id"] == "/rules/groups/language-version")
        .unwrap();
    assert_eq!(language_version["title"], "Language version");
    assert_eq!(language_version["counts"]["within"], 2);
}

#[test]
fn a_missing_index_is_refused_as_index_missing_and_its_twin_that_exists_validates() {
    let dir = example(&[(
        "standards.toml",
        &standards_with("index = \"standards/none.toml\""),
    )]);
    let stderr = refused(dir.path(), "trew::standards::index_missing");
    assert!(stderr.contains("standards/none.toml"), "{stderr}");
    validated(example(&[]).path());
}

#[test]
fn an_index_outside_the_repository_is_refused_as_adopted_outside_and_its_twin_inside_validates() {
    for path in ["../example-standards.toml", "/etc/hosts"] {
        let dir = example(&[(
            "standards.toml",
            &standards_with(&format!("index = \"{path}\"")),
        )]);
        refused(dir.path(), "trew::standards::adopted_outside");
    }
    validated(example(&[]).path());
}

#[test]
fn an_index_that_cannot_be_read_is_refused_as_unreadable_and_its_twin_that_can_validates() {
    let dir = example(&[("standards.toml", &standards_with("index = \"standards\""))]);
    refused(dir.path(), "trew::standards::unreadable");
    validated(example(&[]).path());
}

#[test]
fn a_malformed_index_is_refused_as_index_invalid_and_its_twin_validates() {
    let valid = index();
    let cases = [
        "standard = \"example-standards\n".to_owned(),
        valid.replace("[rules]\n", "colour = \"red\"\n\n[rules]\n"),
        valid.replace(COMMIT, "1111"),
        valid.replace(GROUPS_COMMIT, &"G".repeat(40)),
        valid.replace("\"EX-2\"", "\"EX 2\""),
        valid.replace("= \"testing\"", "= \"not a group\""),
        valid.replace("source = \"acme/example-standards\"\n", ""),
    ];
    for case in &cases {
        let dir = example(&[(INDEX_PATH, case)]);
        refused(dir.path(), "trew::standards::index_invalid");
    }
    validated(example(&[(INDEX_PATH, &valid)]).path());
}

#[test]
fn a_standard_neither_built_in_nor_given_an_index_is_refused_as_unknown_format_naming_index() {
    let dir = example(&[("standards.toml", &standards_with(""))]);
    let stderr = refused(dir.path(), "trew::standards::unknown_format");
    assert!(stderr.contains("`index`"), "{stderr}");
    let malformed = example(&[(
        "example-standards.toml",
        &map_of("example-standards/adoption/v2", &["EX-1"]),
    )]);
    refused(malformed.path(), "trew::standards::unknown_format");
    validated(example(&[]).path());
}

#[test]
fn an_index_of_another_standard_is_refused_as_index_mismatch_and_its_matching_twin_validates() {
    let other = index_of("other-standards", &[("EX-1", "language-version")]);
    let dir = example(&[(INDEX_PATH, &other)]);
    refused(dir.path(), "trew::standards::index_mismatch");
    validated(example(&[]).path());
}

#[test]
fn an_index_on_a_built_in_standard_is_refused_as_index_built_in_and_its_twin_without_it_validates()
{
    let rust_map = map_of("rust-standards/adoption/v1", &["BASE-58"]);
    let dir = example(&[("example-standards.toml", &rust_map)]);
    refused(dir.path(), "trew::standards::index_built_in");
    let twin = example(&[
        ("example-standards.toml", &rust_map),
        ("standards.toml", &standards_with("")),
    ]);
    validated(twin.path());
}

#[test]
fn an_index_whose_standard_is_built_in_is_refused_as_index_built_in_and_its_twin_validates() {
    let built_in = index_of("rust-standards", &[("EX-1", "language-version")]);
    let dir = example(&[(INDEX_PATH, &built_in)]);
    refused(dir.path(), "trew::standards::index_built_in");
    validated(example(&[]).path());
}

#[test]
fn a_standard_named_local_groups_or_a_concern_group_is_refused_and_its_twin_validates() {
    for name in ["local", "groups", "testing"] {
        let map = map_of(&format!("{name}/adoption/v1"), &["EX-1"]);
        let index = index_of(name, &[("EX-1", "language-version")]);
        let dir = example(&[("example-standards.toml", &map), (INDEX_PATH, &index)]);
        refused(dir.path(), "trew::standards::adopted_invalid");
    }
    validated(example(&[]).path());
}

#[test]
fn a_bound_rule_the_index_lacks_warns_naming_the_index_and_commit_and_its_twin_does_not() {
    let map = map_of("example-standards/adoption/v1", &["EX-1", "EX-2", "EX-3"]);
    let dir = example(&[("example-standards.toml", &map)]);
    let data = validated(dir.path());
    let warning = &data["group_warnings"][0];
    assert_eq!(warning["code"], "trew::standards::not_indexed");
    let message = warning["message"].as_str().unwrap();
    for part in ["example-standards/EX-3", INDEX_PATH, COMMIT] {
        assert!(message.contains(part), "{part} is missing from {message}");
    }
    assert_eq!(data["group_warnings"].as_array().unwrap().len(), 1);
    let output = trew(dir.path(), &["report"]);
    assert_exit(&output, 0);
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("example-standards/EX-3"),
        "{output:?}"
    );
    assert_eq!(warning_codes(example(&[]).path()), Vec::<String>::new());
}

#[test]
fn an_index_naming_an_unknown_concern_group_warns_and_reports_the_rule_under_its_standard_only() {
    let unknown = index_of(
        "example-standards",
        &[("EX-1", "language-version"), ("EX-2", "flying")],
    );
    let dir = example(&[(INDEX_PATH, &unknown)]);
    let data = validated(dir.path());
    assert_eq!(
        data["group_warnings"][0]["code"],
        "trew::standards::unknown_concern"
    );
    assert!(
        data["group_warnings"][0]["message"]
            .as_str()
            .unwrap()
            .contains("flying"),
        "{data}"
    );
    assert_eq!(
        data["groups"],
        serde_json::json!(["example-standards", "language-version", "local"])
    );
    assert_eq!(warning_codes(example(&[]).path()), Vec::<String>::new());
}

#[test]
fn two_maps_of_one_standard_naming_different_indexes_are_refused_and_their_twin_sharing_one_validates()
 {
    let second_map = map_of("example-standards/adoption/v1", &["EX-3"]);
    let other_commit = index_of(
        "example-standards",
        &[("EX-1", "language-version"), ("EX-3", "testing")],
    )
    .replace(COMMIT, "3333333333333333333333333333333333333333");
    let standards_two = |second_index: &str| {
        format!(
            "{}[[adopt]]\nfile = \"second.toml\"\nindex = \"{second_index}\"\n",
            standards()
        )
    };
    let dir = example(&[
        ("standards.toml", &standards_two("standards/second.toml")),
        ("second.toml", &second_map),
        ("standards/second.toml", &other_commit),
    ]);
    let stderr = refused(dir.path(), "trew::standards::index_mismatch");
    assert!(stderr.contains("standards/second.toml"), "{stderr}");
    assert!(stderr.contains(INDEX_PATH), "{stderr}");
    let shared = index_of(
        "example-standards",
        &[
            ("EX-1", "language-version"),
            ("EX-2", "testing"),
            ("EX-3", "testing"),
        ],
    );
    let twin = example(&[
        ("standards.toml", &standards_two(INDEX_PATH)),
        ("second.toml", &second_map),
        (INDEX_PATH, &shared),
    ]);
    assert_eq!(warning_codes(twin.path()), Vec::<String>::new());
}

#[test]
fn the_unknown_concern_warning_says_to_fix_the_index_as_well_as_to_update_trew() {
    let unknown = index_of(
        "example-standards",
        &[("EX-1", "language-version"), ("EX-2", "flying")],
    );
    let dir = example(&[(INDEX_PATH, &unknown)]);
    let message = validated(dir.path())["group_warnings"][0]["message"]
        .as_str()
        .unwrap()
        .to_owned();
    assert!(message.contains("fix the index"), "{message}");
    assert!(message.contains("scripts/write-index"), "{message}");
}
