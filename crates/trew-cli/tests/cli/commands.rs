//! `trew list`, `trew validate`, and the lint refusals of standards.toml,
//! each beside an admitted twin.

use crate::support::{HEAD, assert_exit, json_of, report_rule, repository, rule, standards, trew};

#[test]
fn list_prints_each_rule_with_its_check_and_each_supplied_group() {
    let dir = standards(&format!("{}[[group]]\nname = \"scan\"\n", rule("readme")));
    let output = trew(dir.path(), &["list", "--json"]);
    assert_exit(&output, 0);
    let document = json_of(&output);
    assert_eq!(document["data"][0]["rule"], "local/readme");
    assert_eq!(document["data"][0]["check"], "scripts/readme");
    assert_eq!(document["data"][1]["rule"], "scan/*");
    assert_eq!(document["data"][1]["check"], "supplied by a results file");
}

#[test]
fn validate_reads_the_declarations_and_exits_with_0() {
    let dir = standards(&rule("readme"));
    let output = trew(dir.path(), &["validate", "--json"]);
    assert_exit(&output, 0);
    let document = json_of(&output);
    assert_eq!(document["data"]["rules"], 1);
    assert_eq!(document["data"]["groups"][0], "local");
}

/// Runs `trew validate` in `dir` and returns its standard error, after
/// checking that it exits with 1 and names `code`.
fn refused(dir: &std::path::Path, code: &str) -> String {
    let output = trew(dir, &["validate"]);
    assert_exit(&output, 1);
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(stderr.contains(code), "{stderr}");
    stderr
}

/// Runs `trew validate --json` in `dir`, checks that it exits with 1 and
/// names `code`, and returns the failure's `fields`.
fn refused_fields(dir: &std::path::Path, code: &str) -> serde_json::Value {
    let output = trew(dir, &["validate", "--json"]);
    assert_exit(&output, 1);
    let failure = json_of(&output);
    assert_eq!(failure["code"], code, "{failure}");
    failure["fields"].clone()
}

#[test]
fn a_refused_standards_toml_is_named_in_the_file_field_of_the_failure() {
    let invalid = standards(&format!("colour = \"red\"\n{}", rule("readme")));
    assert_eq!(
        refused_fields(invalid.path(), "trew::standards::invalid"),
        serde_json::json!({ "file": "standards.toml" })
    );
    let body = format!("{HEAD}[[adopt]]\nfile = \"example-standards.toml\"\n");
    let adopting = repository(&[("standards.toml", &body)]);
    assert_eq!(
        refused_fields(adopting.path(), "trew::standards::adopted_missing"),
        serde_json::json!({ "file": "standards.toml" })
    );
}

#[test]
fn a_missing_standards_toml_names_the_folder_trew_ran_in_in_the_dir_field() {
    let empty = tempfile::tempdir().unwrap();
    let folder = empty.path().canonicalize().unwrap();
    assert_eq!(
        refused_fields(empty.path(), "trew::standards::missing"),
        serde_json::json!({
            "file": "standards.toml",
            "dir": folder.display().to_string(),
        })
    );
}

#[test]
fn an_unknown_key_is_refused_at_its_line_and_its_twin_without_it_validates() {
    let dir = standards(&format!("colour = \"red\"\n{}", rule("readme")));
    let stderr = refused(dir.path(), "trew::standards::invalid");
    assert!(stderr.contains("standards.toml:4"), "{stderr}");
    let twin = standards(&rule("readme"));
    assert_exit(&trew(twin.path(), &["validate"]), 0);
}

#[test]
fn a_missing_adopted_file_is_refused_and_its_twin_that_exists_validates() {
    let body = format!("{HEAD}[[adopt]]\nfile = \"example-standards.toml\"\n");
    let dir = repository(&[("standards.toml", &body)]);
    refused(dir.path(), "trew::standards::adopted_missing");
    let twin = repository(&[("standards.toml", &body), ("example-standards.toml", MAP)]);
    assert_exit(&trew(twin.path(), &["validate"]), 0);
}

