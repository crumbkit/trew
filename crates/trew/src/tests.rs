use std::fs;
use std::process::Command;

use tempfile::tempdir;

use crate::eval::glob_match;
use crate::{RepoSource, Spec, Verdict, evaluate_matrix, evaluate_repo};

#[test]
fn evaluates_toml_cargo_lock_baseline_file_glob_and_waivers() {
    let dir = tempdir().unwrap();
    fs::write(
        dir.path().join("Cargo.toml"),
        r#"
[workspace.lints.rust]
unsafe_code = "forbid"

[workspace.lints.clippy]
unwrap_used = "deny"
expect_used = "warn"
"#,
    )
    .unwrap();
    fs::write(
        dir.path().join("Cargo.lock"),
        r#"
[[package]]
name = "crumbkit"
version = "0.10.0"

[[package]]
name = "chrono"
version = "0.4.39"
"#,
    )
    .unwrap();
    fs::write(
        dir.path().join("rust-toolchain.toml"),
        "[toolchain]\nchannel = \"1.101.0\"\n",
    )
    .unwrap();
    fs::write(
        dir.path().join(".trew-waivers.toml"),
        "[[waiver]]\nfact = \"rust/no-chrono\"\nreason = \"legacy transitive dep\"\n",
    )
    .unwrap();
    fs::create_dir_all(dir.path().join("tests/golden")).unwrap();
    fs::write(dir.path().join("tests/golden/a.txt"), "hello").unwrap();

    let spec = Spec::parse(
        r#"
name = "test"

[baselines.lints]
unwrap_used = ["warn", "deny"]
expect_used = ["warn", "deny"]
panic = ["warn", "deny"]

[[fact]]
id = "rust/unsafe"
applies = { file_exists = "Cargo.toml" }
check = { kind = "toml_key", file = "Cargo.toml", key = "workspace.lints.rust.unsafe_code", equals = "forbid" }

[[fact]]
id = "rust/toolchain"
applies = { file_exists = "Cargo.toml" }
check = { kind = "toml_key", file = "rust-toolchain.toml", key = "toolchain.channel", exact_version_pin = true }

[[fact]]
id = "rust/no-chrono"
applies = { file_exists = "Cargo.toml" }
check = { kind = "cargo_lock", absent = ["chrono", "time"] }

[[fact]]
id = "rust/crumbkit-min"
applies = { cargo_lock_has = "crumbkit" }
check = { kind = "cargo_lock", package = "crumbkit", min_version = "0.11.0" }

[[fact]]
id = "rust/lint-baseline"
applies = { file_exists = "Cargo.toml" }
check = { kind = "baseline_toml", file = "Cargo.toml", table = "workspace.lints.clippy", baseline = "lints" }

[[fact]]
id = "repo/goldens"
check = { kind = "glob_count", pattern = "**/golden/**", max = 0 }

[[fact]]
id = "ts/strict"
applies = { file_exists = "tsconfig.json" }
check = { kind = "json_key", file = "tsconfig.json", key = "compilerOptions.strict", equals = true }
"#,
    )
    .unwrap();

    let source = RepoSource::from_fs(dir.path()).unwrap().with_name("sample");
    let report = evaluate_repo(&spec, &source).unwrap();

    assert_eq!(report.passed, 2);
    assert_eq!(report.waived, 1);
    assert_eq!(report.failed, 3);
    assert_eq!(report.not_applicable, 1);

    let verdict_of = |id: &str| report.facts.iter().find(|f| f.id == id).unwrap().verdict;
    assert_eq!(verdict_of("rust/unsafe"), Verdict::Pass);
    assert_eq!(verdict_of("rust/toolchain"), Verdict::Pass);
    assert_eq!(verdict_of("rust/no-chrono"), Verdict::Waived);
    assert_eq!(verdict_of("rust/crumbkit-min"), Verdict::Fail);
    assert_eq!(verdict_of("rust/lint-baseline"), Verdict::Fail);
    assert_eq!(verdict_of("repo/goldens"), Verdict::Fail);
    assert_eq!(verdict_of("ts/strict"), Verdict::NotApplicable);
}

