//! Word limits, which a standard's index or a repository's `[[group]]`
//! declares and `trew report` judges itself. The made-up `size-standards`
//! binds SIZE-1, which its index limits to 200 words in each AGENTS.md.
//! Each failing count has a passing twin, and each refusal an admitted one.

use std::path::Path;

use serde_json::{Value, json};

use crate::support::{
    HEAD, assert_exit, assert_valid_report, git, json_file, json_of, report_rule, repository,
    results, trew,
};

/// The limit of SIZE-1.
const LIMIT: &str = "[[limit]]\nrule = \"SIZE-1\"\nfiles = \"AGENTS.md\"\nmax_words = 200\n";

/// The map, which binds SIZE-1 and SIZE-2.
const MAP: &str = "schema = \"size-standards/adoption/v1\"\n[[binding]]\nrule = \"SIZE-1\"\nowners = [\"AGENTS.md\"]\n[[binding]]\nrule = \"SIZE-2\"\n";

/// The id of SIZE-1 in the report.
const SIZE_1: &str = "/rules/size-standards/SIZE-1";

/// Returns the index of `size-standards` with `limits` after its rules.
fn index_with(limits: &str) -> String {
    format!(
        "schema = \"trew/index/v3\"\nstandard = \"size-standards\"\nsource = \"acme/size-standards\"\ncommit = \"1111111111111111111111111111111111111111\"\ngroups_commit = \"2222222222222222222222222222222222222222\"\n\n[groups]\n\"size\" = \"Size limits\"\n\n[rules]\n\"SIZE-1\" = {{ group = \"size\", profile = \"base\" }}\n\"SIZE-2\" = {{ group = \"size\", profile = \"base\" }}\n\n{limits}"
    )
}

/// Returns a text of `count` words over several lines.
pub(crate) fn words(count: usize) -> String {
    vec!["word"; count].join(" \n")
}

/// Returns an `[[exception]]` of SIZE-1 with `keys`.
fn exception(keys: &str) -> String {
    format!("{MAP}[[exception]]\nrule = \"SIZE-1\"\n{keys}")
}

/// Returns the exception that raises the limit of the file at `path` to
/// `max_words`.
pub(crate) fn raised(path: &str, max_words: u32) -> String {
    exception(&format!(
        "paths = [\"{path}\"]\nmax_words = {max_words}\nreason = \"One file covers the app and the server.\"\n"
    ))
}

/// Writes a repository that adopts the map at the root with the index of
/// [`LIMIT`], with each of `extra` added or replaced.
pub(crate) fn adopting(extra: &[(&str, &str)]) -> tempfile::TempDir {
    let standards = format!(
        "{HEAD}[[adopt]]\nfile = \"size-standards.toml\"\nindex = \"standards/size-standards.toml\"\n"
    );
    let index = index_with(LIMIT);
    let mut files: Vec<(&str, &str)> = vec![
        ("standards.toml", &standards),
        ("size-standards.toml", MAP),
        ("standards/size-standards.toml", &index),
    ];
    for (path, text) in extra {
        files.retain(|(kept, _)| kept != path);
        files.push((path, text));
    }
    repository(&files)
}

/// Returns the report's row of SIZE-1 in `dir`.
fn size_1(dir: &Path) -> Value {
    report_rule(dir, &[], SIZE_1)
}

/// Returns the row of `rule` that `trew report --json` prints in `dir`.
pub(crate) fn printed(dir: &Path, rule: &str) -> Value {
    let output = trew(dir, &["report", "--json"]);
    assert_exit(&output, 0);
    json_of(&output)["data"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["rule"] == rule)
        .cloned()
        .unwrap()
}

/// Checks that `trew validate` and `trew report` refuse `dir` with `code`
/// and return 1, and returns standard error.
fn refused(dir: &Path, code: &str) -> String {
    let mut said = String::new();
    for command in ["validate", "report"] {
        let output = trew(dir, &[command]);
        assert_exit(&output, 1);
        said = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(said.contains(code), "{said}");
    }
    said
}

