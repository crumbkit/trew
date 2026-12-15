use std::collections::BTreeSet;
use std::path::Path;

use super::config::parse;
use super::glob::{check_file_pattern, matches_directory, matches_name, normal};
use super::implied::implied;
use super::{CheckKind, Dependabot, DependabotEntry, EcosystemEntry, check_ecosystems};

/// Returns the ecosystem `name` implied by `files`, with `roots`, `unless`
/// and `security`.
fn ecosystem(name: &str, files: &[&str], roots: &[&str], unless: &[&str]) -> EcosystemEntry {
    let owned = |list: &[&str]| list.iter().map(|item| (*item).to_owned()).collect();
    EcosystemEntry {
        name: name.to_owned(),
        files: owned(files),
        roots: owned(roots),
        unless: owned(unless),
        security: true,
    }
}

/// Returns the ecosystems the tests share.
fn ecosystems() -> Vec<EcosystemEntry> {
    vec![
        ecosystem("cargo", &["Cargo.toml", "Cargo.lock"], &["Cargo.lock"], &[]),
        ecosystem("docker", &["Dockerfile", "*.Dockerfile"], &[], &[]),
        ecosystem(
            "github-actions",
            &["/.github/workflows/*.yml", "action.yml"],
            &[],
            &[],
        ),
        ecosystem(
            "pip",
            &["pyproject.toml", "requirements*.txt"],
            &[],
            &["uv.lock"],
        ),
        ecosystem("uv", &["uv.lock"], &[], &[]),
    ]
}

/// Returns each `<ecosystem> <folder>` that `files` imply.
fn implied_by(files: &[&str]) -> Vec<String> {
    let files: BTreeSet<String> = files.iter().map(|file| (*file).to_owned()).collect();
    implied(&files, &ecosystems())
        .into_keys()
        .map(|(ecosystem, folder)| format!("{ecosystem} {folder}"))
        .collect()
}

#[test]
fn a_file_implies_its_ecosystem_in_the_nearest_folder_that_holds_a_root_file() {
    assert_eq!(
        implied_by(&[
            "Cargo.lock",
            "Cargo.toml",
            "crates/one/Cargo.toml",
            "tools/xtask/Cargo.toml",
            "tools/xtask/Cargo.lock",
        ]),
        ["cargo /", "cargo /tools/xtask"]
    );
}

#[test]
fn without_a_root_file_a_file_implies_its_own_folder() {
    assert_eq!(
        implied_by(&[
            "crates/one/Cargo.toml",
            "deploy/web/Dockerfile",
            "app.Dockerfile"
        ]),
        ["cargo /crates/one", "docker /", "docker /deploy/web"]
    );
}

#[test]
fn a_rooted_pattern_implies_the_root_and_matches_only_from_the_root() {
    assert_eq!(
        implied_by(&[".github/workflows/ci.yml", "sub/.github/workflows/ci.yml"]),
        ["github-actions /"]
    );
    assert_eq!(
        implied_by(&["actions/setup/action.yml"]),
        ["github-actions /actions/setup"]
    );
}

#[test]
fn an_unless_file_beside_a_file_stops_it_implying_its_ecosystem() {
    assert_eq!(
        implied_by(&["pyproject.toml", "uv.lock", "tools/requirements-dev.txt"]),
        ["pip /tools", "uv /"]
    );
}

#[test]
fn a_name_pattern_matches_star_within_a_name_only() {
    assert!(matches_name("*.Dockerfile", "web.Dockerfile"));
    assert!(matches_name("requirements*.txt", "requirements.txt"));
    assert!(matches_name("Dockerfile.*", "Dockerfile.dev"));
    assert!(matches_name("a*b*c", "abc"));
    assert!(!matches_name("*.Dockerfile", "Dockerfile"));
    assert!(!matches_name("a*b*c", "acb"));
    assert!(!matches_name("Cargo.toml", "Cargo.tom"));
}

#[test]
fn a_directories_glob_matches_star_in_a_name_and_double_star_across_folders() {
    for (pattern, folder, expected) in [
        ("/", "/", true),
        ("/deploy/*", "/deploy/web", true),
        ("/deploy/*", "/deploy", false),
        ("/deploy/*", "/deploy/web/api", false),
        ("/**", "/", true),
        ("/**", "/a/b/c", true),
        ("/apps/**/web", "/apps/web", true),
        ("/apps/**/web", "/apps/one/two/web", true),
        ("apps/web/", "/apps/web", true),
    ] {
        assert_eq!(
            matches_directory(pattern, folder).unwrap(),
            expected,
            "{pattern} {folder}"
        );
    }
}

#[test]
fn a_directories_glob_with_syntax_trew_does_not_read_is_refused() {
    for pattern in ["/app?", "/[ab]", "/{a,b}", "/!a"] {
        let refused = matches_directory(pattern, "/a").unwrap_err();
        assert!(refused.contains("does not read"), "{pattern}: {refused}");
    }
}

#[test]
fn a_directory_is_compared_as_slash_and_its_names() {
    assert_eq!(normal("/"), "/");
    assert_eq!(normal(""), "/");
    assert_eq!(normal("ui/"), "/ui");
    assert_eq!(normal("/./ui//web/"), "/ui/web");
}