/// An adoption map with one binding.
const MAP: &str = "schema = \"example-standards/adoption/v1\"\n[[binding]]\nrule = \"BASE-50\"\nchecks = [\"the lock tests\"]\n";

#[test]
fn an_adopted_file_outside_the_repository_is_refused_and_its_twin_inside_validates() {
    let body = |file: &str| format!("{HEAD}[[adopt]]\nfile = \"{file}\"\n");
    let dir = repository(&[
        ("standards.toml", &body("../example-standards.toml")),
        ("example-standards.toml", MAP),
    ]);
    refused(dir.path(), "trew::standards::adopted_outside");
    let twin = repository(&[
        ("standards.toml", &body("example-standards.toml")),
        ("example-standards.toml", MAP),
    ]);
    assert_exit(&trew(twin.path(), &["validate"]), 0);
}

#[test]
fn a_review_of_an_undeclared_rule_is_refused_and_its_twin_of_a_declared_rule_validates() {
    let review = |name: &str| {
        format!(
            "{}[[review]]\nrule = \"{name}\"\nby = \"a.person\"\non = 2026-11-30\n",
            rule("readme")
        )
    };
    let dir = standards(&review("local/licence"));
    refused(dir.path(), "trew::standards::unknown_rule");
    let twin = standards(&review("local/readme"));
    assert_exit(&trew(twin.path(), &["validate"]), 0);
}

#[test]
fn a_missing_layout_folder_is_refused_and_its_twin_whose_folder_exists_validates() {
    let body = format!("{HEAD}[layout]\nplans = \"docs/plans\"\n");
    let dir = repository(&[("standards.toml", &body)]);
    refused(dir.path(), "trew::standards::layout_missing");
    let twin = repository(&[("standards.toml", &body), ("docs/plans/a.md", "a plan")]);
    assert_exit(&trew(twin.path(), &["validate"]), 0);
}

#[test]
fn a_duplicate_id_is_refused_and_its_twin_with_two_ids_validates() {
    let dir = standards(&format!("{}{}", rule("readme"), rule("readme")));
    refused(dir.path(), "trew::standards::duplicate_id");
    let twin = standards(&format!("{}{}", rule("readme"), rule("licence")));
    assert_exit(&trew(twin.path(), &["validate"]), 0);
}

#[test]
fn a_map_that_binds_one_rule_twice_validates_and_reports_one_rule_with_both_notes() {
    let body = format!("{HEAD}[[adopt]]\nfile = \"example-standards.toml\"\n");
    let twice = "schema = \"example-standards/adoption/v1\"\n\
[[binding]]\nrule = \"SVC-1\"\nchecks = [\"the store tests\"]\nnote = \"src/store.rs owns the store.\"\n\
[[binding]]\nrule = \"SVC-1\"\nchecks = [\"the queue tests\"]\nnote = \"src/queue.rs owns the queue.\"\n";
    let dir = repository(&[("standards.toml", &body), ("example-standards.toml", twice)]);
    let output = trew(dir.path(), &["validate", "--json"]);
    assert_exit(&output, 0);
    assert_eq!(json_of(&output)["data"]["rules"], 1);
    let output = trew(dir.path(), &["list", "--json"]);
    assert_exit(&output, 0);
    let document = json_of(&output);
    assert_eq!(document["data"][0]["rule"], "example-standards/SVC-1");
    assert_eq!(
        document["data"][0]["check"],
        "the store tests; the queue tests"
    );
    assert!(document["data"][1].is_null(), "{document}");
    let row = report_rule(dir.path(), &[], "/rules/example-standards/SVC-1");
    assert_eq!(
        row["requirement"],
        "src/store.rs owns the store. src/queue.rs owns the queue."
    );
}

