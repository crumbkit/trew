//! Dependabot checks, which a standard's index declares and `trew report`
//! judges itself. The made-up `deps-standards` binds DEP-2 to DEP-4, which
//! its index checks as `ecosystems`, `version-updates` (weekly, 7 days) and
//! `security-updates`, against three ecosystems. Each failing state has a
//! passing twin, and each refusal an admitted one.

use std::path::Path;

use serde_json::{Value, json};

use crate::limits::printed;
use crate::support::{HEAD, assert_exit, golden, repository, results, trew};

/// The index of `deps-standards`, version 4.
const INDEX: &str = "schema = \"trew/index/v4\"
standard = \"deps-standards\"
source = \"acme/deps-standards\"
commit = \"1111111111111111111111111111111111111111\"
groups_commit = \"2222222222222222222222222222222222222222\"

[groups]
\"dependencies\" = \"Dependencies and pins\"

[rules]
\"DEP-2\" = { group = \"dependencies\", profile = \"repo\" }
\"DEP-3\" = { group = \"dependencies\", profile = \"repo\" }
\"DEP-4\" = { group = \"dependencies\", profile = \"repo\" }

[[dependabot]]
rule = \"DEP-2\"
check = \"ecosystems\"

[[dependabot]]
rule = \"DEP-3\"
check = \"version-updates\"
interval = \"weekly\"
cooldown_days = 7

[[dependabot]]
rule = \"DEP-4\"
check = \"security-updates\"

