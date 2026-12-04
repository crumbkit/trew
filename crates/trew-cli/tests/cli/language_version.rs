//! scripts/language-version.sh, which the reusable compliance workflow runs
//! in a caller's checkout to judge its language-version rules. The script
//! checks only that each pin names an exact release. Each failing pin has a
//! passing twin, and each refusal has an admitted twin.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;

use crate::support::{HEAD, assert_exit, json_of, repository, trew};

/// The repository's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Runs scripts/language-version.sh with `args` in `dir`.
fn run_script(dir: &Path, args: &[&str]) -> Output {
    Command::new("/bin/sh")
        .arg(root().join("scripts/language-version.sh"))
        .args(args)
        .current_dir(dir)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .output()
        .unwrap()
}

/// Returns the document the script printed for `args` in `dir`, after
/// checking that it exited with 0.
fn document_in(dir: &Path, args: &[&str]) -> Value {
    let output = run_script(dir, args);
    assert_exit(&output, 0);
    serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|error| panic!("{error}: {}", String::from_utf8_lossy(&output.stdout)))
}

/// Returns the result the script gives `rule` in a repository of `files`.
fn result_of(files: &[(&str, &str)], rule: &str) -> String {
    let dir = repository(files);
    let document = document_in(dir.path(), &[rule]);
    assert_eq!(document["rules"][0]["id"], rule);
    document["rules"][0]["result"].as_str().unwrap().to_owned()
}

/// Checks that the script refused `args` in an empty folder: exit 2,
/// nothing on standard output and a reason on standard error.
fn assert_refused(args: &[&str]) {
    let dir = tempfile::tempdir().unwrap();
    let output = run_script(dir.path(), args);
    assert_exit(&output, 2);
    assert!(output.stdout.is_empty(), "{output:?}");
    assert!(!output.stderr.is_empty(), "{output:?}");
}

/// Returns each way `document` breaks schemas/trew-results-v1.schema.json.
fn schema_problems(document: &Value) -> Vec<String> {
    let text = std::fs::read_to_string(root().join("schemas/trew-results-v1.schema.json")).unwrap();
    let schema: Value = serde_json::from_str(&text).unwrap();
    let validator = jsonschema::validator_for(&schema).unwrap();
    validator
        .iter_errors(document)
        .map(|error| format!("{error} at {}", error.instance_path()))
        .collect()
}

/// A rust-toolchain.toml whose channel is `channel`.
fn toolchain(channel: &str) -> String {
    format!("[toolchain]\nchannel = \"{channel}\"\nprofile = \"minimal\"\n")
}

#[test]
fn an_exact_rust_release_passes_and_a_channel_a_minor_release_or_no_file_fails() {
    for rule in ["rust-standards/BASE-58", "language-version/rust-version"] {
        assert_eq!(
            result_of(&[("rust-toolchain.toml", &toolchain("1.100.0"))], rule),
            "pass"
        );
        assert_eq!(
            result_of(&[("rust-toolchain.toml", &toolchain("stable"))], rule),
            "fail"
        );
        assert_eq!(
            result_of(&[("rust-toolchain.toml", &toolchain("1.100"))], rule),
            "fail"
        );
        assert_eq!(result_of(&[("README.md", "none\n")], rule), "fail");
    }
}

#[test]
fn an_exact_node_release_passes_and_a_major_an_alias_or_no_file_fails() {
    let rule = "typescript-standards/BASE-35";
    assert_eq!(result_of(&[(".node-version", "26.13.0\n")], rule), "pass");
    assert_eq!(
        result_of(&[(".node-version", "v26.13.0\r\n")], rule),
        "pass"
    );
    assert_eq!(result_of(&[(".node-version", "26\n")], rule), "fail");
    assert_eq!(result_of(&[(".node-version", "lts/*\n")], rule), "fail");
    assert_eq!(result_of(&[("README.md", "none\n")], rule), "fail");
}