#[test]
fn a_layout_file_past_80_percent_of_max_words_warns_and_exits_with_0_and_its_twin_does_not_warn() {
    let body = format!("{HEAD}[layout]\ndocs = \"docs\"\nmax_words = 10\n");
    let words = |count: usize| vec!["word"; count].join(" ");
    let nine = words(9);
    let dir = repository(&[("standards.toml", &body), ("docs/guide.md", &nine)]);
    let output = trew(dir.path(), &["validate"]);
    assert_exit(&output, 0);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("warning: docs/guide.md holds 9 words, past 80% of max_words 10"),
        "{stdout}"
    );
    let eight = words(8);
    let twin = repository(&[("standards.toml", &body), ("docs/guide.md", &eight)]);
    let output = trew(twin.path(), &["validate", "--json"]);
    assert_exit(&output, 0);
    assert_eq!(json_of(&output)["data"]["warnings"], serde_json::json!([]));
}

#[test]
fn a_missing_standards_toml_exits_with_1_and_prints_a_starter_file() {
    let dir = repository(&[("README.md", "hi")]);
    let output = trew(dir.path(), &["report"]);
    assert_exit(&output, 1);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("trew::standards::missing"), "{stderr}");
    assert!(
        stderr.contains("schema = \"trew/standards/v3\""),
        "{stderr}"
    );
}

/// The committed index of example-standards, which puts BASE-58 in
/// `language-version`.
const INDEX: &str = "schema = \"trew/index/v3\"\nstandard = \"example-standards\"\nsource = \"acme/example-standards\"\ncommit = \"3ecc7f5764b4cb3b0be4a3327b21512e0a1c1361\"\ngroups_commit = \"6d822f58355cab131b73bda9e203ab07e2214675\"\n\n[groups]\n\"language-version\" = \"Language version\"\n\n[rules]\n\"BASE-58\" = { group = \"language-version\", profile = \"base\" }\n";

/// Returns a repository that adopts an example-standards map binding
/// `rule`, with its committed index.
fn adopting(rule: &str) -> tempfile::TempDir {
    repository(&[
        (
            "standards.toml",
            &format!(
                "{HEAD}[[adopt]]\nfile = \"example-standards.toml\"\nindex = \"standards/example-standards.toml\"\n"
            ),
        ),
        (
            "example-standards.toml",
            &format!(
                "schema = \"example-standards/adoption/v1\"\n[[binding]]\nrule = \"{rule}\"\n"
            ),
        ),
        ("standards/example-standards.toml", INDEX),
    ])
}

#[test]
fn a_bound_rule_missing_from_its_index_warns_naming_the_commit_and_its_indexed_twin_does_not() {
    let dir = adopting("BASE-9999");
    let output = trew(dir.path(), &["validate"]);
    assert_exit(&output, 0);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("warning: standards.toml:4: example-standards/BASE-9999 is not in the index standards/example-standards.toml of example-standards at commit 3ecc7f5764b4cb3b0be4a3327b21512e0a1c1361"),
        "{stdout}"
    );
    let output = trew(dir.path(), &["validate", "--json"]);
    let warnings = &json_of(&output)["data"]["group_warnings"];
    assert_eq!(warnings[0]["code"], "trew::standards::not_indexed");
    assert_eq!(warnings[0]["line"], 4);
    let twin = adopting("BASE-58");
    let output = trew(twin.path(), &["validate", "--json"]);
    assert_exit(&output, 0);
    let data = &json_of(&output)["data"];
    assert_eq!(data["group_warnings"], serde_json::json!([]));
    assert_eq!(
        data["groups"],
        serde_json::json!(["example-standards", "language-version", "local"])
    );
}

#[test]
fn report_notes_a_rule_missing_from_its_index_and_its_indexed_twin_has_no_note() {
    let dir = adopting("BASE-9999");
    let output = trew(dir.path(), &["report"]);
    assert_exit(&output, 0);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("example-standards/BASE-9999 is not in the index"),
        "{stderr}"
    );
    let twin = adopting("BASE-58");
    let output = trew(twin.path(), &["report"]);
    assert_exit(&output, 0);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stderr.contains("is not in the index"), "{stderr}");
}