#[test]
fn a_file_of_200_words_is_within_its_limit_and_its_twin_of_201_is_over() {
    let dir = adopting(&[("AGENTS.md", &words(200))]);
    let row = size_1(dir.path());
    assert_eq!(row["result"], "within", "{row:#}");
    assert_eq!(
        row["checker"],
        json!({"check": "budget", "unit": "words", "max": 200, "per": "file"})
    );
    assert_eq!((&row["used"], &row["max"]), (&json!(200), &json!(200)));
    assert_eq!(row["files"], json!(["/AGENTS.md"]));
    assert_eq!(row["over"], json!([]));
    let line = printed(dir.path(), "size-standards/SIZE-1");
    assert_eq!(line["state"], "current");
    assert_eq!(
        line["detail"],
        "AGENTS.md holds 200 words, within its limit of 200"
    );
    assert_eq!(line["lines"], json!([]));

    let twin = adopting(&[("AGENTS.md", &words(201))]);
    let row = size_1(twin.path());
    assert_eq!(row["result"], "over", "{row:#}");
    assert_eq!((&row["used"], &row["max"]), (&json!(201), &json!(200)));
    assert_eq!(row["over"], json!([{"file": "/AGENTS.md", "used": 201}]));
    let line = printed(twin.path(), "size-standards/SIZE-1");
    assert_eq!(line["state"], "failing");
    assert_eq!(
        line["detail"],
        "AGENTS.md holds 201 words, over its limit of 200"
    );
    assert_eq!(line["lines"], json!([]));
}

#[test]
fn a_file_in_a_folder_is_counted_too_and_the_one_furthest_over_is_named_first() {
    let dir = adopting(&[
        ("AGENTS.md", &words(150)),
        ("crates/app/AGENTS.md", &words(200)),
    ]);
    let row = size_1(dir.path());
    assert_eq!(row["result"], "within", "{row:#}");
    assert_eq!(row["used"], 200);
    assert_eq!(row["files"], json!(["/crates/app/AGENTS.md", "/AGENTS.md"]));

    let twin = adopting(&[
        ("AGENTS.md", &words(201)),
        ("crates/app/AGENTS.md", &words(230)),
        ("docs/AGENTS.md", &words(10)),
    ]);
    let row = size_1(twin.path());
    assert_eq!(row["result"], "over", "{row:#}");
    assert_eq!(row["used"], 230);
    assert_eq!(
        row["over"],
        json!([
            {"file": "/crates/app/AGENTS.md", "used": 230},
            {"file": "/AGENTS.md", "used": 201}
        ])
    );
    let line = printed(twin.path(), "size-standards/SIZE-1");
    assert_eq!(
        line["detail"],
        "crates/app/AGENTS.md holds 230 words, over its limit of 200"
    );
    assert_eq!(
        line["lines"],
        json!(["AGENTS.md holds 201 words, over its limit of 200"])
    );
}

#[test]
fn a_map_in_a_folder_counts_only_the_files_under_that_folder() {
    let standards =
        format!("{HEAD}[[adopt]]\nfile = \"ui/size-standards.toml\"\nindex = \"ui/index.toml\"\n");
    let index = index_with(LIMIT);
    let files = |map: &str, root: usize, inner: usize| {
        repository(&[
            ("standards.toml", &standards),
            ("ui/size-standards.toml", map),
            ("ui/index.toml", &index),
            ("AGENTS.md", &words(root)),
            ("ui/src/AGENTS.md", &words(inner)),
        ])
    };
    let dir = files(MAP, 900, 100);
    let row = size_1(dir.path());
    assert_eq!(row["result"], "within", "{row:#}");
    assert_eq!(row["files"], json!(["/ui/src/AGENTS.md"]));
    assert_eq!(size_1(files(MAP, 10, 300).path())["result"], "over");
    // The exception's paths are relative to the map's folder too.
    let row = size_1(files(&raised("src/AGENTS.md", 300), 10, 300).path());
    assert_eq!(
        (&row["result"], &row["max"]),
        (&json!("within"), &json!(300))
    );
}

