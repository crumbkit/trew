//! Secrets checks, which a standard's index declares and `trew report`
//! judges itself against the repository's `secrets.toml` and the names its
//! workflows and Dependabot file use. The made-up `sec-standards` binds
//! SEC-1, which its index checks as `records` with `GITHUB_TOKEN` exempt,
//! and SEC-2, checked as `rotation`. Each failing state has a passing twin.
//! No fixture holds anything that looks like a credential.

use std::path::Path;

use serde_json::{Value, json};

use crate::limits::printed;
use crate::support::{HEAD, assert_exit, assert_valid, command, golden, repository, results, trew};

/// The index of `sec-standards`, version 5.
const INDEX: &str = "schema = \"trew/index/v5\"
standard = \"sec-standards\"
source = \"acme/sec-standards\"
commit = \"1111111111111111111111111111111111111111\"
groups_commit = \"2222222222222222222222222222222222222222\"

[groups]
\"security\" = \"Secrets and safety\"

[rules]
\"SEC-1\" = { group = \"security\", profile = \"repo\" }
\"SEC-2\" = { group = \"security\", profile = \"repo\" }

[[secrets]]
rule = \"SEC-1\"
check = \"records\"
exempt = [\"GITHUB_TOKEN\"]

[[secrets]]
rule = \"SEC-2\"
check = \"rotation\"
";

/// The map, which binds SEC-1 and SEC-2.
const MAP: &str = "schema = \"sec-standards/adoption/v1\"
[[binding]]
rule = \"SEC-1\"
[[binding]]
rule = \"SEC-2\"
";

/// A release workflow that reads `EXAMPLE_TOKEN` in one step, with a
/// comment that names another secret.
const RELEASE: &str = "# Reads secrets.EXAMPLE_OLD_TOKEN no more.
on: push
jobs:
  release:
    runs-on: ubuntu-latest
    steps:
      - run: scripts/release
        env:
          TOKEN: ${{ secrets.EXAMPLE_TOKEN }}
";

/// The full record of `EXAMPLE_TOKEN`, read by the release workflow and
/// replaced by `scripts/rotate-example-token`.
const RECORD: &str = "schema = \"trew/secrets/v1\"

[[secret]]
name = \"EXAMPLE_TOKEN\"
reason = \"The release job publishes with it. Without it no release is published.\"

[secret.scope]
access = \"Publish packages of acme/widgets.\"
stores = [\"github/acme/widgets/actions\"]
visible_to = [\"widgets\"]
read_by = [\".github/workflows/release.yml\"]

[secret.lifecycle]
owner = \"organisation owner\"
source = \"The package registry's token page\"
expires = \"2027-06-30\"
rotate_days = 180
rotate = \"scripts/rotate-example-token\"
revoke = \"Delete the token on the registry's token page.\"
remove_when = \"No job publishes packages.\"
";

/// Writes a repository that adopts the map, with the release workflow,
/// its record and the rotation script, and has each of `extra` added or
/// replaced. A path given with no text is left out.
fn adopting(extra: &[(&str, &str)]) -> tempfile::TempDir {
    let standards = format!(
        "{HEAD}[[adopt]]\nfile = \"sec-standards.toml\"\nindex = \"standards/sec-standards.toml\"\n"
    );
    let mut files: Vec<(&str, &str)> = vec![
        ("standards.toml", &standards),
        ("sec-standards.toml", MAP),
        ("standards/sec-standards.toml", INDEX),
        (".github/workflows/release.yml", RELEASE),
        ("secrets.toml", RECORD),
        ("scripts/rotate-example-token", "#!/bin/sh\n"),
    ];
    for (path, text) in extra {
        files.retain(|(kept, _)| kept != path);
        if !text.is_empty() {
            files.push((path, text));
        }
    }
    repository(&files)
}

/// Returns the printed rows of SEC-1 and SEC-2 in `dir`.
fn rows(dir: &Path) -> [Value; 2] {
    ["SEC-1", "SEC-2"].map(|id| printed(dir, &format!("sec-standards/{id}")))
}

/// Returns the states of SEC-1 and SEC-2 in `dir`.
fn states(dir: &Path) -> [String; 2] {
    rows(dir).map(|row| row["state"].as_str().unwrap().to_owned())
}

/// Returns every line SEC-1's row prints in `dir`: its detail and its
/// lines.
fn faults(dir: &Path) -> Vec<String> {
    let [one, _] = rows(dir);
    let mut said = vec![one["detail"].as_str().unwrap().to_owned()];
    said.extend(
        one["lines"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|line| line.as_str().unwrap().to_owned()),
    );
    said
}

/// A workflow file whose one step's `run` is `run`.
fn workflow(run: &str) -> String {
    format!(
        "on: push\njobs:\n  check:\n    runs-on: ubuntu-latest\n    steps:\n      - run: {run}\n"
    )
}

#[test]
fn a_used_secret_with_a_full_record_is_current_and_its_twin_without_one_fails() {
    let dir = adopting(&[]);
    assert_eq!(states(dir.path()), ["current", "current"]);
    for row in rows(dir.path()) {
        assert_eq!(row["detail"], "", "{row:#}");
    }

    let other = RECORD.replace("EXAMPLE_TOKEN", "EXAMPLE_OTHER_TOKEN");
    let twin = adopting(&[("secrets.toml", &other)]);
    let output = trew(twin.path(), &["report"]);
    assert_exit(&output, 0);
    golden(
        "tests/golden/secrets/unrecorded.txt",
        &String::from_utf8(output.stdout).unwrap(),
    );
    assert_eq!(
        faults(twin.path()),
        ["EXAMPLE_TOKEN has no record in secrets.toml, and .github/workflows/release.yml reads it"]
    );
    assert_exit(&trew(twin.path(), &["report", "--gate"]), 1);
}

#[test]
fn a_repository_that_uses_no_secret_needs_no_file_and_its_twin_that_uses_one_fails() {
    let dir = adopting(&[
        ("secrets.toml", ""),
        ("scripts/rotate-example-token", ""),
        (".github/workflows/release.yml", &workflow("cargo test")),
    ]);
    assert_eq!(states(dir.path()), ["current", "current"]);

    let twin = adopting(&[("secrets.toml", "")]);
    assert_eq!(states(twin.path()), ["failing", "current"]);
    assert_eq!(
        faults(twin.path()),
        [
            "secrets.toml does not exist; record each secret below in it",
            "EXAMPLE_TOKEN has no record in secrets.toml, and .github/workflows/release.yml reads it"
        ]
    );
}

#[test]
fn a_record_whose_read_by_leaves_out_a_file_that_uses_it_fails_and_its_twin_is_current() {
    let check = workflow("echo ${{ secrets.EXAMPLE_TOKEN }}");
    let dir = adopting(&[(".github/workflows/check.yaml", &check)]);
    assert_eq!(
        faults(dir.path()),
        [
            "the record of EXAMPLE_TOKEN leaves .github/workflows/check.yaml out of scope.read_by, and it reads EXAMPLE_TOKEN"
        ]
    );

    let both = RECORD.replace(
        "read_by = [\".github/workflows/release.yml\"]",
        "read_by = [\".github/workflows/check.yaml\", \".github/workflows/release.yml\"]",
    );
    let twin = adopting(&[
        (".github/workflows/check.yaml", &check),
        ("secrets.toml", &both),
    ]);
    assert_eq!(states(twin.path()), ["current", "current"]);
}

#[test]
fn a_record_without_its_fields_names_each_missing_one_and_its_full_twin_is_current() {
    let bare = "schema = \"trew/secrets/v1\"\n\n[[secret]]\nname = \"EXAMPLE_TOKEN\"\n\n[secret.scope]\nread_by = [\".github/workflows/release.yml\"]\n";
    let dir = adopting(&[("secrets.toml", bare)]);
    assert_eq!(states(dir.path()), ["failing", "failing"]);
    assert_eq!(
        faults(dir.path()),
        [
            "the record of EXAMPLE_TOKEN has no reason",
            "the record of EXAMPLE_TOKEN has no scope.access",
            "the record of EXAMPLE_TOKEN has no scope.stores",
            "the record of EXAMPLE_TOKEN has no scope.visible_to",
            "the record of EXAMPLE_TOKEN has no [secret.lifecycle]",
        ]
    );
    let [_, two] = rows(dir.path());
    assert_eq!(
        two["detail"],
        "the record of EXAMPLE_TOKEN has no lifecycle.rotate_days, the most days between replacements"
    );
    assert_eq!(
        two["lines"],
        json!([
            "the record of EXAMPLE_TOKEN has no lifecycle.rotate, the script or workflow that replaces it"
        ])
    );

    let blank = RECORD
        .replace("owner = \"organisation owner\"\n", "owner = \"  \"\n")
        .replace("expires = \"2027-06-30\"", "expires = \"soon\"");
    let blanked = adopting(&[("secrets.toml", &blank)]);
    assert_eq!(
        faults(blanked.path()),
        [
            "the record of EXAMPLE_TOKEN has no lifecycle.owner",
            "the record of EXAMPLE_TOKEN has expires = \"soon\"; write \"never\" or a date such as 2027-06-30",
        ]
    );
    assert_eq!(states(adopting(&[]).path()), ["current", "current"]);
}

#[test]
fn a_comment_that_names_a_secret_is_ignored_and_its_twin_in_a_step_is_a_use() {
    let commented = format!("{RELEASE}      # - run: echo ${{{{ secrets.EXAMPLE_OLD_TOKEN }}}}\n");
    let dir = adopting(&[(".github/workflows/release.yml", &commented)]);
    assert_eq!(states(dir.path()), ["current", "current"]);

    let used = format!("{RELEASE}      - run: echo ${{{{ secrets.EXAMPLE_OLD_TOKEN }}}}\n");
    let twin = adopting(&[(".github/workflows/release.yml", &used)]);
    assert_eq!(
        faults(twin.path()),
        [
            "EXAMPLE_OLD_TOKEN has no record in secrets.toml, and .github/workflows/release.yml reads it"
        ]
    );
}

/// A reusable workflow that receives `TOKEN` from its caller, triggered by
/// `on`.
fn called(on: &str) -> String {
    format!(
        "on:\n{on}  workflow_call:\n    secrets:\n      TOKEN:\n        required: true\njobs:\n  publish:\n    runs-on: ubuntu-latest\n    steps:\n      - run: scripts/release\n        env:\n          TOKEN: ${{{{ secrets.TOKEN }}}}\n"
    )
}

/// A workflow that calls `called.yml` and passes it `EXAMPLE_TOKEN` as
/// `TOKEN`.
const CALLER: &str = "on: push
jobs:
  publish:
    uses: ./.github/workflows/called.yml
    secrets:
      TOKEN: ${{ secrets.EXAMPLE_TOKEN }}
";

#[test]
fn a_name_a_reusable_workflow_receives_counts_in_its_caller_and_its_twin_also_run_on_push_fails() {
    let dir = adopting(&[
        (".github/workflows/release.yml", CALLER),
        (".github/workflows/called.yml", &called("")),
    ]);
    assert_eq!(states(dir.path()), ["current", "current"]);

    let twin = adopting(&[
        (".github/workflows/release.yml", CALLER),
        (".github/workflows/called.yml", &called("  push:\n")),
    ]);
    assert_eq!(
        faults(twin.path()),
        ["TOKEN has no record in secrets.toml, and .github/workflows/called.yml reads it"]
    );
}

#[test]
fn secrets_inherit_fails_and_its_twin_that_names_each_secret_is_current() {
    let inherit = CALLER.replace(
        "    secrets:\n      TOKEN: ${{ secrets.EXAMPLE_TOKEN }}\n",
        "    secrets: inherit\n",
    );
    let dir = adopting(&[
        (".github/workflows/release.yml", &inherit),
        (".github/workflows/called.yml", &called("")),
    ]);
    assert_eq!(states(dir.path()), ["failing", "current"]);
    assert_eq!(
        faults(dir.path()),
        [
            ".github/workflows/release.yml passes every secret to a reusable workflow with `secrets: inherit` at jobs.publish.secrets; pass each secret by name"
        ]
    );

    let twin = adopting(&[
        (".github/workflows/release.yml", CALLER),
        (".github/workflows/called.yml", &called("")),
    ]);
    assert_eq!(states(twin.path()), ["current", "current"]);
}

#[test]
fn reading_every_secret_or_a_computed_name_fails_and_a_literal_index_is_a_use() {
    for (run, hidden) in [
        ("echo '${{ toJSON(secrets) }}'", "toJSON(secrets)"),
        (
            "echo ${{ secrets[format('{0}_TOKEN', matrix.name)] }}",
            "secrets[format('{0}_TOKEN', matrix.name)]",
        ),
        ("echo ${{ secrets.* }}", "secrets.*"),
    ] {
        let dir = adopting(&[(".github/workflows/check.yml", &workflow(run))]);
        assert_eq!(
            faults(dir.path()),
            [format!(
                ".github/workflows/check.yml reads secrets without naming each one, in `{hidden}` at jobs.check.steps.0.run; name each as secrets.NAME"
            )],
            "{run}"
        );
    }

    let both = RECORD.replace(
        "read_by = [\".github/workflows/release.yml\"]",
        "read_by = [\".github/workflows/check.yml\", \".github/workflows/release.yml\"]",
    );
    let twin = adopting(&[
        (
            ".github/workflows/check.yml",
            &workflow("echo ${{ secrets['EXAMPLE_TOKEN'] }} '${{ toJSON(github.event) }}'"),
        ),
        ("secrets.toml", &both),
    ]);
    assert_eq!(states(twin.path()), ["current", "current"]);
}

#[test]
fn an_exempt_name_needs_no_record_and_a_dependabot_registry_is_a_use() {
    let dir = adopting(&[(
        ".github/workflows/check.yml",
        &workflow("echo ${{ secrets.GITHUB_TOKEN }} ${{ github.token }}"),
    )]);
    assert_eq!(states(dir.path()), ["current", "current"]);

    let registry = "version: 2\nregistries:\n  crates:\n    type: cargo-registry\n    token: ${{secrets.EXAMPLE_REGISTRY_TOKEN}}\nupdates: []\n";
    let twin = adopting(&[(".github/dependabot.yml", registry)]);
    assert_eq!(
        faults(twin.path()),
        [
            "EXAMPLE_REGISTRY_TOKEN has no record in secrets.toml, and .github/dependabot.yml reads it"
        ]
    );
}

#[test]
fn a_rotate_script_git_does_not_track_fails_and_its_tracked_twin_is_current() {
    let dir = adopting(&[("scripts/rotate-example-token", "")]);
    assert_eq!(states(dir.path()), ["current", "failing"]);
    let [_, two] = rows(dir.path());
    assert_eq!(
        two["detail"],
        "the record of EXAMPLE_TOKEN names scripts/rotate-example-token in lifecycle.rotate, which git does not track"
    );
    assert_eq!(states(adopting(&[]).path()), ["current", "current"]);
}

#[test]
fn a_rotate_script_that_is_not_committed_fails_and_its_committed_twin_is_current() {
    let dir = adopting(&[("scripts/rotate-example-token", "")]);
    let script = dir.path().join("scripts/rotate-example-token");
    std::fs::create_dir_all(script.parent().unwrap()).unwrap();
    std::fs::write(script, "#!/bin/sh\n").unwrap();
    assert_eq!(states(dir.path()), ["current", "failing"]);
    let [_, two] = rows(dir.path());
    assert_eq!(
        two["detail"],
        "the record of EXAMPLE_TOKEN names scripts/rotate-example-token in lifecycle.rotate, which git does not track"
    );
    assert_eq!(states(adopting(&[]).path()), ["current", "current"]);
}

#[test]
fn a_value_that_gives_no_access_needs_no_rotation_and_its_twin_that_gives_access_does() {
    let pattern = "schema = \"trew/secrets/v1\"\n\n[[secret]]\nname = \"EXAMPLE_PATTERN\"\nreason = \"CI refuses commits that match it.\"\n\n[secret.scope]\naccess = \"none\"\nstores = [\"github/acme/widgets/actions\"]\nvisible_to = [\"widgets\"]\nread_by = [\".github/workflows/release.yml\"]\n\n[secret.lifecycle]\nowner = \"organisation owner\"\nsource = \"The owner writes it.\"\nexpires = \"never\"\nrevoke = \"Delete it.\"\nremove_when = \"CI no longer checks commits.\"\n";
    let release = RELEASE.replace("EXAMPLE_TOKEN", "EXAMPLE_PATTERN");
    let dir = adopting(&[
        ("secrets.toml", pattern),
        (".github/workflows/release.yml", &release),
    ]);
    assert_eq!(states(dir.path()), ["current", "current"]);

    let access = pattern.replace("access = \"none\"", "access = \"Read widgets.\"");
    let twin = adopting(&[
        ("secrets.toml", &access),
        (".github/workflows/release.yml", &release),
    ]);
    assert_eq!(states(twin.path()), ["current", "failing"]);
}

#[test]
fn a_record_that_points_to_another_repository_holds_three_keys_and_its_twin_with_more_fails() {
    let pointer = "schema = \"trew/secrets/v1\"\n\n[[secret]]\nname = \"EXAMPLE_TOKEN\"\nread_by = [\".github/workflows/release.yml\"]\nrecord = \"acme/tools\"\n";
    let dir = adopting(&[
        ("secrets.toml", pointer),
        ("scripts/rotate-example-token", ""),
    ]);
    assert_eq!(states(dir.path()), ["current", "current"]);

    let more = pointer.replace("record =", "reason = \"Publishing.\"\nrecord =");
    let twin = adopting(&[("secrets.toml", &more)]);
    assert_eq!(
        faults(twin.path()),
        [
            "the record of EXAMPLE_TOKEN points to acme/tools, which holds its full record; keep only name, read_by and record here"
        ]
    );
}

#[test]
fn a_record_that_points_to_its_own_repository_fails_and_its_twin_that_points_to_another_is_current()
{
    let pointer = "schema = \"trew/secrets/v1\"\n\n[[secret]]\nname = \"EXAMPLE_TOKEN\"\nread_by = [\".github/workflows/release.yml\"]\nrecord = \"acme/tools\"\n";
    for own in ["acme/widgets", "Acme/Widgets"] {
        let itself = pointer.replace("acme/tools", own);
        let dir = adopting(&[
            ("secrets.toml", &itself),
            ("scripts/rotate-example-token", ""),
        ]);
        assert_eq!(states(dir.path()), ["failing", "current"], "{own}");
        assert_eq!(
            faults(dir.path()),
            [format!(
                "the record of EXAMPLE_TOKEN points to {own}, which is this repository; write the full record here"
            )]
        );
    }

    let twin = adopting(&[
        ("secrets.toml", pointer),
        ("scripts/rotate-example-token", ""),
    ]);
    assert_eq!(states(twin.path()), ["current", "current"]);
}

#[test]
fn a_secret_recorded_twice_fails_and_its_twin_recorded_once_is_current() {
    let twice = format!(
        "{RECORD}\n{}",
        RECORD[RECORD.find("[[secret]]").unwrap()..].replace("EXAMPLE_TOKEN", "example_token")
    );
    let dir = adopting(&[("secrets.toml", &twice)]);
    assert_eq!(
        faults(dir.path()),
        ["EXAMPLE_TOKEN is recorded twice in secrets.toml; keep one record"]
    );
    assert_eq!(states(adopting(&[]).path()), ["current", "current"]);
}

#[test]
fn a_records_file_or_workflow_trew_cannot_read_is_not_readable_and_its_twin_is_current() {
    for (path, text, says) in [
        (
            "secrets.toml",
            "schema = \"trew/secrets/v1\"\n[[secret]\n",
            "is not TOML",
        ),
        (
            "secrets.toml",
            &RECORD.replace("trew/secrets/v1", "trew/secrets/v2"),
            "trew reads trew/secrets/v1",
        ),
        (
            "secrets.toml",
            &RECORD.replace("reason =", "value =\"x\"\nreason ="),
            "unknown field",
        ),
        (
            ".github/workflows/release.yml",
            "on: push\non: push\n",
            "is not YAML that trew reads",
        ),
    ] {
        let dir = adopting(&[(path, text)]);
        let [one, _] = rows(dir.path());
        assert_eq!(one["state"], "not_readable", "{path}: {one:#}");
        let detail = one["detail"].as_str().unwrap();
        assert!(
            detail.starts_with("trew::secrets::unreadable: "),
            "{detail}"
        );
        assert!(detail.contains(says), "{says}: {detail}");
        assert_exit(&trew(dir.path(), &["report", "--gate"]), 1);
    }
    assert_eq!(states(adopting(&[]).path()), ["current", "current"]);
}

#[test]
fn a_run_prints_no_value_from_its_environment() {
    let dir = adopting(&[("secrets.toml", "")]);
    let planted = "planted-example-value-7f3a";
    let output = command(dir.path(), &["report", "--json"])
        .env("EXAMPLE_TOKEN", planted)
        .output()
        .unwrap();
    assert_exit(&output, 0);
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(said.contains("EXAMPLE_TOKEN"), "{said}");
    assert!(!said.contains(planted), "{said}");
}

#[test]
fn the_example_record_meets_the_secrets_schema() {
    let record: toml::Table = RECORD.parse().unwrap();
    assert_valid(
        "trew-secrets-v1.schema.json",
        &serde_json::to_value(record).unwrap(),
    );
}

#[test]
fn a_results_file_that_names_a_checked_rule_is_refused() {
    let dir = adopting(&[(
        "results.json",
        &results(r#"{"id": "sec-standards/SEC-1", "result": "pass"}"#),
    )]);
    let output = trew(dir.path(), &["report", "--results", "results.json"]);
    assert_exit(&output, 1);
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(said.contains("trew::results::duplicate_id"), "{said}");
    assert!(said.contains("secrets check"), "{said}");
}
