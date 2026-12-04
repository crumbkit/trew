//! The convention tests of the `trew` command, which hold its command tree,
//! tool record and failure codes to crumbkit's conventions with
//! crumbkit-test.
//!
//! They live in an integration test because the checks that run the built
//! binary need the path that cargo sets only for integration tests.

#![cfg(test)]

use clap::CommandFactory as _;
use crumbkit_test::{Allow, Check, Examples, Rule, Suite};
use trew::cli::{Cli, TOOL};

/// trew's opt-outs from crumbkit's conventions, which every check reads.
/// The tool record declares the root verbs `check`, `list` and `validate`
/// with their reason, so they need no opt-out here.
const ALLOW: &[Allow] = &[Allow::new(
    Rule::SharedExit,
    "",
    "exit 1 means a rule failed, so a standards.toml that cannot be read needs its own code; the approved plan chose 2 for it, and a refused command line also exits 2, told apart by its code, trew::cli::usage",
)];

/// trew's built binary and the directory of its golden files.
/// Each example runs in a fresh copy of a repository whose rules all pass.
const EXAMPLES: Examples<'_> = Examples::new(
    env!("CARGO_BIN_EXE_trew"),
    "tests/golden/conventions/examples",
)
.fresh_dir("tests/fixtures/example")
.env(&[("PATH", "/usr/bin:/bin")]);

/// Everything the checks read, which `conventions!` expands to one test for
/// each check.
const SUITE: Suite<'_> = Suite::new(|| (Cli::command(), TOOL))
    .allow(ALLOW)
    .goldens("tests/golden/conventions")
    .examples(EXAMPLES)
    .skip(
        Check::PathWeights,
        "The help paths have no weight budget yet; a later change measures them and sets one.",
    )
    .skip(
        Check::Recoveries,
        "tests/cli asserts the failure of a missing or invalid standards.toml, an unknown rule and an unknown format; a later change writes the recovery goldens.",
    )
    .skip(
        Check::Twins,
        "tests/cli runs each refusal beside an admitted twin; a later change declares those pairs to this check.",
    );

crumbkit_test::conventions!(SUITE);
