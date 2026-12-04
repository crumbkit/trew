//! scripts/write-index, which prints the rule-to-group index of one
//! standard from a clone of it and of crumbkit/standards at named commits.
//! A repository commits the index and names it in `[[adopt]] index`. Each
//! refusal stops with 2 and prints nothing on standard output, beside a
//! twin that reads every commit and prints an index trew reads.

use std::process::{Command, Output};

use crate::refresh_standards::{UNKNOWN, clone_with, root};
use crate::support::{HEAD, assert_exit, json_of, repository, trew};

/// A folder of two clones: `standards`, whose bin/rule-groups stands in
/// for crumbkit/standards' and puts EX-1 in `language-version` and EX-2 in
/// `testing`, and `example-standards`.
struct Clones {
    /// The folder that holds both clones.
    dir: tempfile::TempDir,
    /// The commit of the standards clone.
    standards: String,
    /// The commit of the example-standards clone.
    example: String,
}

impl Clones {
    /// Builds both clones.
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let standards = clone_with(
            &dir.path().join("standards"),
            &[
                (
                    "groups.toml",
                    "[[group]]\nid = \"language-version\"\n[[group]]\nid = \"testing\"\n",
                ),
                (
                    "bin/rule-groups",
                    "echo EX-1 language-version\necho EX-2 testing\n",
                ),
            ],
        );
        let example = clone_with(
            &dir.path().join("example-standards"),
            &[("README.md", "example\n")],
        );
        Self {
            dir,
            standards,
            example,
        }
    }

    /// Runs scripts/write-index on the clones with `args` after the folder.
    fn run(&self, args: &[&str]) -> Output {
        Command::new("/bin/sh")
            .arg(root().join("scripts/write-index"))
            .arg(self.dir.path())
            .args(args)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .output()
            .unwrap()
    }

    /// The arguments that name each clone's commit.
    fn readable(&self) -> Vec<String> {
        vec![
            format!("standards={}", self.standards),
            format!("example-standards={}", self.example),
        ]
    }
}

/// Returns the words of `args`.
fn words(args: &[String]) -> Vec<&str> {
    args.iter().map(String::as_str).collect()
}

/// Checks that the run stopped with 2, printed nothing on standard output
/// and said why on standard error, and returns standard error.
fn assert_refused(output: &Output) -> String {
    assert_exit(output, 2);
    assert!(output.stdout.is_empty(), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(stderr.contains("write-index: "), "{stderr}");
    stderr
}

/// Returns the data of `trew validate --json` in a repository that adopts
/// an example-standards map binding EX-1 and EX-2 with `index`.
fn validate_with(index: &str) -> serde_json::Value {
    let dir = repository(&[
        (
            "standards.toml",
            &format!(
                "{HEAD}[[adopt]]\nfile = \"example.toml\"\nindex = \"standards/example-standards.toml\"\n"
            ),
        ),
        (
            "example.toml",
            "schema = \"example-standards/adoption/v1\"\n[[binding]]\nrule = \"EX-1\"\n[[binding]]\nrule = \"EX-2\"\n",
        ),
        ("standards/example-standards.toml", index),
    ]);
    let output = trew(dir.path(), &["validate", "--json"]);
    assert_exit(&output, 0);
    json_of(&output)["data"].clone()
}

#[test]
fn readable_commits_print_an_index_that_trew_reads_with_each_rules_concern_group() {
    let clones = Clones::new();
    let output = clones.run(&words(&clones.readable()));
    assert_exit(&output, 0);
    let index = String::from_utf8(output.stdout).unwrap();
    assert!(
        index.contains(&format!("commit = \"{}\"", clones.example)),
        "{index}"
    );
    assert!(
        index.contains(&format!("groups_commit = \"{}\"", clones.standards)),
        "{index}"
    );
    assert!(
        index.contains("source = \"crumbkit/example-standards\""),
        "{index}"
    );
    assert!(
        index.starts_with("# Written by scripts/write-index"),
        "{index}"
    );
    let data = validate_with(&index);
    assert_eq!(data["group_warnings"], serde_json::json!([]));
    assert_eq!(
        data["groups"],
        serde_json::json!(["example-standards", "language-version", "testing", "local"])
    );
}

#[test]
fn a_source_argument_names_the_standards_repository_in_the_index() {
    let clones = Clones::new();
    let mut args = clones.readable();
    args.push("source=acme/example-standards".to_owned());
    let output = clones.run(&words(&args));
    assert_exit(&output, 0);
    let index = String::from_utf8(output.stdout).unwrap();
    assert!(
        index.contains("source = \"acme/example-standards\""),
        "{index}"
    );
    assert!(index.contains("from acme/example-standards at"), "{index}");
    validate_with(&index);
}

#[test]
fn an_unknown_commit_of_the_standard_stops_with_2_naming_it_and_prints_nothing() {
    let clones = Clones::new();
    let output = clones.run(&[
        &format!("standards={}", clones.standards),
        &format!("example-standards={UNKNOWN}"),
    ]);
    let stderr = assert_refused(&output);
    assert!(
        stderr.contains(&format!("cannot read example-standards at {UNKNOWN}")),
        "{stderr}"
    );
}

#[test]
fn an_unknown_standards_commit_stops_with_2_naming_it_and_prints_nothing() {
    let clones = Clones::new();
    let output = clones.run(&[
        &format!("standards={UNKNOWN}"),
        &format!("example-standards={}", clones.example),
    ]);
    let stderr = assert_refused(&output);
    assert!(
        stderr.contains(&format!("cannot read standards at {UNKNOWN}")),
        "{stderr}"
    );
}

#[test]
fn a_failing_rule_groups_stops_with_2_and_prints_nothing() {
    let clones = Clones::new();
    let failing = clone_with(
        &clones.dir.path().join("standards"),
        &[("bin/rule-groups", "echo EX-1 language-version\nexit 1\n")],
    );
    let output = clones.run(&[
        &format!("standards={failing}"),
        &format!("example-standards={}", clones.example),
    ]);
    let stderr = assert_refused(&output);
    assert!(stderr.contains("rule-groups refused"), "{stderr}");
}

#[test]
fn a_bad_argument_stops_with_2_and_prints_nothing() {
    let clones = Clones::new();
    let example = format!("example-standards={}", clones.example);
    let standards = format!("standards={}", clones.standards);
    for args in [
        vec![standards.as_str()],
        vec![example.as_str()],
        vec![standards.as_str(), "example-standards=1234"],
        vec![
            standards.as_str(),
            &format!("example standards={}", clones.example),
        ],
        vec![standards.as_str(), &example, "source=not a repository"],
        vec![standards.as_str(), &example, &example],
    ] {
        assert_refused(&clones.run(&args));
    }
}