#[test]
fn reads_facts_from_git_ref_without_touching_working_tree() {
    let dir = tempdir().unwrap();
    let run_git = |args: &[&str]| {
        let out = Command::new("git")
            .arg("-C")
            .arg(dir.path())
            .args(args)
            .env("GIT_AUTHOR_NAME", "Test")
            .env("GIT_AUTHOR_EMAIL", "test@example.com")
            .env("GIT_COMMITTER_NAME", "Test")
            .env("GIT_COMMITTER_EMAIL", "test@example.com")
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}: {:?}", out);
    };

    run_git(&["init", "-q"]);
    fs::write(dir.path().join("AGENTS.md"), "short agents guide\n").unwrap();
    run_git(&["add", "AGENTS.md"]);
    run_git(&["commit", "-q", "-m", "initial"]);

    // Dirty the working tree beyond the word limit, while HEAD stays short.
    fs::write(dir.path().join("AGENTS.md"), "word ".repeat(300)).unwrap();

    let spec = Spec::parse(
        r#"
[[fact]]
id = "docs/agents"
check = { kind = "file", path = "AGENTS.md", max_words = 10 }
"#,
    )
    .unwrap();

    let fs_src = RepoSource::from_fs(dir.path()).unwrap().with_name("r");
    let git_src = RepoSource::from_git_ref(dir.path(), "HEAD")
        .unwrap()
        .with_name("r");
    assert_eq!(evaluate_repo(&spec, &fs_src).unwrap().failed, 1);
    assert_eq!(evaluate_repo(&spec, &git_src).unwrap().passed, 1);
}

#[test]
fn central_waiver_applies_by_repo_name_in_matrix() {
    let a = tempdir().unwrap();
    let b = tempdir().unwrap();
    fs::write(a.path().join("crumbkit-standards.toml"), "").unwrap();
    fs::write(b.path().join("crumbkit-standards.toml"), "").unwrap();

    let spec = Spec::parse(
        r#"
[[fact]]
id = "diet/no-maps"
check = { kind = "file", path = "crumbkit-standards.toml", absent = true }

[[waiver]]
repo = "alpha"
fact = "diet/no-maps"
reason = "scheduled for next wave"
"#,
    )
    .unwrap();

    let sources = vec![
        RepoSource::from_fs(a.path()).unwrap().with_name("alpha"),
        RepoSource::from_fs(b.path()).unwrap().with_name("beta"),
    ];
    let matrix = evaluate_matrix(&spec, &sources).unwrap();
    assert_eq!(matrix.repos[0].waived, 1);
    assert_eq!(matrix.repos[1].failed, 1);
}

#[test]
fn glob_match_handles_wildcards_and_double_star() {
    assert!(glob_match("**/tests/standards.rs", "tests/standards.rs"));
    assert!(glob_match(
        "**/tests/standards.rs",
        "crates/mxv/tests/standards.rs"
    ));
    assert!(glob_match("**/golden/**", "a/b/golden/help/foo.txt"));
    assert!(!glob_match("**/golden/**", "a/b/src/main.rs"));
    assert!(glob_match("*.toml", "Cargo.toml"));
    assert!(!glob_match("*.toml", "crates/a/Cargo.toml"));
}

#[test]
fn fs_source_rejects_parent_traversal_and_escaping_symlinks() {
    let outer = tempdir().unwrap();
    let repo = outer.path().join("repo");
    fs::create_dir(&repo).unwrap();
    let secret = outer.path().join("secret.txt");
    fs::write(&secret, "top-secret\n").unwrap();

    #[cfg(unix)]
    std::os::unix::fs::symlink(&secret, repo.join("escape.txt")).unwrap();

    let src = RepoSource::from_fs(&repo).unwrap().with_name("repo");
    assert!(!src.exists("../secret.txt"));
    assert!(src.read_to_string("../secret.txt").is_err());

    #[cfg(unix)]
    {
        assert!(!src.exists("escape.txt"));
        assert!(src.read_to_string("escape.txt").is_err());
    }
}

#[test]
fn semver_compares_prerelease_identifiers_numerically() {
    use crate::semver::Version;

    let alpha2 = Version::parse("1.0.0-alpha.2").unwrap();
    let alpha10 = Version::parse("1.0.0-alpha.10").unwrap();
    let num = Version::parse("1.0.0-1").unwrap();
    let alpha = Version::parse("1.0.0-alpha").unwrap();
    let release = Version::parse("1.0.0").unwrap();

    assert!(alpha10 > alpha2);
    assert!(num < alpha);
    assert!(alpha10 < release);

    // Arbitrary-length numeric identifiers (> u64::MAX).
    let big_small = Version::parse("1.0.0-999999999999999999999").unwrap();
    let big_large = Version::parse("1.0.0-1000000000000000000000").unwrap();
    assert!(big_large > big_small);
}

#[test]
fn file_absent_false_requires_file_to_exist() {
    let dir = tempdir().unwrap();
    let spec = Spec::parse(
        r#"
[[fact]]
id = "docs/readme"
check = { kind = "file", path = "README.md", absent = false }
"#,
    )
    .unwrap();

    let src = RepoSource::from_fs(dir.path()).unwrap().with_name("r");
    assert_eq!(evaluate_repo(&spec, &src).unwrap().failed, 1);

    fs::write(dir.path().join("README.md"), "# hi\n").unwrap();
    assert_eq!(evaluate_repo(&spec, &src).unwrap().passed, 1);
}
