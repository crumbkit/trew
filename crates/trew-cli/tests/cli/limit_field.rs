//! The `limit` field that a row of `trew report --json` has when its rule
//! has a word limit: the declared limit, each counted file, each file that
//! could not be counted, and the code of a rule that could not be judged.

use std::path::Path;

use serde_json::{Value, json};

use crate::limits::{adopting, printed, raised, words};
use crate::support::{HEAD, assert_exit, json_of, repository, rule, trew};

/// Returns the `limit` of SIZE-1 that `trew report --json` prints in `dir`.
fn limit(dir: &Path) -> Value {
    printed(dir, "size-standards/SIZE-1")["limit"].clone()
}

#[test]
fn a_file_within_the_limit_and_its_twin_over_it_give_their_words_and_no_reason() {
    for count in [200, 201] {
        let dir = adopting(&[("AGENTS.md", &words(count))]);
        assert_eq!(
            limit(dir.path()),
            json!({
                "max_words": 200,
                "files": [{"file": "AGENTS.md", "words": count, "max_words": 200}],
            })
        );
    }
}

#[test]
fn a_raised_file_gives_its_own_limit_and_reason_beside_the_shared_limit_and_its_twin_neither() {
    let dir = adopting(&[
        ("size-standards.toml", &raised("AGENTS.md", 400)),
        ("AGENTS.md", &words(352)),
        ("docs/AGENTS.md", &words(10)),
    ]);
    assert_eq!(
        limit(dir.path()),
        json!({
            "max_words": 200,
            "files": [
                {
                    "file": "AGENTS.md",
                    "words": 352,
                    "max_words": 400,
                    "reason": "One file covers the app and the server.",
                },
                {"file": "docs/AGENTS.md", "words": 10, "max_words": 200},
            ],
        })
    );
}

#[test]
fn every_file_is_given_the_one_furthest_over_first_though_the_text_names_only_21() {
    let long = words(201);
    let mut paths: Vec<String> = (10..40).map(|id| format!("d{id}/AGENTS.md")).collect();
    paths.push("a folder/AGENTS.md".to_owned());
    let mut files: Vec<(&str, &str)> = paths
        .iter()
        .map(|path| (path.as_str(), long.as_str()))
        .collect();
    let longest = words(300);
    files.push(("z/AGENTS.md", &longest));
    files.push(("AGENTS.md", ""));
    let dir = adopting(&files);
    let limit = limit(dir.path());
    let given: Vec<&str> = limit["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| file["file"].as_str().unwrap())
        .collect();
    assert_eq!(given.len(), 33);
    assert_eq!(
        given[..3],
        ["z/AGENTS.md", "a folder/AGENTS.md", "d10/AGENTS.md"]
    );
    // An empty file was counted, and holds 0 words.
    assert_eq!(
        limit["files"][32],
        json!({"file": "AGENTS.md", "words": 0, "max_words": 200})
    );
}

#[test]
fn a_limit_that_matches_no_file_or_whose_files_git_cannot_list_gives_its_code_and_no_file() {
    let dir = adopting(&[]);
    assert_eq!(
        limit(dir.path()),
        json!({"max_words": 200, "files": [], "code": "trew::limits::no_file"})
    );
    std::fs::remove_dir_all(dir.path().join(".git")).unwrap();
    assert_eq!(
        limit(dir.path()),
        json!({"max_words": 200, "files": [], "code": "trew::limits::unlisted"})
    );
}

#[test]
fn a_file_that_cannot_be_counted_is_given_apart_from_an_empty_one_which_holds_0_words() {
    let dir = adopting(&[("AGENTS.md", ""), ("docs/AGENTS.md", "short")]);
    std::fs::write(dir.path().join("docs/AGENTS.md"), b"caf\xe9").unwrap();
    let uncounted = json!([{"file": "docs/AGENTS.md", "why": "docs/AGENTS.md is not UTF-8"}]);
    assert_eq!(
        limit(dir.path()),
        json!({
            "max_words": 200,
            "files": [{"file": "AGENTS.md", "words": 0, "max_words": 200}],
            "uncounted": uncounted,
            "code": "trew::limits::unreadable",
        })
    );
    // With another file over, the rule is judged, so it has no code.
    std::fs::write(dir.path().join("AGENTS.md"), words(201)).unwrap();
    assert_eq!(
        limit(dir.path()),
        json!({
            "max_words": 200,
            "files": [{"file": "AGENTS.md", "words": 201, "max_words": 200}],
            "uncounted": uncounted,
        })
    );
}

#[test]
fn a_row_without_a_word_limit_has_no_limit_field_and_its_twin_has_one() {
    let keys = |row: &Value| -> Vec<String> {
        let mut keys: Vec<String> = row.as_object().unwrap().keys().cloned().collect();
        keys.sort();
        keys
    };
    let without = ["check", "days_left", "detail", "lines", "rule", "state"];
    let dir = adopting(&[("AGENTS.md", "short")]);
    assert_eq!(keys(&printed(dir.path(), "size-standards/SIZE-2")), without);
    assert_eq!(
        keys(&printed(dir.path(), "size-standards/SIZE-1")),
        [
            "check",
            "days_left",
            "detail",
            "limit",
            "lines",
            "rule",
            "state"
        ]
    );
    let local = repository(&[("standards.toml", &format!("{HEAD}{}", rule("lints")))]);
    assert_eq!(keys(&printed(local.path(), "local/lints")), without);
}

#[test]
fn full_and_long_print_the_json_of_json_alone_and_say_on_standard_error_that_they_add_nothing() {
    let dir = adopting(&[("AGENTS.md", "short")]);
    let alone = trew(dir.path(), &["report", "--json"]);
    assert_exit(&alone, 0);
    assert!(json_of(&alone)["data"].is_array());
    for flag in ["--full", "--long"] {
        let output = trew(dir.path(), &["report", "--json", flag]);
        assert_exit(&output, 0);
        assert_eq!(output.stdout, alone.stdout, "{flag}");
        let said = String::from_utf8(output.stderr).unwrap();
        assert!(said.contains(flag), "{flag}: {said}");
        assert!(!String::from_utf8_lossy(&alone.stderr).contains(flag));
    }
}