#[test]
fn an_exception_raises_the_limit_of_its_own_path_and_of_no_other() {
    let map = raised("AGENTS.md", 400);
    let dir = adopting(&[("size-standards.toml", &map), ("AGENTS.md", &words(352))]);
    let row = size_1(dir.path());
    assert_eq!(row["result"], "within", "{row:#}");
    assert_eq!((&row["used"], &row["max"]), (&json!(352), &json!(400)));
    assert_eq!(row["checker"]["max"], 200);
    assert!(!row.to_string().contains("One file covers"), "{row:#}");
    let line = printed(dir.path(), "size-standards/SIZE-1");
    assert_eq!(
        line["detail"],
        "AGENTS.md holds 352 words, within its limit of 400"
    );
    assert_eq!(
        line["lines"],
        json!([
            "The shared limit is 200, and this repository sets 400 for AGENTS.md.",
            "Reason: One file covers the app and the server."
        ])
    );
    let over = adopting(&[("size-standards.toml", &map), ("AGENTS.md", &words(401))]);
    let row = size_1(over.path());
    assert_eq!((&row["result"], &row["max"]), (&json!("over"), &json!(400)));
    let other = adopting(&[
        ("size-standards.toml", &map),
        ("AGENTS.md", &words(352)),
        ("docs/AGENTS.md", &words(201)),
    ]);
    let row = size_1(other.path());
    assert_eq!(row["result"], "over", "{row:#}");
    assert_eq!((&row["used"], &row["max"]), (&json!(201), &json!(200)));
    assert_eq!(
        row["over"],
        json!([{"file": "/docs/AGENTS.md", "used": 201}])
    );
}