[[ecosystem]]
name = \"cargo\"
files = [\"Cargo.toml\", \"Cargo.lock\"]
roots = [\"Cargo.lock\"]
security = true

[[ecosystem]]
name = \"docker\"
files = [\"Dockerfile\", \"*.Dockerfile\"]
security = false

[[ecosystem]]
name = \"github-actions\"
files = [\"/.github/workflows/*.yml\", \"action.yml\"]
security = true
";

/// The map, which binds DEP-2 to DEP-4.
const MAP: &str = "schema = \"deps-standards/adoption/v1\"
[[binding]]
rule = \"DEP-2\"
[[binding]]
rule = \"DEP-3\"
[[binding]]
rule = \"DEP-4\"
";

/// One entry of `.github/dependabot.yml` for `ecosystem` in `directory`,
/// with `security` groups or none.
fn entry(ecosystem: &str, directory: &str, security: bool) -> String {
    let mut text = format!(
        "  - package-ecosystem: {ecosystem}\n    directory: {directory}\n    schedule:\n      interval: weekly\n    cooldown:\n      default-days: 7\n    groups:\n      {ecosystem}:\n        patterns: [\"*\"]\n"
    );
    if security {
        text.push_str(&format!(
            "      {ecosystem}-security:\n        applies-to: security-updates\n        patterns: [\"*\"]\n"
        ));
    }
    text
}

/// A `.github/dependabot.yml` of `entries`.
fn config(entries: &[String]) -> String {
    format!("version: 2\nupdates:\n{}", entries.concat())
}

/// The config that meets every check for [`files`].
fn meeting() -> String {
    config(&[
        entry("cargo", "/", true),
        entry("github-actions", "/", true),
    ])
}

/// Writes a repository that adopts the map, holds a Rust workspace and a
/// workflow, and has each of `extra` added or replaced.
fn adopting(extra: &[(&str, &str)]) -> tempfile::TempDir {
    let standards = format!(
        "{HEAD}[[adopt]]\nfile = \"deps-standards.toml\"\nindex = \"standards/deps-standards.toml\"\n"
    );
    let meeting = meeting();
    let mut files: Vec<(&str, &str)> = vec![
        ("standards.toml", &standards),
        ("deps-standards.toml", MAP),
        ("standards/deps-standards.toml", INDEX),
        ("Cargo.toml", "[workspace]\n"),
        ("Cargo.lock", "version = 4\n"),
        ("crates/app/Cargo.toml", "[package]\n"),
        (".github/workflows/ci.yml", "on: push\n"),
        (".github/dependabot.yml", &meeting),
    ];
    for (path, text) in extra {
        files.retain(|(kept, _)| kept != path);
        files.push((path, text));
    }
    repository(&files)
}

/// Returns the printed rows of DEP-2, DEP-3 and DEP-4 in `dir`.
fn rows(dir: &Path) -> [Value; 3] {
    ["DEP-2", "DEP-3", "DEP-4"].map(|id| printed(dir, &format!("deps-standards/{id}")))
}

/// Returns the states of DEP-2, DEP-3 and DEP-4 in `dir`.
fn states(dir: &Path) -> [String; 3] {
    rows(dir).map(|row| row["state"].as_str().unwrap().to_owned())
}

#[test]
fn a_config_with_every_implied_entry_weekly_and_grouped_is_current() {
    let dir = adopting(&[]);
    assert_eq!(states(dir.path()), ["current", "current", "current"]);
    for row in rows(dir.path()) {
        assert_eq!(row["detail"], "", "{row:#}");
    }
}

#[test]
fn a_repository_without_a_config_or_an_implied_file_is_current_and_its_twin_with_one_fails() {
    let dir = repository(&[
        (
            "standards.toml",
            &format!(
                "{HEAD}[[adopt]]\nfile = \"deps-standards.toml\"\nindex = \"standards/deps-standards.toml\"\n"
            ),
        ),
        ("deps-standards.toml", MAP),
        ("standards/deps-standards.toml", INDEX),
    ]);
    assert_eq!(states(dir.path()), ["current", "current", "current"]);

    let twin = adopting(&[(".github/dependabot.yml", "")]);
    std::fs::remove_file(twin.path().join(".github/dependabot.yml")).unwrap();
    let [two, three, four] = rows(twin.path());
    assert_eq!(two["state"], "failing", "{two:#}");
    assert!(
        two["detail"]
            .as_str()
            .unwrap()
            .starts_with(".github/dependabot.yml does not exist"),
        "{two:#}"
    );
    assert_eq!(
        two["lines"],
        json!([
            "cargo has no entry for /, which Cargo.lock implies",
            "github-actions has no entry for /, which .github/workflows/ci.yml implies"
        ])
    );
    assert_eq!(
        (&three["state"], &four["state"]),
        (&json!("current"), &json!("current"))
    );
}

#[test]
fn a_dockerfile_without_an_entry_fails_naming_its_folder_and_its_twin_with_one_is_current() {
    let dir = adopting(&[("deploy/web/Dockerfile", "FROM scratch\n")]);
    let output = trew(dir.path(), &["report"]);
    assert_exit(&output, 0);
    golden(
        "tests/golden/dependabot/missing-ecosystem.txt",
        &String::from_utf8(output.stdout).unwrap(),
    );
    let [two, _, _] = rows(dir.path());
    assert_eq!(two["state"], "failing");
    assert_eq!(
        two["detail"],
        "docker has no entry for /deploy/web, which deploy/web/Dockerfile implies"
    );
    let gate = trew(dir.path(), &["report", "--gate"]);
    assert_exit(&gate, 1);

    let globbed = config(&[
        entry("cargo", "/", true),
        entry("github-actions", "/", true),
        entry("docker", "/", false).replace("directory: /", "directories: [\"/deploy/*\"]"),
    ]);
    let twin = adopting(&[
        ("deploy/web/Dockerfile", "FROM scratch\n"),
        (".github/dependabot.yml", &globbed),
    ]);
    assert_eq!(states(twin.path()), ["current", "current", "current"]);
}

#[test]
fn an_exception_leaves_its_paths_out_and_its_twin_without_it_fails() {
    let map = format!(
        "{MAP}[[exception]]\nrule = \"DEP-2\"\npaths = [\"tests/fixtures\"]\nreason = \"Nothing builds the fixtures.\"\n"
    );
    let dir = adopting(&[
        ("tests/fixtures/old/Dockerfile", "FROM scratch\n"),
        ("deps-standards.toml", &map),
    ]);
    assert_eq!(states(dir.path())[0], "current");

    let twin = adopting(&[("tests/fixtures/old/Dockerfile", "FROM scratch\n")]);
    assert_eq!(states(twin.path())[0], "failing");

    let reasonless = map.replace("reason = \"Nothing builds the fixtures.\"\n", "");
    let refused = adopting(&[("deps-standards.toml", &reasonless)]);
    let output = trew(refused.path(), &["validate"]);
    assert_exit(&output, 1);
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(said.contains("without a reason"), "{said}");
}

#[test]
fn an_entry_that_is_monthly_without_a_cooldown_or_group_fails_and_its_twin_is_current() {
    let monthly = meeting().replacen("interval: weekly", "interval: monthly", 1);
    let bare = monthly.replacen("    cooldown:\n      default-days: 7\n", "", 1);
    let dir = adopting(&[(".github/dependabot.yml", &bare)]);
    let output = trew(dir.path(), &["report"]);
    assert_exit(&output, 0);
    golden(
        "tests/golden/dependabot/version-updates.txt",
        &String::from_utf8(output.stdout).unwrap(),
    );
    let [_, three, _] = rows(dir.path());
    assert_eq!(three["state"], "failing");
    assert_eq!(
        three["detail"],
        "the cargo entry for / checks monthly, not weekly"
    );
    assert_eq!(
        three["lines"],
        json!(["the cargo entry for / sets no cooldown.default-days, and it must be 7"])
    );

    let ungrouped = meeting().replacen("      cargo:\n        patterns: [\"*\"]\n", "", 1);
    let grouped = adopting(&[(".github/dependabot.yml", &ungrouped)]);
    let [_, three, _] = rows(grouped.path());
    assert_eq!(
        three["detail"],
        "the cargo entry for / has 0 version groups, and it needs exactly one, whose patterns are [\"*\"]"
    );
    assert_eq!(states(adopting(&[]).path())[1], "current");
}

#[test]
fn a_security_ecosystem_without_its_group_fails_and_docker_needs_none() {
    let config = config(&[
        entry("cargo", "/", false),
        entry("github-actions", "/", true),
        entry("docker", "/deploy", false),
    ]);
    let dir = adopting(&[
        (".github/dependabot.yml", &config),
        ("deploy/Dockerfile", "FROM scratch\n"),
    ]);
    let [two, three, four] = rows(dir.path());
    assert_eq!(
        (&two["state"], &three["state"]),
        (&json!("current"), &json!("current"))
    );
    assert_eq!(four["state"], "failing");
    assert_eq!(
        four["detail"],
        "the cargo entry for / has 0 groups with applies-to: security-updates and patterns [\"*\"], not 1"
    );
}

#[test]
fn a_config_that_is_not_yaml_trew_reads_is_not_readable_and_its_twin_is_current() {
    for (config, says) in [
        ("version: 2\nupdates: []\nupdates: []\n", "duplicate"),
        (
            "version: 2\nupdates:\n\t- package-ecosystem: cargo\n",
            "tab",
        ),
        (
            "version: 2\nupdates:\n  - package-ecosystem: cargo\n    directories: /\n",
            "",
        ),
    ] {
        let dir = adopting(&[(".github/dependabot.yml", config)]);
        for row in rows(dir.path()) {
            assert_eq!(row["state"], "not_readable", "{row:#}");
            let detail = row["detail"].as_str().unwrap();
            assert!(
                detail.starts_with("trew::dependabot::unreadable: .github/dependabot.yml is not a Dependabot file that trew reads"),
                "{detail}"
            );
            assert!(detail.contains(says), "{detail}");
        }
        let gate = trew(dir.path(), &["report", "--gate"]);
        assert_exit(&gate, 1);
    }
    assert_eq!(
        states(adopting(&[]).path()),
        ["current", "current", "current"]
    );
}

#[test]
fn a_directories_glob_trew_does_not_read_makes_only_the_ecosystems_check_not_readable() {
    let config = meeting().replacen("directory: /", "directories: [\"/{a,b}\"]", 1);
    let dir = adopting(&[(".github/dependabot.yml", &config)]);
    let [two, three, four] = rows(dir.path());
    assert_eq!(two["state"], "not_readable");
    assert!(
        two["detail"]
            .as_str()
            .unwrap()
            .contains("uses glob syntax that trew does not read"),
        "{two:#}"
    );
    assert_eq!(
        (&three["state"], &four["state"]),
        (&json!("current"), &json!("current"))
    );
}

#[test]
fn the_standards_template_meets_the_version_and_security_checks() {
    let template = include_str!("../fixtures/dependabot/template.yml");
    let dir = adopting(&[
        (".github/dependabot.yml", template),
        ("ui/package.json", "{}\n"),
        ("ui/package-lock.json", "{}\n"),
        ("deploy/api/Dockerfile", "FROM scratch\n"),
    ]);
    let [_, three, four] = rows(dir.path());
    assert_eq!(
        (&three["state"], &four["state"]),
        (&json!("current"), &json!("current"))
    );
}

#[test]
fn a_results_file_that_names_a_checked_rule_is_refused() {
    let dir = adopting(&[(
        "results.json",
        &results(r#"{"id": "deps-standards/DEP-2", "result": "pass"}"#),
    )]);
    let output = trew(dir.path(), &["report", "--results", "results.json"]);
    assert_exit(&output, 1);
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(said.contains("trew::results::duplicate_id"), "{said}");
    assert!(said.contains("Dependabot check"), "{said}");
}
