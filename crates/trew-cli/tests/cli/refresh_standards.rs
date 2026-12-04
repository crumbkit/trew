//! scripts/refresh-standards, which writes trew's embedded copies of the
//! shared concern groups and each standard's rule groups from named
//! commits. A commit the script cannot read in full stops it with 2 and
//! leaves crates/trew/standards as it was; each refusal has a twin that
//! reads every commit and writes the files.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::support::assert_exit;

/// A commit no fixture clone holds.
pub(crate) const UNKNOWN: &str = "0123456789abcdef0123456789abcdef01234567";

/// The language standards the script indexes, in the order it reads them.
const STANDARDS: [&str; 3] = ["rust-standards", "typescript-standards", "swift-standards"];

/// The text each file of crates/trew/standards holds before a run.
const BEFORE: &str = "# before the run\n";

/// The repository's root.
pub(crate) fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Runs git with `args` in `dir`, apart from the developer's git
/// configuration, and checks that it succeeded.
pub(crate) fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert_exit(&output, 0);
    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}

/// Writes `files`, each a path and its text, into the git repository at
/// `dir`, removes `removed`, and commits all of it.
fn commit(dir: &Path, files: &[(&str, &str)], removed: &[&str]) {
    for (path, text) in files {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    for path in removed {
        std::fs::remove_file(dir.join(path)).unwrap();
    }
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
}

/// Makes a new git repository at `dir` from `files` and returns its
/// commit. Each repository first commits an old.txt that its last commit
/// removes, so a test can drop an object the last commit does not use.
pub(crate) fn clone_with(dir: &Path, files: &[(&str, &str)]) -> String {
    std::fs::create_dir_all(dir).unwrap();
    git(dir, &["init", "--quiet", "--initial-branch=main"]);
    commit(dir, &[("old.txt", "removed later\n")], &[]);
    commit(dir, files, &["old.txt"]);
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
    /// Copies the script, writes [`BEFORE`] into each file it writes, and
    /// builds the four clones. The standards clone's bin/rule-groups
    /// stands in for crumbkit/standards' and puts every rule in one
    /// concern group.
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        std::fs::create_dir(root.path().join("scripts")).unwrap();
        for script in ["refresh-standards", "write-index"] {
            std::fs::copy(
                self::root().join("scripts").join(script),
                root.path().join("scripts").join(script),
            )
            .unwrap();
        }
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
        let fixture = Self {
            root,
            clones,
            standards,
            languages,
        };
        std::fs::create_dir_all(fixture.out()).unwrap();
        for file in fixture.files() {
            std::fs::write(fixture.out().join(file), BEFORE).unwrap();
        }
        fixture
    }

    /// The names of the files the script writes.
    fn files(&self) -> Vec<String> {
        std::iter::once("groups".to_owned())
            .chain(STANDARDS.iter().map(|name| (*name).to_owned()))
            .map(|name| format!("{name}.toml"))
            .collect()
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

    /// Runs the script with every clone's commit.
    fn run_readable(&self) -> Output {
        self.run(&self.standards, &self.languages())
    }

    /// The language standards' commits as given to [`Fixture::run`].
    fn languages(&self) -> Vec<&str> {
        self.languages.iter().map(String::as_str).collect()
    }

    /// The folder the script writes into.
    fn out(&self) -> PathBuf {
        self.root.path().join("crates/trew/standards")
    }

    /// Deletes the loose object that `spec` names from the clone
    /// `repository`, as a clone fetched only in part would lack it.
    fn drop_object(&self, repository: &str, spec: &str) {
        let clone = self.clones.path().join(repository);
        let id = git(&clone, &["rev-parse", spec]);
        let (folder, file) = id.split_at(2);
        std::fs::remove_file(clone.join(".git/objects").join(folder).join(file)).unwrap();
    }

    /// Checks that every file the script writes still holds [`BEFORE`],
    /// and that crates/trew holds nothing but the standards folder.
    fn assert_untouched(&self) {
        for file in self.files() {
            let text = std::fs::read_to_string(self.out().join(&file)).unwrap();
            assert_eq!(text, BEFORE, "the script wrote {file}");
        }
        let entries: Vec<_> = std::fs::read_dir(self.out().parent().unwrap())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(entries, ["standards"], "the script left {entries:?}");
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
        self.assert_untouched();
    }

    /// Checks that the run exited with 0 and wrote groups.toml and each
    /// standard's index, each naming its commit.
    fn assert_written(&self, output: &Output) {
        assert_exit(output, 0);
        let groups = std::fs::read_to_string(self.out().join("groups.toml")).unwrap();
        assert!(
            groups.contains(&format!("commit = \"{}\"", self.standards)),
            "{groups}"
        );
        for (name, commit) in STANDARDS.iter().zip(&self.languages) {
            let index = std::fs::read_to_string(self.out().join(format!("{name}.toml"))).unwrap();
            assert!(index.contains(&format!("commit = \"{commit}\"")), "{index}");
            assert!(
                index.contains("\"BASE-1\" = \"language-version\""),
                "{index}"
            );
        }
    }
}

#[test]
fn an_unknown_standards_commit_stops_with_2_naming_the_commit_and_writes_nothing() {
    let fixture = Fixture::new();
    let output = fixture.run(UNKNOWN, &fixture.languages());
    fixture.assert_unreadable(&output, "standards", UNKNOWN);
}

#[test]
fn an_unknown_commit_of_each_language_standard_stops_with_2_naming_it_and_writes_nothing() {
    for (index, name) in STANDARDS.iter().enumerate() {
        let fixture = Fixture::new();
        let mut languages = fixture.languages();
        languages[index] = UNKNOWN;
        let output = fixture.run(&fixture.standards, &languages);
        fixture.assert_unreadable(&output, name, UNKNOWN);
    }
}

#[test]
fn a_clone_missing_a_blob_of_its_commit_stops_with_2_naming_the_commit_and_writes_nothing() {
    let fixture = Fixture::new();
    fixture.drop_object("swift-standards", "HEAD:README.md");
    let output = fixture.run_readable();
    fixture.assert_unreadable(&output, "swift-standards", &fixture.languages[2]);
}

#[test]
fn a_clone_missing_only_a_blob_its_commit_does_not_use_is_read_and_written() {
    let fixture = Fixture::new();
    fixture.drop_object("swift-standards", "HEAD~1:old.txt");
    let output = fixture.run_readable();
    fixture.assert_written(&output);
}

#[test]
fn a_folder_the_script_cannot_stage_beside_stops_with_2_and_leaves_the_old_files() {
    let fixture = Fixture::new();
    let parent = fixture.out().parent().unwrap().to_owned();
    std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o555)).unwrap();
    let output = fixture.run_readable();
    std::fs::set_permissions(&parent, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_exit(&output, 2);
    fixture.assert_untouched();
}

