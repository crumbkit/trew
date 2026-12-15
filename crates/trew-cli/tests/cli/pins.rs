//! Version pins, which a standard's index or a repository's `[[group]]`
//! declares and `trew report` judges itself. The made-up
//! `example-standards` binds EX-1, which its index puts in
//! `language-version` with a pin in `example.toml`, and EX-2 in `testing`.
//! Each failing pin has a passing twin, and each refusal an admitted twin.

use std::path::Path;

use serde_json::Value;

use crate::support::{HEAD, assert_exit, json_file, json_of, repository, results, trew};

/// The commit the example index was written from.
const COMMIT: &str = "1111111111111111111111111111111111111111";

/// The commit of the shared groups list the index took its titles from.
const GROUPS_COMMIT: &str = "2222222222222222222222222222222222222222";

/// The example's pin: EX-1 holds when example.toml's `tool.channel` is a
/// release x.y.z.
const KEY_PIN: &str = "[[pin]]\nrule = \"EX-1\"\nfile = \"example.toml\"\nkey = \"tool.channel\"\nrelease = \"x.y.z\"\n";

/// Returns a `trew/index/v3` index of `example-standards` with `pins`
/// after its rules.
fn index_with(pins: &str) -> String {
    format!(
        "schema = \"trew/index/v3\"\nstandard = \"example-standards\"\nsource = \"acme/example-standards\"\ncommit = \"{COMMIT}\"\ngroups_commit = \"{GROUPS_COMMIT}\"\n\n[groups]\n\"language-version\" = \"Language version\"\n\"testing\" = \"Tests\"\n\n[rules]\n\"EX-1\" = {{ group = \"language-version\", profile = \"base\" }}\n\"EX-2\" = {{ group = \"testing\", profile = \"base\" }}\n\n{pins}"
    )
}

/// The example map, binding EX-1 and EX-2.
const MAP: &str = "schema = \"example-standards/adoption/v1\"\n[[binding]]\nrule = \"EX-1\"\nowners = [\"example.toml\"]\n[[binding]]\nrule = \"EX-2\"\n";

/// Returns a standards.toml that adopts the map at `map` with the index at
/// `index`.
fn standards_of(map: &str, index: &str) -> String {
    format!("{HEAD}[[adopt]]\nfile = \"{map}\"\nindex = \"{index}\"\n")
}

/// Returns an example.toml whose `tool.channel` is `channel`.
fn tool(channel: &str) -> String {
    format!("[tool]\nchannel = \"{channel}\"\n")
}

/// Writes a repository that adopts the example map and its pinned index at
/// the root, with each of `extra` added.
fn example(extra: &[(&str, &str)]) -> tempfile::TempDir {
    let standards = standards_of("example-standards.toml", "standards/example-standards.toml");
    let index = index_with(KEY_PIN);
    let mut files: Vec<(&str, &str)> = vec![
        ("standards.toml", &standards),
        ("example-standards.toml", MAP),
        ("standards/example-standards.toml", &index),
    ];
    for (path, text) in extra {
        files.retain(|(kept, _)| kept != path);
        files.push((path, text));
    }
    repository(&files)
}

/// Runs `trew report --out report.json` with `args` in `dir`, checks that
/// it exits with 0 and returns the report.
fn report_in(dir: &Path, args: &[&str]) -> Value {
    let mut words = vec!["report"];
    words.extend_from_slice(args);
    words.extend(["--out", "report.json"]);
    let output = trew(dir, &words);
    assert_exit(&output, 0);
    json_file(&dir.join("report.json"))
}