#[test]
fn a_long_reason_is_printed_whole_over_several_lines() {
    let reason = vec!["because"; 90].join(" ");
    let map = raised("AGENTS.md", 400).replace("One file covers the app and the server.", &reason);
    let dir = adopting(&[("size-standards.toml", &map), ("AGENTS.md", &words(352))]);
    let line = printed(dir.path(), "size-standards/SIZE-1");
    let lines: Vec<&str> = line["lines"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(lines.len() > 2, "{lines:?}");
    assert!(
        lines.iter().all(|line| line.chars().count() <= 200),
        "{lines:?}"
    );
    assert_eq!(lines[1..].join(" "), format!("Reason: {reason}"));
}

#[test]
fn an_exception_with_max_words_that_is_malformed_is_refused_and_its_twin_is_read() {
    let paths = "paths = [\"AGENTS.md\"]\n";
    let max = "max_words = 400\n";
    let reason = "reason = \"It is long.\"\n";
    for (map, says) in [
        (
            exception(&format!("{paths}{max}")),
            "the exception of SIZE-1 sets max_words without a reason; say why in `reason`",
        ),
        (
            exception(&format!("{paths}{max}reason = \" \"\n")),
            "without a reason",
        ),
        (exception(&format!("{max}{reason}")), "without a path"),
        (
            exception(&format!("paths = []\n{max}{reason}")),
            "without a path",
        ),
        (
            exception(&format!("{paths}max_words = 0\n{reason}")),
            "above 0",
        ),
        (
            exception(&format!(
                "paths = [\"AGENTS.md\", \"AGENTS.md\"]\n{max}{reason}"
            )),
            "twice",
        ),
        (
            format!(
                "{}[[exception]]\nrule = \"SIZE-1\"\n{paths}{max}{reason}",
                raised("AGENTS.md", 300)
            ),
            "twice",
        ),
        (
            exception(&format!("paths = [\"docs/\"]\n{max}{reason}")),
            "\"docs/\"",
        ),
        (
            exception(&format!("paths = [\"./AGENTS.md\"]\n{max}{reason}")),
            "\"./AGENTS.md\"",
        ),
        (
            raised("AGENTS.md", 400).replace(
                "[[exception]]\nrule = \"SIZE-1\"",
                "[[exception]]\nrule = \"SIZE-2\"",
            ),
            "SIZE-2",
        ),
        (
            raised("AGENTS.md", 400).replace(
                "[[exception]]\nrule = \"SIZE-1\"",
                "[[exception]]\nrule = \"SIZE-9\"",
            ),
            "SIZE-9",
        ),
    ] {
        let dir = adopting(&[("size-standards.toml", &map), ("AGENTS.md", "short")]);
        let stderr = refused(dir.path(), "trew::standards::adopted_invalid");
        assert!(
            stderr.contains("standards.toml:4: the adopted file size-standards.toml: "),
            "{stderr}"
        );
        assert!(stderr.contains(says), "{says}: {stderr}");
    }
    let twin = adopting(&[
        ("size-standards.toml", &raised("AGENTS.md", 400)),
        ("AGENTS.md", "short"),
    ]);
    assert_exit(&trew(twin.path(), &["validate"]), 0);
}

#[test]
fn an_exception_without_max_words_is_not_read_whatever_it_holds() {
    let map = format!(
        "{MAP}[[exception]]\nrule = \"SIZE-9\"\nitems = [\"lint:x\"]\n[[exception]]\nrule = \"SIZE-1\"\npaths = [\"docs/\"]\n"
    );
    let dir = adopting(&[("size-standards.toml", &map), ("AGENTS.md", &words(201))]);
    assert_exit(&trew(dir.path(), &["validate"]), 0);
    assert_eq!(size_1(dir.path())["result"], "over");
}

#[test]
fn a_malformed_limit_of_an_index_is_refused_as_index_invalid_and_its_twin_validates() {
    let pin = "[[pin]]\nrule = \"SIZE-1\"\nfile = \"tool.toml\"\nkey = \"tool.channel\"\nrelease = \"x.y.z\"\n";
    for (limits, says) in [
        (
            LIMIT.replace("AGENTS.md", "docs/AGENTS.md"),
            "one file name",
        ),
        (LIMIT.replace("AGENTS.md", "*.md"), "one file name"),
        (LIMIT.replace("AGENTS.md", ".."), "one file name"),
        (LIMIT.replace("AGENTS.md", ""), "one file name"),
        (LIMIT.replace("200", "0"), "above 0"),
        (LIMIT.replace("SIZE-1", "SIZE-9"), "SIZE-9"),
        (format!("{LIMIT}unit = \"lines\"\n"), "unit"),
        (format!("{LIMIT}{LIMIT}"), "two limits"),
        (format!("{LIMIT}{pin}"), "a pin and a limit"),
    ] {
        let dir = adopting(&[
            ("standards/size-standards.toml", &index_with(&limits)),
            ("AGENTS.md", "short"),
        ]);
        let stderr = refused(dir.path(), "trew::standards::index_invalid");
        assert!(stderr.contains(says), "{says}: {stderr}");
    }
    let twin = adopting(&[
        (
            "standards/size-standards.toml",
            &index_with(&format!("{LIMIT}{}", pin.replace("SIZE-1", "SIZE-2"))),
        ),
        ("AGENTS.md", "short"),
    ]);
    assert_exit(&trew(twin.path(), &["validate"]), 0);
}

/// A `[[group]]` that limits each RUNBOOK.md to 8 words.
const GROUP: &str = "[[group]]\nname = \"size\"\n\n[[group.limit]]\nrule = \"runbook-words\"\nfiles = \"RUNBOOK.md\"\nmax_words = 8\n";

#[test]
fn a_group_of_the_repository_declares_a_limit_that_trew_judges_in_every_folder() {
    let standards = format!("{HEAD}{GROUP}");
    let of = |count: usize| {
        repository(&[
            ("standards.toml", &standards),
            ("ops/RUNBOOK.md", &words(count)),
        ])
    };
    let within = of(8);
    let row = report_rule(within.path(), &[], "/rules/size/runbook-words");
    assert_eq!(row["result"], "within", "{row:#}");
    assert_eq!(
        row["requirement"],
        "Each file named RUNBOOK.md holds at most 8 words."
    );
    let row = report_rule(of(9).path(), &[], "/rules/size/runbook-words");
    assert_eq!(row["result"], "over", "{row:#}");
}

#[test]
fn a_malformed_limit_of_a_group_is_refused_and_its_twin_validates() {
    let limit = &GROUP[GROUP.find("[[group.limit]]").unwrap()..];
    let pin = "[[group.pin]]\nrule = \"runbook-words\"\nfile = \"tool.toml\"\nline = \"first\"\nrelease = \"x.y\"\n";
    for group in [
        GROUP.replace("RUNBOOK.md", "ops/RUNBOOK.md"),
        GROUP.replace("max_words = 8", "max_words = 0"),
        GROUP.replace("runbook-words", "runbook words"),
        format!("{GROUP}{limit}"),
        format!("{GROUP}{pin}"),
    ] {
        let dir = repository(&[("standards.toml", &format!("{HEAD}{group}"))]);
        let stderr = refused(dir.path(), "trew::standards::invalid");
        assert!(
            stderr.contains("standards.toml:5: the group size"),
            "{stderr}"
        );
    }
    let twin = repository(&[("standards.toml", &format!("{HEAD}{GROUP}"))]);
    assert_exit(&trew(twin.path(), &["validate"]), 0);
}

#[test]
fn a_shared_limit_and_the_repositorys_own_are_two_rules_that_must_both_hold() {
    let standards = format!(
        "{HEAD}[[adopt]]\nfile = \"size-standards.toml\"\nindex = \"standards/size-standards.toml\"\n{}",
        GROUP.replace("RUNBOOK.md", "AGENTS.md")
    );
    let dir = adopting(&[("standards.toml", &standards), ("AGENTS.md", &words(9))]);
    assert_eq!(size_1(dir.path())["result"], "within");
    let own = report_rule(dir.path(), &[], "/rules/size/runbook-words");
    assert_eq!(own["result"], "over", "{own:#}");
}

#[test]
fn a_results_file_that_reports_a_limited_rule_is_refused_as_a_duplicate_and_its_twin_is_read() {
    let of = |rule: &str| {
        results(&format!(
            "{{\"id\": \"size-standards/{rule}\", \"result\": \"pass\"}}"
        ))
    };
    let dir = adopting(&[
        ("AGENTS.md", &words(201)),
        ("duplicate.json", &of("SIZE-1")),
        ("twin.json", &of("SIZE-2")),
    ]);
    let output = trew(dir.path(), &["report", "--results", "duplicate.json"]);
    assert_exit(&output, 1);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("trew::results::duplicate_id"), "{stderr}");
    assert!(
        stderr.contains("size-standards/SIZE-1 has a word limit"),
        "{stderr}"
    );
    assert_exit(&trew(dir.path(), &["report", "--results", "twin.json"]), 0);
}

