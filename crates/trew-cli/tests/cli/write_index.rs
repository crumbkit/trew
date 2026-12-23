//! scripts/write-index, which prints the `trew/index/v5` index of one
//! standard from a clone of it and of crumbkit/standards at named commits,
//! or from clones it makes itself. A repository commits the index and
//! names it in `[[adopt]] index`. Each refusal stops with 2 and prints
//! nothing on standard output, beside a twin that reads every commit and
//! prints an index trew reads.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::support::{HEAD, assert_exit, json_file, json_of, repository, trew};

/// A commit no fixture clone holds.
const UNKNOWN: &str = "0123456789abcdef0123456789abcdef01234567";

/// The example standard's pins.toml, with a comment before its one pin.
const PINS: &str = "# Where a project pins its tool.\n\n[[pin]]\nrule = \"EX-1\"\nfile = \"tool.toml\"\nkey = \"tool.channel\"\nrelease = \"x.y.z\"\n";

/// The PATH the script runs with: the test's own, because the script
/// needs a python3 with tomllib (3.11 or newer), which /usr/bin may lack.
fn script_path() -> std::ffi::OsString {
    std::env::var_os("PATH").unwrap_or_else(|| "/usr/bin:/bin".into())
}

/// The repository's root.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Runs git with `args` in `dir`, apart from the developer's git
/// configuration, and checks that it succeeded.
fn git(dir: &Path, args: &[&str]) -> String {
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

/// Makes a new git repository at `dir` from `files`, or commits them on
/// top of the one there, and returns the commit.
fn clone_with(dir: &Path, files: &[(&str, &str)]) -> String {
    if !dir.join(".git").exists() {
        std::fs::create_dir_all(dir).unwrap();
        git(dir, &["init", "--quiet", "--initial-branch=main"]);
    }
    for (path, text) in files {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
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
    git(dir, &["rev-parse", "HEAD"])
}

/// A folder of two clones: `standards`, whose bin/rule-groups stands in
/// for crumbkit/standards' and prints the lines of the profiles it is given,
/// and `example-standards`, whose profile `base` puts EX-1 in
/// `language-version`, whose profile `cli` puts EX-2 in `testing`, and
/// whose profiles/pins.toml pins EX-1.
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
                    "# The shared groups.\n\n[[group]]\nid = \"language-version\"\ntitle = \"Language version\"\n\n[[group]]\nid = \"build\"\ntitle = \"Build and lints\"\n\n[[group]]\nid = \"testing\"\ntitle = \"Tests\"\n",
                ),
                ("bin/rule-groups", "cat \"$1\"/profiles/*.md\n"),
            ],
        );
        let example = clone_with(
            &dir.path().join("example-standards"),
            &[
                ("README.md", "example\n"),
                ("profiles/base.md", "EX-1 language-version\n"),
                ("profiles/cli.md", "EX-2 testing\n"),
                ("profiles/pins.toml", PINS),
            ],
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
            .env("PATH", script_path())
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
/// an example-standards map binding EX-1 and EX-2 with `index`, and checks
/// that `trew report` judges EX-1 from the pin the index copied.
fn validate_with(index: &str) -> serde_json::Value {
    let dir = repository(&[
        ("tool.toml", "[tool]\nchannel = \"1.100.0\"\n"),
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
    let data = json_of(&output)["data"].clone();
    let report = trew(dir.path(), &["report", "--out", "report.json"]);
    assert_exit(&report, 0);
    let report = json_file(&dir.path().join("report.json"));
    let ex1 = report["rules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|rule| rule["id"] == "/rules/example-standards/EX-1")
        .cloned()
        .unwrap();
    assert_eq!(ex1["result"], "within", "{ex1:#}");
    data
}

#[test]
fn readable_commits_print_a_version_5_index_that_trew_reads_with_each_rules_group_profile_title_and_pin()
 {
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
        index.starts_with("# Written by crumbkit/trew's scripts/write-index"),
        "{index}"
    );
    assert!(index.contains("schema = \"trew/index/v5\""), "{index}");
    assert!(
        index.contains("[groups]\n\"language-version\" = \"Language version\"\n\"testing\" = \"Tests\"\n\n[rules]\n\"EX-1\" = { group = \"language-version\", profile = \"base\" }\n\"EX-2\" = { group = \"testing\", profile = \"cli\" }\n"),
        "{index}"
    );
    assert!(!index.contains("Build and lints"), "{index}");
    assert!(
        index.ends_with(&PINS[PINS.find("[[pin]]").unwrap()..]),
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
    let folder = clones.dir.path().join("example-standards");
    let line = format!(
        "write-index: cannot read example-standards at {UNKNOWN} in {}; fetch it first",
        folder.display()
    );
    assert!(stderr.lines().any(|said| said == line), "{stderr}");
}

#[test]
fn an_unknown_standards_commit_stops_with_2_naming_it_and_prints_nothing() {
    let clones = Clones::new();
    let output = clones.run(&[
        &format!("standards={UNKNOWN}"),
        &format!("example-standards={}", clones.example),
    ]);
    let stderr = assert_refused(&output);
    let folder = clones.dir.path().join("standards");
    let line = format!(
        "write-index: cannot read standards at {UNKNOWN} in {}; fetch it first",
        folder.display()
    );
    assert!(stderr.lines().any(|said| said == line), "{stderr}");
}

/// Commits the standards clone without `file`, and returns the commit.
fn standards_without(clones: &Clones, file: &str) -> String {
    let standards = clones.dir.path().join("standards");
    std::fs::remove_file(standards.join(file)).unwrap();
    clone_with(&standards, &[])
}

// The twin of the next two tests is
// readable_commits_print_a_version_3_index_that_trew_reads_with_each_rules_group_profile_title_and_pin,
// whose standards commit holds both files.
#[test]
fn a_standards_commit_without_groups_toml_stops_with_2_naming_the_commit() {
    let clones = Clones::new();
    let commit = standards_without(&clones, "groups.toml");
    let output = clones.run(&[
        &format!("standards={commit}"),
        &format!("example-standards={}", clones.example),
    ]);
    let stderr = assert_refused(&output);
    assert_eq!(
        stderr,
        format!(
            "write-index: standards at {commit} has no groups.toml; name a crumbkit/standards commit that has one\n"
        )
    );
}

#[test]
fn a_standards_commit_without_rule_groups_stops_with_2_naming_the_commit() {
    let clones = Clones::new();
    let commit = standards_without(&clones, "bin/rule-groups");
    let output = clones.run(&[
        &format!("standards={commit}"),
        &format!("example-standards={}", clones.example),
    ]);
    let stderr = assert_refused(&output);
    assert_eq!(
        stderr,
        format!(
            "write-index: standards at {commit} has no bin/rule-groups; name a crumbkit/standards commit that has one\n"
        )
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

#[test]
fn a_standard_without_pins_gives_an_index_without_pins() {
    let clones = Clones::new();
    let folder = clones.dir.path().join("example-standards");
    std::fs::remove_file(folder.join("profiles/pins.toml")).unwrap();
    let example = clone_with(&folder, &[]);
    let output = clones.run(&[
        &format!("standards={}", clones.standards),
        &format!("example-standards={example}"),
    ]);
    assert_exit(&output, 0);
    let index = String::from_utf8(output.stdout).unwrap();
    assert!(!index.contains("\n[[pin]]"), "{index}");
}

/// Runs write-index on the example standard with `pins` as its
/// profiles/pins.toml.
fn run_with_pins(pins: &str) -> Output {
    let clones = Clones::new();
    let folder = clones.dir.path().join("example-standards");
    let example = clone_with(&folder, &[("profiles/pins.toml", pins)]);
    clones.run(&[
        &format!("standards={}", clones.standards),
        &format!("example-standards={example}"),
    ])
}

#[test]
fn every_toml_form_of_a_pins_file_is_copied_whole_and_trew_judges_each_pin() {
    let pin =
        "rule = \"EX-1\"\nfile = \"tool.toml\"\nkey = \"tool.channel\"\nrelease = \"x.y.z\"\n";
    let second =
        "rule = \"EX-2\"\nfile = \"tool.toml\"\nkey = \"tool.channel\"\nrelease = \"x.y.z\"\n";
    for (form, pins, count) in [
        ("plain", format!("# Pins.\n\n[[pin]]\n{pin}\n[[pin]]\n{second}"), 2),
        ("CRLF line endings", format!("[[pin]]\n{pin}").replace('\n', "\r\n"), 1),
        ("a comment after the header", format!("[[pin]] # the tool\n{pin}"), 1),
        ("a space after the header", format!("[[pin]] \n{pin}"), 1),
        ("a tab before the header", format!("\t[[pin]]\n{pin}"), 1),
        ("spaces inside the header", format!("[[ pin ]]\n{pin}\n[[ pin ]]\n{second}"), 2),
        ("a quoted header", format!("[[\"pin\"]]\n{pin}"), 1),
        (
            "an inline array",
            "pin = [\n  { rule = \"EX-1\", file = \"tool.toml\", key = \"tool.channel\", release = \"x.y.z\" },\n]\n".to_owned(),
            1,
        ),
        (
            "a multi-line string with a line that starts with [",
            "[[pin]]\nrule = \"EX-1\"\nfile = \"tool.toml\"\nkey = \"tool.channel\"\nrelease = \"\"\"\n[v]x.y.z\"\"\"\n".to_owned(),
            1,
        ),
    ] {
        let output = run_with_pins(&pins);
        assert_exit(&output, 0);
        let index = String::from_utf8(output.stdout).unwrap();
        // The script writes each pin as a plain `[[pin]]` table.
        assert_eq!(index.matches("\n[[pin]]\n").count(), count, "{form}: {index}");
        validate_with(&index);
    }
}

#[test]
fn a_pins_file_that_is_not_a_list_of_pins_stops_with_2_naming_the_cause_and_its_twin_is_copied() {
    let pin =
        "rule = \"EX-1\"\nfile = \"tool.toml\"\nkey = \"tool.channel\"\nrelease = \"x.y.z\"\n";
    for (pins, cause) in [
        (format!("[[pin]]\n{pin}junk\n"), "not TOML"),
        (format!("\u{feff}[[pin]]\n{pin}"), "not TOML"),
        (format!("[[pin]]\n{pin}\n[other]\nx = 1\n"), "other"),
        ("# No pin yet.\n".to_owned(), "no [[pin]]"),
        ("pin = 1\n".to_owned(), "no [[pin]]"),
        (format!("[[pin]]\n{pin}tries = 1\n"), "tries"),
    ] {
        let stderr = assert_refused(&run_with_pins(&pins));
        assert!(stderr.contains("pins.toml"), "{pins}: {stderr}");
        assert!(stderr.contains(cause), "{pins}: {stderr}");
    }
    assert_exit(&run_with_pins(&format!("[[pin]]\n{pin}")), 0);
}

/// The example standard's limits.toml, with a comment before its one limit.
const LIMITS: &str =
    "# The word limits.\n\n[[limit]]\nrule = \"EX-2\"\nfiles = \"NOTES.md\"\nmax_words = 200\n";

/// Runs write-index on the example standard, with its pins, and `limits`
/// as its profiles/limits.toml.
fn run_with_limits(limits: &str) -> Output {
    let clones = Clones::new();
    let folder = clones.dir.path().join("example-standards");
    let example = clone_with(&folder, &[("profiles/limits.toml", limits)]);
    clones.run(&[
        &format!("standards={}", clones.standards),
        &format!("example-standards={example}"),
    ])
}

#[test]
fn a_standards_limits_are_copied_after_its_pins_and_trew_reads_them() {
    for limits in [
        LIMITS,
        "limit = [{ rule = \"EX-2\", files = \"NOTES.md\", max_words = 2_00 }]\n",
    ] {
        let output = run_with_limits(limits);
        assert_exit(&output, 0);
        let index = String::from_utf8(output.stdout).unwrap();
        let pin = index.find("\n[[pin]]\n").unwrap();
        assert!(
            index[pin..].ends_with(&format!(
                "\n{}",
                &LIMITS[LIMITS.find("[[limit]]").unwrap()..]
            )),
            "{index}"
        );
        assert!(index.contains("profiles/limits.toml"), "{index}");
        validate_with(&index);
    }
    let clones = Clones::new();
    let without = clones.run(&words(&clones.readable()));
    assert!(!String::from_utf8_lossy(&without.stdout).contains("limit"));
}

/// The example standard's dependabot.toml: a check of EX-2 and one
/// ecosystem, written with inline tables to show that each form is copied.
const DEPENDABOT: &str = "# The Dependabot checks.\n\n[[dependabot]]\nrule = \"EX-2\"\ncheck = \"version-updates\"\ninterval = \"weekly\"\ncooldown_days = 7\n\n[[ecosystem]]\nname = \"cargo\"\nfiles = [\"Cargo.toml\", \"Cargo.lock\"]\nroots = [\"Cargo.lock\"]\nsecurity = true\n";

/// Runs write-index on the example standard, with its pins, and
/// `dependabot` as its profiles/dependabot.toml.
fn run_with_dependabot(dependabot: &str) -> Output {
    let clones = Clones::new();
    let folder = clones.dir.path().join("example-standards");
    let example = clone_with(&folder, &[("profiles/dependabot.toml", dependabot)]);
    clones.run(&[
        &format!("standards={}", clones.standards),
        &format!("example-standards={example}"),
    ])
}

#[test]
fn a_standards_dependabot_checks_and_ecosystems_are_copied_last_and_trew_reads_them() {
    for dependabot in [
        DEPENDABOT,
        "dependabot = [{ rule = \"EX-2\", check = \"version-updates\", interval = \"weekly\", cooldown_days = 7 }]\necosystem = [{ name = \"cargo\", files = [\"Cargo.toml\", \"Cargo.lock\"], roots = [\"Cargo.lock\"], security = true }]\n",
    ] {
        let output = run_with_dependabot(dependabot);
        assert_exit(&output, 0);
        let index = String::from_utf8(output.stdout).unwrap();
        assert!(
            index.ends_with(&format!(
                "\n{}",
                &DEPENDABOT[DEPENDABOT.find("[[dependabot]]").unwrap()..]
            )),
            "{index}"
        );
        assert!(index.contains("profiles/dependabot.toml"), "{index}");
        validate_with(&index);
    }
}

#[test]
fn a_dependabot_file_that_is_not_checks_and_ecosystems_stops_with_2_naming_the_cause() {
    let ecosystem = &DEPENDABOT[DEPENDABOT.find("[[ecosystem]]").unwrap()..];
    for (dependabot, cause) in [
        (format!("{DEPENDABOT}junk\n"), "not TOML"),
        (format!("{DEPENDABOT}\n[other]\nx = 1\n"), "other"),
        (ecosystem.to_owned(), "no [[dependabot]]"),
        (
            DEPENDABOT.replace("security = true", "security = 1.5"),
            "security",
        ),
        (DEPENDABOT.replace("[\"Cargo.lock\"]", "[1]"), "roots"),
    ] {
        let stderr = assert_refused(&run_with_dependabot(&dependabot));
        assert!(stderr.contains("dependabot.toml"), "{dependabot}: {stderr}");
        assert!(stderr.contains(cause), "{dependabot}: {stderr}");
    }
    assert_exit(&run_with_dependabot(DEPENDABOT), 0);
}

/// The example standard's secrets.toml: a records check of EX-2, with
/// `GITHUB_TOKEN` exempt. EX-1 has a pin, which a checked rule cannot.
const SECRETS: &str = "# The secrets checks.\n\n[[secrets]]\nrule = \"EX-2\"\ncheck = \"records\"\nexempt = [\"GITHUB_TOKEN\"]\n";

/// Runs write-index on the example standard, with its pins, and
/// `secrets` as its profiles/secrets.toml, beside [`DEPENDABOT`] when
/// `dependabot` is true. That index gives EX-2 two checks, so only its
/// order is read.
fn run_with_secrets(secrets: &str, dependabot: bool) -> Output {
    let clones = Clones::new();
    let folder = clones.dir.path().join("example-standards");
    let mut files = vec![("profiles/secrets.toml", secrets)];
    if dependabot {
        files.push(("profiles/dependabot.toml", DEPENDABOT));
    }
    let example = clone_with(&folder, &files);
    clones.run(&[
        &format!("standards={}", clones.standards),
        &format!("example-standards={example}"),
    ])
}

#[test]
fn a_standards_secrets_checks_are_copied_last_and_trew_reads_them() {
    let copied = &SECRETS[SECRETS.find("[[secrets]]").unwrap()..];
    for secrets in [
        SECRETS,
        "secrets = [{ rule = \"EX-2\", check = \"records\", exempt = [\"GITHUB_TOKEN\"] }]\n",
    ] {
        let output = run_with_secrets(secrets, false);
        assert_exit(&output, 0);
        let index = String::from_utf8(output.stdout).unwrap();
        assert!(index.ends_with(&format!("\n{copied}")), "{index}");
        assert!(index.contains("profiles/secrets.toml"), "{index}");
        validate_with(&index);
    }
    let output = run_with_secrets(SECRETS, true);
    assert_exit(&output, 0);
    let index = String::from_utf8(output.stdout).unwrap();
    let dependabot = index.find("\n[[dependabot]]\n").unwrap();
    assert!(
        index[dependabot..].ends_with(&format!("\n{copied}")),
        "{index}"
    );
    let clones = Clones::new();
    let without = clones.run(&words(&clones.readable()));
    assert!(!String::from_utf8_lossy(&without.stdout).contains("secrets"));
}

#[test]
fn a_secrets_file_that_is_not_a_list_of_checks_stops_with_2_naming_the_cause() {
    for (secrets, cause) in [
        (format!("{SECRETS}junk\n"), "not TOML"),
        (format!("{SECRETS}\n[other]\nx = 1\n"), "other"),
        ("# No check yet.\n".to_owned(), "no [[secrets]]"),
        (SECRETS.replace("[\"GITHUB_TOKEN\"]", "[1]"), "exempt"),
    ] {
        let stderr = assert_refused(&run_with_secrets(&secrets, false));
        assert!(stderr.contains("secrets.toml"), "{secrets}: {stderr}");
        assert!(stderr.contains(cause), "{secrets}: {stderr}");
    }
    assert_exit(&run_with_secrets(SECRETS, false), 0);
}

#[test]
fn a_limits_file_that_is_not_a_list_of_limits_stops_with_2_naming_the_cause() {
    for (limits, cause) in [
        (format!("{LIMITS}junk\n"), "not TOML"),
        (format!("{LIMITS}\n[other]\nx = 1\n"), "other"),
        ("# No limit yet.\n".to_owned(), "no [[limit]]"),
        (LIMITS.replace("200", "2.5"), "max_words"),
        (LIMITS.replace("200", "true"), "max_words"),
    ] {
        let stderr = assert_refused(&run_with_limits(&limits));
        assert!(stderr.contains("limits.toml"), "{limits}: {stderr}");
        assert!(stderr.contains(cause), "{limits}: {stderr}");
    }
    assert_exit(&run_with_limits(LIMITS), 0);
}

#[test]
fn a_group_without_a_title_stops_with_2_and_prints_nothing() {
    let clones = Clones::new();
    let untitled = clone_with(
        &clones.dir.path().join("standards"),
        &[(
            "groups.toml",
            "[[group]]\nid = \"language-version\"\ntitle = \"Language version\"\n",
        )],
    );
    let output = clones.run(&[
        &format!("standards={untitled}"),
        &format!("example-standards={}", clones.example),
    ]);
    let stderr = assert_refused(&output);
    assert!(stderr.contains("testing"), "{stderr}");
}

#[test]
fn without_a_folder_it_clones_both_repositories_from_the_base_url() {
    let clones = Clones::new();
    let base = tempfile::tempdir().unwrap();
    std::fs::create_dir(base.path().join("crumbkit")).unwrap();
    for (name, from) in [
        ("standards", "standards"),
        ("example-standards", "example-standards"),
    ] {
        git(
            base.path(),
            &[
                "clone",
                "--quiet",
                "--bare",
                &clones.dir.path().join(from).display().to_string(),
                &base
                    .path()
                    .join("crumbkit")
                    .join(name)
                    .display()
                    .to_string(),
            ],
        );
    }
    let run = |args: &[String]| {
        Command::new("/bin/sh")
            .arg(root().join("scripts/write-index"))
            .args(args)
            .env_clear()
            .env("PATH", script_path())
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env(
                "WRITE_INDEX_GIT_BASE",
                format!("file://{}", base.path().display()),
            )
            .output()
            .unwrap()
    };
    let output = run(&clones.readable());
    assert_exit(&output, 0);
    let index = String::from_utf8(output.stdout).unwrap();
    validate_with(&index);
    let mut missing = clones.readable();
    missing.push("source=acme/none".to_owned());
    let stderr = assert_refused(&run(&missing));
    assert!(stderr.contains("cannot clone acme/none"), "{stderr}");
}

/// Commits `files` to the example standard and runs write-index on it.
fn run_with_example(files: &[(&str, &str)]) -> (Output, String) {
    let clones = Clones::new();
    let folder = clones.dir.path().join("example-standards");
    let example = clone_with(&folder, files);
    let output = clones.run(&[
        &format!("standards={}", clones.standards),
        &format!("example-standards={example}"),
    ]);
    (output, example)
}

#[test]
fn a_rule_in_two_profiles_stops_with_2_naming_it_and_its_twin_in_one_profile_is_read() {
    let (output, example) = run_with_example(&[("profiles/library.md", "EX-1 language-version\n")]);
    let stderr = assert_refused(&output);
    assert_eq!(
        stderr,
        format!(
            "write-index: EX-1 is in two profiles of example-standards at {example}, and an index gives each rule one profile\n"
        )
    );
    let (output, _) = run_with_example(&[("profiles/library.md", "EX-3 testing\n")]);
    assert_exit(&output, 0);
    let index = String::from_utf8(output.stdout).unwrap();
    assert!(
        index.contains("\"EX-3\" = { group = \"testing\", profile = \"library\" }"),
        "{index}"
    );
}

#[test]
fn a_standard_without_profiles_stops_with_2_naming_its_commit() {
    let clones = Clones::new();
    let folder = clones.dir.path().join("example-standards");
    for profile in ["base", "cli"] {
        std::fs::remove_file(folder.join(format!("profiles/{profile}.md"))).unwrap();
    }
    let example = clone_with(&folder, &[]);
    let output = clones.run(&[
        &format!("standards={}", clones.standards),
        &format!("example-standards={example}"),
    ]);
    let stderr = assert_refused(&output);
    assert_eq!(
        stderr,
        format!(
            "write-index: example-standards at {example} has no profiles/*.md; name a commit of example-standards that has profiles\n"
        )
    );
}