/// Returns the report's rule `id`.
fn rule_in(report: &Value, id: &str) -> Value {
    report["rules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|rule| rule["id"] == id)
        .cloned()
        .unwrap_or_else(|| panic!("no rule {id} in {report:#}"))
}

/// Returns the result of `/rules/example-standards/EX-1` in a run of
/// `trew report` in `dir`.
fn ex1(dir: &Path) -> Value {
    rule_in(&report_in(dir, &[]), "/rules/example-standards/EX-1")
}

/// Returns the detail and lines that `trew report --json` in `dir` prints
/// for the row of `example-standards/EX-1`, which hold the pins' output.
fn ex1_lines(dir: &Path) -> String {
    let output = trew(dir, &["report", "--json"]);
    assert_exit(&output, 0);
    json_of(&output)["data"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["rule"] == "example-standards/EX-1")
        .map(|row| format!("{} {}", row["detail"], row["lines"]))
        .unwrap()
}

/// Returns the data of `trew validate --json` in `dir`, after checking
/// that it exits with 0.
fn validated(dir: &Path) -> Value {
    let output = trew(dir, &["validate", "--json"]);
    assert_exit(&output, 0);
    json_of(&output)["data"].clone()
}

#[test]
fn a_pinned_binding_passes_when_its_file_holds_an_exact_release_and_fails_naming_the_file_when_not()
{
    let pass = example(&[("example.toml", &tool("1.100.0"))]);
    let rule = ex1(pass.path());
    assert_eq!(rule["result"], "within", "{rule:#}");
    assert_eq!(
        rule["groups"],
        serde_json::json!([
            "/rules/groups/example-standards",
            "/rules/groups/language-version"
        ])
    );
    for inexact in [tool("1.100"), tool("stable"), tool("1.100.0 ")] {
        let fail = example(&[("example.toml", &inexact)]);
        let rule = ex1(fail.path());
        assert_eq!(rule["result"], "over", "{inexact}: {rule:#}");
        let lines = ex1_lines(fail.path());
        assert!(
            lines.contains("example.toml") && lines.contains("tool.channel"),
            "the failure names the file: {lines}"
        );
    }
    let missing = example(&[]);
    let rule = ex1(missing.path());
    assert_eq!(rule["result"], "over", "{rule:#}");
    let lines = ex1_lines(missing.path());
    assert!(lines.contains("example.toml"), "{lines}");
}

#[test]
fn a_map_in_a_subfolder_reads_its_pins_in_that_folder() {
    let standards = standards_of("ui/example-standards.toml", "ui/standards/example.toml");
    let index = index_with(KEY_PIN);
    let dir = repository(&[
        ("standards.toml", &standards),
        ("ui/example-standards.toml", MAP),
        ("ui/standards/example.toml", &index),
        ("ui/example.toml", &tool("1.100.0")),
        ("example.toml", &tool("stable")),
    ]);
    assert_eq!(ex1(dir.path())["result"], "within");
    let twin = repository(&[
        ("standards.toml", &standards),
        ("ui/example-standards.toml", MAP),
        ("ui/standards/example.toml", &index),
        ("example.toml", &tool("1.100.0")),
    ]);
    assert_eq!(ex1(twin.path())["result"], "over");
}

#[test]
fn a_rule_with_two_pins_passes_only_when_both_hold() {
    let pins = format!(
        "{KEY_PIN}[[pin]]\nrule = \"EX-1\"\nfile = \"main.ex\"\nline = \"first\"\nprefix = \"// example-version:\"\nrelease = \"x.y[.z]\"\n"
    );
    let index = index_with(&pins);
    let both = example(&[
        ("standards/example-standards.toml", &index),
        ("example.toml", &tool("1.100.0")),
        ("main.ex", "// example-version: 6.2\nmain\n"),
    ]);
    assert_eq!(ex1(both.path())["result"], "within");
    let one = example(&[
        ("standards/example-standards.toml", &index),
        ("example.toml", &tool("1.100.0")),
        ("main.ex", "main\n// example-version: 6.2\n"),
    ]);
    assert_eq!(ex1(one.path())["result"], "over");
    let lines = ex1_lines(one.path());
    assert!(lines.contains("main.ex"), "{lines}");
    assert!(!lines.contains("example.toml"), "{lines}");
}

#[test]
fn a_group_of_the_repository_declares_a_pin_that_trew_judges() {
    let group = "[[group]]\nname = \"language-version\"\ntitle = \"Language version\"\n\n[[group.pin]]\nrule = \"tool-version\"\nfile = \"tool.toml\"\nkey = \"tool.channel\"\nrelease = \"x.y.z\"\n";
    let pass = repository(&[
        ("standards.toml", &format!("{HEAD}{group}")),
        ("tool.toml", &tool("1.100.0")),
    ]);
    let report = report_in(pass.path(), &[]);
    let rule = rule_in(&report, "/rules/language-version/tool-version");
    assert_eq!(rule["result"], "within", "{rule:#}");
    let title = report["groups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|group| group["id"] == "/rules/groups/language-version")
        .unwrap()["title"]
        .clone();
    assert_eq!(title, "Language version");
    let fail = repository(&[
        ("standards.toml", &format!("{HEAD}{group}")),
        ("tool.toml", &tool("1.100")),
    ]);
    let report = report_in(fail.path(), &[]);
    assert_eq!(
        rule_in(&report, "/rules/language-version/tool-version")["result"],
        "over"
    );
}

#[test]
fn a_results_file_that_reports_a_pinned_rule_is_refused_as_a_duplicate_and_its_twin_is_read() {
    let duplicate = results("{\"id\": \"example-standards/EX-1\", \"result\": \"pass\"}");
    let twin = results("{\"id\": \"example-standards/EX-2\", \"result\": \"pass\"}");
    let dir = example(&[
        ("example.toml", &tool("1.100.0")),
        ("duplicate.json", &duplicate),
        ("twin.json", &twin),
    ]);
    let output = trew(dir.path(), &["report", "--results", "duplicate.json"]);
    assert_exit(&output, 1);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("trew::results::duplicate_id"), "{stderr}");
    assert!(stderr.contains("example-standards/EX-1"), "{stderr}");
    let report = report_in(dir.path(), &["--results", "twin.json"]);
    assert_eq!(
        rule_in(&report, "/rules/example-standards/EX-2")["result"],
        "within"
    );
}

#[test]
fn a_map_with_no_index_warns_index_absent_and_reports_its_rules_under_their_standard_only() {
    let standards = format!("{HEAD}[[adopt]]\nfile = \"example-standards.toml\"\n");
    let dir = repository(&[
        ("standards.toml", &standards),
        ("example-standards.toml", MAP),
        ("example.toml", &tool("stable")),
    ]);
    let data = validated(dir.path());
    assert_eq!(
        data["groups"],
        serde_json::json!(["example-standards", "local"])
    );
    let warning = &data["group_warnings"][0];
    assert_eq!(warning["code"], "trew::standards::index_absent");
    let message = warning["message"].as_str().unwrap();
    assert!(message.contains("write-index"), "{message}");
    // The map's own commit may predate concern groups and pins, so the
    // advice names a commit that has both and moves the map to it.
    assert!(
        message.contains(
            "a commit of example-standards that has concern groups and profiles/pins.toml"
        ),
        "{message}"
    );
    // Moving the map's commit takes a new version of the standard, with
    // its baseline changes and its lane commit.
    assert!(
        message.contains("takes a new version of example-standards"),
        "{message}"
    );
    assert!(message.contains("baseline changes"), "{message}");
    assert!(message.contains("lane"), "{message}");
    assert!(
        !message.contains("at the commit the map names"),
        "{message}"
    );
    let rule = ex1(dir.path());
    assert_eq!(rule["result"], "no_run", "{rule:#}");
    assert_eq!(
        rule["groups"],
        serde_json::json!(["/rules/groups/example-standards"])
    );
    let twin = example(&[("example.toml", &tool("1.100.0"))]);
    assert_eq!(
        validated(twin.path())["group_warnings"],
        serde_json::json!([])
    );
}

#[test]
fn a_version_1_index_is_refused_naming_write_index_and_its_version_2_twin_validates() {
    let v1 = format!(
        "standard = \"example-standards\"\nsource = \"acme/example-standards\"\ncommit = \"{COMMIT}\"\ngroups_commit = \"{GROUPS_COMMIT}\"\n\n[rules]\n\"EX-1\" = \"language-version\"\n"
    );
    let dir = example(&[("standards/example-standards.toml", &v1)]);
    for command in ["validate", "report"] {
        let output = trew(dir.path(), &[command]);
        assert_exit(&output, 1);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("trew::standards::index_invalid"),
            "{stderr}"
        );
        assert!(stderr.contains("write-index"), "{stderr}");
    }
    validated(example(&[]).path());
}

