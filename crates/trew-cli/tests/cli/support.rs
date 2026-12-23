//! What the CLI tests share: fixture repositories and runs of `trew`.

use std::path::Path;
use std::process::{Command, Output, Stdio};

use serde_json::Value;

/// The head of every standards.toml in the tests.
pub(crate) const HEAD: &str =
    "schema = \"trew/standards/v1\"\nrepository = \"acme/widgets\"\nset = \"acme/standards\"\n";

/// Writes `files`, each a path and its text, into a new git repository and
/// commits them.
pub(crate) fn repository(files: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    for (path, text) in files {
        let path = dir.path().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    git(dir.path(), &["init", "--quiet", "--initial-branch=main"]);
    git(dir.path(), &["add", "--all"]);
    git(
        dir.path(),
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
    dir
}

/// Clones the repository at `dir` into a new folder, as a fresh CI
/// checkout does, so only what git kept is there.
pub(crate) fn clone_of(dir: &Path) -> tempfile::TempDir {
    let clone = tempfile::tempdir().unwrap();
    git(
        clone.path(),
        &["clone", "--quiet", &dir.display().to_string(), "."],
    );
    clone
}

/// The date of the fixture's in-date review, which [`fixture_repository`]
/// replaces with today's date so that review never goes stale.
const FIXTURE_REVIEWED_ON: &str = "on = 2026-06-01\n";

/// Copies the fixture repository of the report tests into a new git
/// repository, with the in-date review of its standards.toml dated today.
pub(crate) fn fixture_repository() -> tempfile::TempDir {
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/repository");
    let today = jiff::Timestamp::now()
        .to_zoned_datetime(jiff::tz::TimeZone::UTC)
        .date();
    let files: Vec<(String, String)> = std::fs::read_dir(&fixture)
        .unwrap()
        .map(|entry| {
            let name = entry.unwrap().file_name().to_string_lossy().into_owned();
            let mut text = std::fs::read_to_string(fixture.join(&name)).unwrap();
            if name == "standards.toml" {
                assert_eq!(
                    text.matches(FIXTURE_REVIEWED_ON).count(),
                    1,
                    "the fixture's standards.toml has one review dated {FIXTURE_REVIEWED_ON}"
                );
                text = text.replace(FIXTURE_REVIEWED_ON, &format!("on = {today}\n"));
            }
            (name, text)
        })
        .collect();
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(name, text)| (name.as_str(), text.as_str()))
        .collect();
    repository(&files)
}

/// The time, commit and commit time of the golden report. They are valid
/// values, so compliance-site can build a page from the golden file.
const GOLDEN_GENERATED: &str = "2026-12-06T12:00:00Z";
const GOLDEN_COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
const GOLDEN_COMMITTED: &str = "2026-12-06T11:00:00Z";

/// Returns `time`, such as `2026-12-06T12:00:00Z`, as a suite run's id
/// writes it, such as `20261206T120000Z`.
pub(crate) fn stamp(time: &str) -> String {
    time.replace(['-', ':'], "")
}

/// Returns `report` with the values that change from run to run, its time,
/// commit and commit time, replaced by fixed ones, there and in each
/// suite's run, which must repeat the report's own.
pub(crate) fn normalized(mut report: Value) -> Value {
    let generated = report["generated"].as_str().unwrap().to_owned();
    let commit = report["repository"]["commit"].clone();
    report["generated"] = Value::from(GOLDEN_GENERATED);
    report["repository"]["commit"] = Value::from(GOLDEN_COMMIT);
    report["repository"]["committed"] = Value::from(GOLDEN_COMMITTED);
    for suite in report["suites"].as_array_mut().unwrap() {
        if suite["run"].is_null() {
            continue;
        }
        let path = format!("{}/runs/", suite["id"].as_str().unwrap());
        let run = &mut suite["run"];
        assert_eq!(run["id"], format!("{path}{}", stamp(&generated)));
        assert_eq!(run["finished"], generated);
        assert_eq!(run["commit"], commit);
        run["id"] = Value::from(format!("{path}{}", stamp(GOLDEN_GENERATED)));
        run["finished"] = Value::from(GOLDEN_GENERATED);
        run["commit"] = Value::from(GOLDEN_COMMIT);
    }
    report
}

/// Fails with every place where `report` breaks the trew/compliance-report/v1 schema.
pub(crate) fn assert_valid_report(report: &Value) {
    assert_valid("trew-compliance-report-v1.schema.json", report);
}

/// Fails with every place where `document` breaks the schema in the file
/// `name` of the repository's `schemas/` directory.
pub(crate) fn assert_valid(name: &str, document: &Value) {
    let schema = json_file(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../schemas")
            .join(name),
    );
    let validator = jsonschema::validator_for(&schema).unwrap();
    let problems: Vec<String> = validator
        .iter_errors(document)
        .map(|error| format!("{error} at {}", error.instance_path()))
        .collect();
    assert!(problems.is_empty(), "{name}: {problems:#?}");
}

/// Compares `actual` with the file at `relative`, or rewrites it when
/// `SNAPSHOTS=overwrite` is set.
pub(crate) fn golden(relative: &str, actual: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    if std::env::var_os("SNAPSHOTS").is_some_and(|value| value == "overwrite") {
        std::fs::write(&path, actual).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(
        actual,
        expected,
        "{} differs; run SNAPSHOTS=overwrite cargo test to rewrite it",
        path.display()
    );
}

/// Writes a repository whose standards.toml is `HEAD` and `body`.
pub(crate) fn standards(body: &str) -> tempfile::TempDir {
    repository(&[("standards.toml", &format!("{HEAD}{body}"))])
}

/// Returns a `[[rule]]` entry `id`, which a script checks.
pub(crate) fn rule(id: &str) -> String {
    format!("[[rule]]\nid = \"{id}\"\ntext = \"{id} holds.\"\ncheck = \"scripts/{id}\"\n")
}

/// Returns a `trew/results/v1` document of `rules`, JSON entries.
pub(crate) fn results(rules: &str) -> String {
    format!("{{\"schema\": \"trew/results/v1\", \"rules\": [{rules}]}}")
}

/// Runs git with `args` in `dir`.
pub(crate) fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .stdout(Stdio::null())
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?} failed");
}