#[test]
fn a_limit_that_matches_no_file_is_not_readable_and_its_twin_with_a_file_is_current() {
    let dir = adopting(&[("AGENT.md", &words(900))]);
    let row = size_1(dir.path());
    assert_eq!(row["result"], "unreadable", "{row:#}");
    assert_eq!(row["code"], "trew::limits::no_file");
    assert_eq!((&row["used"], &row["max"]), (&Value::Null, &json!(200)));
    assert_eq!((&row["files"], &row["over"]), (&json!([]), &json!([])));
    let line = printed(dir.path(), "size-standards/SIZE-1");
    assert_eq!(line["state"], "not_readable");
    assert_eq!(
        line["detail"],
        "trew::limits::no_file: no file is named AGENTS.md, so there is nothing to count; add the file, or remove the rule"
    );
    let twin = adopting(&[("AGENTS.md", "short")]);
    assert_eq!(size_1(twin.path())["result"], "within");
    // A file that git still tracks but the checkout no longer has is gone.
    std::fs::remove_file(twin.path().join("AGENTS.md")).unwrap();
    assert_eq!(size_1(twin.path())["code"], "trew::limits::no_file");
}

#[test]
fn a_new_file_is_counted_before_it_is_added_and_an_ignored_one_is_not() {
    let dir = adopting(&[("AGENTS.md", "short"), (".gitignore", "vendor/\n")]);
    std::fs::create_dir_all(dir.path().join("vendor")).unwrap();
    std::fs::write(dir.path().join("vendor/AGENTS.md"), words(900)).unwrap();
    assert_eq!(size_1(dir.path())["files"], json!(["/AGENTS.md"]));
    std::fs::create_dir_all(dir.path().join("docs")).unwrap();
    std::fs::write(dir.path().join("docs/AGENTS.md"), words(900)).unwrap();
    let row = size_1(dir.path());
    assert_eq!(row["result"], "over", "{row:#}");
    assert_eq!(row["files"], json!(["/docs/AGENTS.md", "/AGENTS.md"]));
    // git lists an ignored file that it tracks.
    git(dir.path(), &["add", "--force", "vendor/AGENTS.md"]);
    assert_eq!(size_1(dir.path())["files"].as_array().unwrap().len(), 3);
}

