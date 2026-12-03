use std::process::ExitCode;

use super::{Environment, run_from};
use crate::Registry;
use crate::checks::CommandCheck;

/// Returns the environment of a run in a directory with a valid
/// standards.toml, which the returned guard keeps.
fn environment() -> (tempfile::TempDir, Environment) {
    let dir = tempfile::tempdir().unwrap();
    #[expect(
        clippy::disallowed_methods,
        reason = "the test writes its fixture file"
    )]
    std::fs::write(
        dir.path().join("standards.toml"),
        "schema = \"trew/standards/v1\"\nrepository = \"acme/widgets\"\nset = \"acme/standards\"\n",
    )
    .unwrap();
    let environment = Environment::new(
        dir.path(),
        "2026-12-03T10:00:00Z".parse().unwrap(),
        Vec::new(),
    );
    (dir, environment)
}

#[test]
fn a_registry_with_a_duplicate_is_refused_before_anything_is_read() {
    let (_dir, environment) = environment();
    let code = run_from(
        Registry::builtin().check(CommandCheck),
        ["trew", "validate", "--json"],
        &environment,
    );
    assert_eq!(code, ExitCode::from(1));
}

#[test]
fn a_registry_without_a_duplicate_validates() {
    let (_dir, environment) = environment();
    let code = run_from(
        Registry::builtin(),
        ["trew", "validate", "--json"],
        &environment,
    );
    assert_eq!(code, ExitCode::SUCCESS);
}