/// Returns the command that runs `trew` with `args` in `dir`, with a
/// cleared environment. The usage log is off, so a run in trew's own
/// checkout writes nothing into it; tests/cli/usage.rs turns it on.
pub(crate) fn command(dir: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_trew"));
    command
        .args(args)
        .current_dir(dir)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", dir)
        .env("XDG_STATE_HOME", dir.join(".state"))
        .env("TREW_USAGE_LOG", "off")
        .stdin(Stdio::null());
    command
}

/// Runs `trew` with `args` in `dir`.
pub(crate) fn trew(dir: &Path, args: &[&str]) -> Output {
    command(dir, args).output().unwrap()
}

/// Fails with the run's output unless it exited with `code`.
pub(crate) fn assert_exit(output: &Output, code: i32) {
    assert_eq!(
        output.status.code(),
        Some(code),
        "stdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Returns the JSON at `path`.
pub(crate) fn json_file(path: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}

/// Returns the JSON a run printed on standard output.
pub(crate) fn json_of(output: &Output) -> Value {
    serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "{error}: {}\nstderr:\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

/// Runs `trew report` with `args` and `--out report.json` in `dir`, checks
/// that it exits with 0 and returns the report's rule `id`.
pub(crate) fn report_rule(dir: &Path, args: &[&str], id: &str) -> Value {
    let mut words = vec!["report"];
    words.extend_from_slice(args);
    words.extend(["--out", "report.json"]);
    let output = trew(dir, &words);
    assert_exit(&output, 0);
    let report = json_file(&dir.join("report.json"));
    report["rules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|rule| rule["id"] == id)
        .cloned()
        .unwrap_or_else(|| panic!("no rule {id} in {report:#}"))
}

/// Returns the caller's job that passes `needs`, as the header of
/// .github/workflows/compliance.yml shows it, without its comment marks.
/// It panics unless the job runs only on main and passes `with.needs`, so
/// a doc that copies the job keeps both.
pub(crate) fn header_needs_job() -> String {
    let workflow =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/compliance.yml");
    let text = std::fs::read_to_string(workflow).unwrap();
    let start = text
        .find("#   compliance:\n#     needs:")
        .expect("compliance.yml's header shows no caller job with needs");
    let job: String = text[start..]
        .lines()
        .take_while(|line| line.starts_with("#   "))
        .map(|line| format!("{}\n", &line[4..]))
        .collect();
    assert!(
        job.contains("  if: >-\n    !cancelled()\n    && github.event_name != 'pull_request' && github.ref == 'refs/heads/main'\n"),
        "the header's caller job does not publish from main alone: {job}"
    );
    assert!(
        job.contains("  with:\n    needs: ${{ toJSON(needs) }}\n"),
        "the header's caller job does not pass with.needs: {job}"
    );
    job
}