#[test]
fn readable_commits_replace_the_groups_and_each_standards_index_naming_its_commit() {
    let fixture = Fixture::new();
    let output = fixture.run_readable();
    fixture.assert_written(&output);
}

#[test]
fn each_index_refresh_standards_writes_keeps_the_format_of_the_committed_indexes() {
    let fixture = Fixture::new();
    let output = fixture.run_readable();
    fixture.assert_written(&output);
    for (name, commit) in STANDARDS.iter().zip(&fixture.languages) {
        let written = std::fs::read_to_string(fixture.out().join(format!("{name}.toml"))).unwrap();
        assert_eq!(
            written,
            format!(
                "{}standard = \"{name}\"\nsource = \"crumbkit/{name}\"\ncommit = \"{commit}\"\ngroups_commit = \"{}\"\n\n[rules]\n\"BASE-1\" = \"language-version\"\n",
                header(name),
                fixture.standards
            )
        );
    }
}

#[test]
fn every_committed_built_in_index_has_the_header_and_keys_refresh_standards_writes() {
    for name in STANDARDS {
        let committed =
            std::fs::read_to_string(root().join(format!("crates/trew/standards/{name}.toml")))
                .unwrap();
        let head = format!(
            "{}standard = \"{name}\"\nsource = \"crumbkit/{name}\"\ncommit = \"",
            header(name)
        );
        assert!(committed.starts_with(&head), "{name}: {committed}");
    }
}

/// The comment refresh-standards writes at the top of the index of `name`.
fn header(name: &str) -> String {
    format!(
        "# Written by scripts/refresh-standards from crumbkit/{name} at\n# `commit`, with bin/rule-groups of crumbkit/standards at\n# `groups_commit`. Each rule id of the standard's profiles names its\n# concern group. Do not edit; run the script.\n"
    )
}
