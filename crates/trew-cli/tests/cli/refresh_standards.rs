//! scripts/refresh-standards, which writes trew's embedded copies of the
//! shared concern groups and each standard's rule groups from named
//! commits. A commit the script cannot read stops it with 2; the twin
//! reads every commit and writes the files.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::support::assert_exit;

/// A commit no fixture clone holds.
const UNKNOWN: &str = "0123456789abcdef0123456789abcdef01234567";

/// The language standards the script indexes, in the order it reads them.
const STANDARDS: [&str; 3] = ["rust-standards", "typescript-standards", "swift-standards"];

/// The repository's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Runs git with `args` in `dir`, and checks that it succeeded.
fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert_exit(&output, 0);
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

/// Writes `files` into a new git repository at `dir`, commits them and
/// returns the commit.
fn clone_with(dir: &Path, files: &[(&str, &str)]) -> String {
    for (path, text) in files {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    git(dir, &["init", "--quiet", "--initial-branch=main"]);
    git(dir, &["add", "--all"]);
    git(
        dir,
        &[
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.com",
            "commit",
            "--quiet",
            "--message=fixture",
        ],
    );
    git(dir, &["rev-parse", "HEAD"])
}

/// A copy of the script under a temporary root, so that it writes into
/// that root's crates/trew/standards, beside a folder of fixture clones.
struct Fixture {
    /// The temporary root, which holds scripts/refresh-standards.
    root: tempfile::TempDir,
    /// The folder of clones, one per repository under its own name.
    clones: tempfile::TempDir,
    /// The commit of the standards clone.
    standards: String,
    /// The commit of each language standard's clone, in [`STANDARDS`] order.
    languages: Vec<String>,
}

impl Fixture {
    /// Copies the script and builds the four clones. The standards clone's
    /// bin/rule-groups stands in for crumbkit/standards' and puts every
    /// rule in one concern group.
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("scripts")).unwrap();
        std::fs::copy(
            self::root().join("scripts/refresh-standards"),
            root.path().join("scripts/refresh-standards"),
        )
        .unwrap();
        let clones = tempfile::tempdir().unwrap();
        let standards = clone_with(
            &clones.path().join("standards"),
            &[
                ("groups.toml", "[[group]]\nid = \"language-version\"\n"),
                ("bin/rule-groups", "echo BASE-1 language-version\n"),
            ],
        );
        let languages = STANDARDS
            .iter()
            .map(|name| clone_with(&clones.path().join(name), &[("README.md", name)]))
            .collect();
        Self {
            root,
            clones,
            standards,
            languages,
        }
    }

    /// Runs the script with the standards commit `standards` and the
    /// language standards' commits `languages`.
    fn run(&self, standards: &str, languages: &[&str]) -> Output {
        let mut args = vec![format!("standards={standards}")];
        args.extend(
            STANDARDS
                .iter()
                .zip(languages)
                .map(|(name, commit)| format!("{name}={commit}")),
        );
        Command::new("/bin/sh")
            .arg(self.root.path().join("scripts/refresh-standards"))
            .arg(self.clones.path())
            .args(args)
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .output()
            .unwrap()
    }

    /// The language standards' commits as given to [`Fixture::run`].
    fn languages(&self) -> Vec<&str> {
        self.languages.iter().map(String::as_str).collect()
    }

    /// The folder the script writes into.
    fn out(&self) -> PathBuf {
        self.root.path().join("crates/trew/standards")
    }

    /// Checks that the run stopped with 2, named `repository` and `commit`
    /// on standard error, and wrote nothing.
    fn assert_unreadable(&self, output: &Output, repository: &str, commit: &str) {
        assert_exit(output, 2);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains(&format!("cannot read {repository} at {commit}")),
            "{stderr}"
        );
        assert!(!self.out().exists(), "the script wrote {:?}", self.out());
    }
}

#[test]
fn an_unknown_standards_commit_stops_with_2_naming_the_commit_and_writes_nothing() {
    let fixture = Fixture::new();
    let output = fixture.run(UNKNOWN, &fixture.languages());
    fixture.assert_unreadable(&output, "standards", UNKNOWN);
}

#[test]
fn an_unknown_language_standard_commit_stops_with_2_naming_the_commit_and_writes_nothing() {
    let fixture = Fixture::new();
    let mut languages = fixture.languages();
    languages[0] = UNKNOWN;
    let output = fixture.run(&fixture.standards, &languages);
    fixture.assert_unreadable(&output, "rust-standards", UNKNOWN);
}

#[test]
fn readable_commits_write_the_groups_and_each_standards_index_naming_its_commit() {
    let fixture = Fixture::new();
    let output = fixture.run(&fixture.standards, &fixture.languages());
    assert_exit(&output, 0);
    let groups = std::fs::read_to_string(fixture.out().join("groups.toml")).unwrap();
    assert!(
        groups.contains(&format!("commit = \"{}\"", fixture.standards)),
        "{groups}"
    );
    for (name, commit) in STANDARDS.iter().zip(&fixture.languages) {
        let index = std::fs::read_to_string(fixture.out().join(format!("{name}.toml"))).unwrap();
        assert!(index.contains(&format!("commit = \"{commit}\"")), "{index}");
        assert!(
            index.contains("\"BASE-1\" = \"language-version\""),
            "{index}"
        );
    }
}