#[test]
fn an_exact_xcode_with_swift_tools_passes_and_a_major_or_a_missing_tools_line_fails() {
    let rule = "swift-standards/BASE-44";
    let package = "// swift-tools-version: 6.2\nimport PackageDescription\n";
    assert_eq!(
        result_of(
            &[(".xcode-version", "27.1\n"), ("Package.swift", package)],
            rule
        ),
        "pass"
    );
    assert_eq!(
        result_of(
            &[
                (".xcode-version", "27.1.1\n"),
                ("Package.swift", "// swift-tools-version:6.2\n")
            ],
            rule
        ),
        "pass"
    );
    assert_eq!(
        result_of(
            &[(".xcode-version", "27\n"), ("Package.swift", package)],
            rule
        ),
        "fail"
    );
    assert_eq!(
        result_of(
            &[
                (".xcode-version", "27.1\n"),
                ("Package.swift", "import PackageDescription\n")
            ],
            rule
        ),
        "fail"
    );
    assert_eq!(result_of(&[(".xcode-version", "27.1\n")], rule), "fail");
    assert_eq!(result_of(&[("Package.swift", package)], rule), "fail");
}

#[test]
fn an_exact_go_toolchain_passes_and_a_go_line_alone_or_a_minor_toolchain_fails() {
    let rule = "language-version/go-version";
    assert_eq!(
        result_of(
            &[(
                "go.mod",
                "module example.com/x\n\ngo 1.27\n\ntoolchain go1.27.3\n"
            )],
            rule
        ),
        "pass"
    );
    assert_eq!(
        result_of(&[("go.mod", "module example.com/x\n\ngo 1.27.3\n")], rule),
        "fail"
    );
    assert_eq!(
        result_of(
            &[(
                "go.mod",
                "module example.com/x\n\ngo 1.27\n\ntoolchain go1.27\n"
            )],
            rule
        ),
        "fail"
    );
    assert_eq!(result_of(&[("README.md", "none\n")], rule), "fail");
}

#[test]
fn the_script_refuses_an_unknown_rule_and_admits_its_known_twin() {
    assert_refused(&["rust-standards/BASE-26"]);
    let dir = tempfile::tempdir().unwrap();
    document_in(dir.path(), &["rust-standards/BASE-58"]);
}

#[test]
fn the_script_refuses_a_repeated_rule_and_admits_each_rule_once() {
    assert_refused(&["rust-standards/BASE-58", "rust-standards/BASE-58"]);
    let dir = tempfile::tempdir().unwrap();
    let document = document_in(
        dir.path(),
        &["rust-standards/BASE-58", "language-version/go-version"],
    );
    assert_eq!(document["rules"].as_array().unwrap().len(), 2);
}

#[test]
fn the_script_refuses_no_rule_and_admits_one() {
    assert_refused(&[]);
    let dir = tempfile::tempdir().unwrap();
    document_in(dir.path(), &["typescript-standards/BASE-35"]);
}

#[test]
fn the_script_writes_results_that_the_schema_and_trew_report_accept() {
    let dir = repository(&[
        (
            "standards.toml",
            &format!(
                "{HEAD}[[adopt]]\nfile = \"rust-standards.toml\"\n\n[[group]]\nname = \"language-version\"\n"
            ),
        ),
        (
            "rust-standards.toml",
            "schema = \"rust-standards/adoption/v1\"\n[[binding]]\nrule = \"BASE-58\"\n",
        ),
        ("rust-toolchain.toml", &toolchain("1.100.0")),
        ("go.mod", "module example.com/x\n\ngo 1.27.3\n"),
    ]);
    let args = [
        "rust-standards/BASE-58",
        "typescript-standards/BASE-35",
        "swift-standards/BASE-44",
        "language-version/rust-version",
        "language-version/go-version",
    ];
    let document = document_in(dir.path(), &args);
    let problems = schema_problems(&document);
    assert!(problems.is_empty(), "{problems:#?}");

    // trew refuses a result for a rule the repository does not declare, so
    // a caller names only its own rules.
    let declared = document_in(
        dir.path(),
        &["rust-standards/BASE-58", "language-version/go-version"],
    );
    std::fs::write(dir.path().join("results.json"), declared.to_string()).unwrap();
    let output = trew(
        dir.path(),
        &["report", "--results", "results.json", "--json"],
    );
    assert_exit(&output, 0);
    let mut states: Vec<(String, String)> = json_of(&output)["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["rule"].as_str().unwrap().to_owned(),
                row["state"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    states.sort();
    assert_eq!(
        states,
        [
            (
                "language-version/go-version".to_owned(),
                "failing".to_owned()
            ),
            ("rust-standards/BASE-58".to_owned(), "current".to_owned()),
        ]
    );
}