#[test]
fn a_file_pattern_is_a_name_or_a_rooted_path_with_star_as_its_only_glob() {
    for pattern in ["Cargo.toml", "*.tf", "/.github/workflows/*.yml"] {
        check_file_pattern(pattern).unwrap();
    }
    for pattern in ["a/b.toml", "/a/../b", "/a//b", "**/x", "a?.toml", "[ab]"] {
        assert!(check_file_pattern(pattern).is_err(), "{pattern}");
    }
}

#[test]
fn the_ecosystem_list_refuses_a_name_twice_no_files_and_a_root_with_a_folder() {
    check_ecosystems(&ecosystems()).unwrap();
    let mut twice = ecosystems();
    twice.push(ecosystem("cargo", &["Cargo.toml"], &[], &[]));
    assert!(
        check_ecosystems(&twice)
            .unwrap_err()
            .contains("listed twice")
    );
    let empty = vec![ecosystem("cargo", &[], &[], &[])];
    assert!(check_ecosystems(&empty).unwrap_err().contains("no files"));
    let rooted = vec![ecosystem("cargo", &["Cargo.toml"], &["a/Cargo.lock"], &[])];
    assert!(
        check_ecosystems(&rooted)
            .unwrap_err()
            .contains("one file name")
    );
}

/// Returns the check of `kind` of the rule R-1, with `interval` and
/// `cooldown_days`.
fn check(
    kind: CheckKind,
    interval: Option<&str>,
    cooldown_days: Option<u32>,
) -> Result<Dependabot, String> {
    let entry = DependabotEntry {
        rule: "R-1".to_owned(),
        check: kind,
        interval: interval.map(str::to_owned),
        cooldown_days,
    };
    Dependabot::from_entry(&entry, &ecosystems(), Path::new(""))
}

#[test]
fn only_a_version_updates_check_takes_an_interval_and_a_cooldown_and_needs_both() {
    check(CheckKind::VersionUpdates, Some("weekly"), Some(7)).unwrap();
    check(CheckKind::Ecosystems, None, None).unwrap();
    check(CheckKind::SecurityUpdates, None, None).unwrap();
    assert!(check(CheckKind::VersionUpdates, Some("weekly"), None).is_err());
    assert!(check(CheckKind::VersionUpdates, Some("weekly"), Some(0)).is_err());
    assert!(check(CheckKind::Ecosystems, Some("weekly"), None).is_err());
}

#[test]
fn an_exception_path_is_a_plain_path_named_once() {
    let mut ecosystems = check(CheckKind::Ecosystems, None, None).unwrap();
    ecosystems.leave_out("tests/fixtures", "Inputs.").unwrap();
    assert!(ecosystems.is_left_out(Path::new("tests/fixtures/a/Cargo.toml")));
    assert!(!ecosystems.is_left_out(Path::new("tests/fixtures-b/Cargo.toml")));
    assert!(
        ecosystems
            .leave_out("tests/fixtures", "Again.")
            .unwrap_err()
            .contains("twice")
    );
    assert!(ecosystems.leave_out("../x", "Out.").is_err());
}

/// The standards template, less its comments.
const TEMPLATE: &str = "version: 2
updates:
  - package-ecosystem: cargo
    directory: /
    schedule:
      interval: weekly
    cooldown:
      default-days: 7
    groups:
      cargo:
        patterns: [\"*\"]
      cargo-security:
        applies-to: security-updates
        patterns: [\"*\"]
  - package-ecosystem: docker
    directories: [\"/\", \"/deploy/*\"]
    schedule:
      interval: weekly
    cooldown:
      default-days: 7
    groups:
      docker:
        patterns: [\"*\"]
";

#[test]
fn the_template_is_read_with_its_entries_groups_and_directories() {
    let config = parse(TEMPLATE).unwrap();
    let [cargo, docker] = config.updates.as_slice() else {
        panic!("{config:?}");
    };
    assert_eq!(cargo.interval(), Some("weekly"));
    assert_eq!(cargo.cooldown_days(), Some(7));
    assert_eq!(
        cargo
            .groups
            .values()
            .filter(|group| group.is_security())
            .count(),
        1
    );
    assert!(docker.covers("/deploy/web").unwrap());
    assert!(!docker.covers("/web").unwrap());
}

#[test]
fn yaml_that_is_not_well_formed_or_repeats_a_key_or_has_a_wrong_type_is_refused() {
    for text in [
        "version: 2\nupdates:\n\t- package-ecosystem: cargo\n",
        "version: 2\nupdates: []\nupdates: []\n",
        "version: 2\nupdates:\n  - package-ecosystem: cargo\n    directories: /\n",
        "version: 2\nupdates:\n  - directory: /\n",
    ] {
        assert!(parse(text).is_err(), "{text}");
    }
}

#[test]
fn keys_trew_does_not_read_are_left_alone() {
    let config = parse(
        "version: 2\nregistries:\n  npm: {type: npm-registry, url: https://example.com}\nupdates:\n  - package-ecosystem: npm\n    directory: /\n    open-pull-requests-limit: 5\n",
    )
    .unwrap();
    assert_eq!(config.updates.len(), 1);
}