#[test]
fn files_that_git_cannot_list_are_not_readable_and_their_twin_in_a_checkout_is_current() {
    let dir = adopting(&[("AGENTS.md", "short")]);
    assert_eq!(size_1(dir.path())["result"], "within");
    std::fs::remove_dir_all(dir.path().join(".git")).unwrap();
    let row = size_1(dir.path());
    assert_eq!(row["result"], "unreadable", "{row:#}");
    assert_eq!(row["code"], "trew::limits::unlisted");
    let line = printed(dir.path(), "size-standards/SIZE-1");
    assert!(
        line["detail"].as_str().unwrap().contains("git checkout"),
        "{line}"
    );
}

#[test]
fn a_file_that_cannot_be_counted_is_not_readable_unless_another_is_over() {
    let dir = adopting(&[("AGENTS.md", "short"), ("docs/AGENTS.md", "short")]);
    assert_eq!(size_1(dir.path())["result"], "within");
    std::fs::write(dir.path().join("docs/AGENTS.md"), b"caf\xe9").unwrap();
    let row = size_1(dir.path());
    assert_eq!(row["result"], "unreadable", "{row:#}");
    assert_eq!(row["code"], "trew::limits::unreadable");
    let line = printed(dir.path(), "size-standards/SIZE-1");
    assert!(
        line["detail"]
            .as_str()
            .unwrap()
            .contains("docs/AGENTS.md is not UTF-8"),
        "{line}"
    );
    std::fs::write(dir.path().join("AGENTS.md"), words(201)).unwrap();
    let row = size_1(dir.path());
    assert_eq!(row["result"], "over", "{row:#}");
    assert_eq!(row["code"], Value::Null);
    let line = printed(dir.path(), "size-standards/SIZE-1");
    assert_eq!(line["lines"], json!(["docs/AGENTS.md is not UTF-8"]));
}

#[test]
fn a_link_that_leaves_the_repository_is_not_readable_and_its_twin_inside_is_counted() {
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(outside.path().join("secret.md"), "short").unwrap();
    let dir = adopting(&[("README.md", &words(201))]);
    let link = dir.path().join("AGENTS.md");
    std::os::unix::fs::symlink(outside.path().join("secret.md"), &link).unwrap();
    let row = size_1(dir.path());
    assert_eq!(row["code"], "trew::limits::unreadable", "{row:#}");
    std::fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink("gone.md", &link).unwrap();
    assert_eq!(size_1(dir.path())["code"], "trew::limits::unreadable");
    std::fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink("README.md", &link).unwrap();
    assert_eq!(size_1(dir.path())["used"], 201);
}

#[test]
fn the_report_lists_20_files_counts_the_rest_and_passes_the_schema() {
    let long = words(201);
    let paths: Vec<String> = (10..35).map(|id| format!("d{id}/AGENTS.md")).collect();
    let mut files: Vec<(&str, &str)> = paths
        .iter()
        .map(|path| (path.as_str(), long.as_str()))
        .collect();
    // The schema allows no space in a path, so this one is only counted.
    files.push(("a folder/AGENTS.md", &long));
    let dir = adopting(&files);
    assert_exit(&trew(dir.path(), &["report", "--out", "report.json"]), 0);
    let report = json_file(&dir.path().join("report.json"));
    assert_valid_report(&report);
    let row = size_1(dir.path());
    assert_eq!(row["files"].as_array().unwrap().len(), 20);
    assert_eq!(row["over"].as_array().unwrap().len(), 20);
    assert_eq!(row["omitted"]["files"], 6);
    assert_eq!(row["omitted"]["over"], 6);
    let line = printed(dir.path(), "size-standards/SIZE-1");
    let lines = line["lines"].as_array().unwrap();
    assert_eq!(lines.len(), 21, "{lines:?}");
    assert_eq!(lines[20], "5 more files are over their limit.");
}
