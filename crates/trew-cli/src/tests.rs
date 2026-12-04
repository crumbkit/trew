use std::process::ExitCode;

use super::{Environment, run_from};

/// Returns the environment of a run in a directory with `standards`, the
/// text of its standards.toml, which the returned guard keeps.
fn environment(standards: &str) -> (tempfile::TempDir, Environment) {
    let dir = tempfile::tempdir().unwrap();
    #[expect(
        clippy::disallowed_methods,
        reason = "the test writes its fixture file"
    )]
    std::fs::write(dir.path().join("standards.toml"), standards).unwrap();
    let environment = Environment::new(
        dir.path(),
        "2026-12-03T10:00:00Z".parse().unwrap(),
        Vec::new(),
    );
    (dir, environment)
}

/// The head of a valid standards.toml.
const HEAD: &str =
    "schema = \"trew/standards/v1\"\nrepository = \"acme/widgets\"\nset = \"acme/standards\"\n";

#[test]
fn a_refused_standards_toml_exits_with_1_and_its_valid_twin_with_0() {
    let (_dir, refused) = environment(&format!("{HEAD}colour = \"red\"\n"));
    assert_eq!(
        run_from(["trew", "validate", "--json"], &refused),
        ExitCode::from(1)
    );
    let (_dir, valid) = environment(HEAD);
    assert_eq!(
        run_from(["trew", "validate", "--json"], &valid),
        ExitCode::SUCCESS
    );
}

#[test]
fn a_report_with_no_results_files_exits_with_0() {
    let (_dir, environment) = environment(HEAD);
    assert_eq!(
        run_from(["trew", "report", "--json"], &environment),
        ExitCode::SUCCESS
    );
}