#[test]
fn a_malformed_pin_is_refused_as_index_invalid_and_its_twin_validates() {
    for pin in [
        "[[pin]]\nrule = \"EX-1\"\nfile = \"example.toml\"\nrelease = \"x.y.z\"\n",
        "[[pin]]\nrule = \"EX-1\"\nfile = \"example.toml\"\nkey = \"tool.channel\"\nline = \"first\"\nrelease = \"x.y.z\"\n",
        "[[pin]]\nrule = \"EX-1\"\nfile = \"example.toml\"\nline = \"last\"\nrelease = \"x.y.z\"\n",
        "[[pin]]\nrule = \"EX-1\"\nfile = \"../example.toml\"\nline = \"first\"\nrelease = \"x.y.z\"\n",
        "[[pin]]\nrule = \"EX-1\"\nfile = \"example.toml\"\nline = \"first\"\nrelease = \"x.y.z.w\"\n",
        "[[pin]]\nrule = \"EX-9\"\nfile = \"example.toml\"\nline = \"first\"\nrelease = \"x.y.z\"\n",
        &format!("{KEY_PIN}{KEY_PIN}"),
    ] {
        let dir = example(&[("standards/example-standards.toml", &index_with(pin))]);
        let output = trew(dir.path(), &["validate"]);
        assert_exit(&output, 1);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("trew::standards::index_invalid"),
            "{pin}: {stderr}"
        );
    }
    validated(example(&[]).path());
}

#[test]
fn two_indexes_giving_one_group_different_titles_warn_and_the_first_title_wins() {
    let other = "schema = \"trew/index/v3\"\nstandard = \"other-standards\"\nsource = \"acme/other-standards\"\ncommit = \"1111111111111111111111111111111111111111\"\ngroups_commit = \"2222222222222222222222222222222222222222\"\n\n[groups]\n\"language-version\" = \"Toolchain\"\n\n[rules]\n\"OT-1\" = { group = \"language-version\", profile = \"base\" }\n";
    let other_map = "schema = \"other-standards/adoption/v1\"\n[[binding]]\nrule = \"OT-1\"\n";
    let standards = format!(
        "{}[[adopt]]\nfile = \"other-standards.toml\"\nindex = \"standards/other-standards.toml\"\n",
        standards_of("example-standards.toml", "standards/example-standards.toml")
    );
    let dir = example(&[
        ("standards.toml", &standards),
        ("other-standards.toml", other_map),
        ("standards/other-standards.toml", other),
        ("example.toml", &tool("1.100.0")),
    ]);
    let data = validated(dir.path());
    assert_eq!(
        data["group_warnings"][0]["code"], "trew::standards::group_title",
        "{data:#}"
    );
    let report = report_in(dir.path(), &[]);
    let title = report["groups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|group| group["id"] == "/rules/groups/language-version")
        .unwrap()["title"]
        .clone();
    assert_eq!(title, "Language version");
    let same = other.replace("Toolchain", "Language version");
    let twin = example(&[
        ("standards.toml", &standards),
        ("other-standards.toml", other_map),
        ("standards/other-standards.toml", &same),
    ]);
    assert_eq!(
        validated(twin.path())["group_warnings"],
        serde_json::json!([])
    );
}
