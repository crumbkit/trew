//! `trew` through its binary, against fixture repositories that each test
//! writes into a temporary directory.

#![cfg(test)]
#![expect(
    clippy::disallowed_methods,
    reason = "the tests start trew and git, and write fixture files"
)]

#[path = "cli/ci_results.rs"]
mod ci_results;
#[path = "cli/commands.rs"]
mod commands;
#[path = "cli/guide.rs"]
mod guide;
#[path = "cli/indexed_standard.rs"]
mod indexed_standard;
#[path = "cli/language_version.rs"]
mod language_version;
#[path = "cli/layout.rs"]
mod layout;
#[path = "cli/out.rs"]
mod out;
#[path = "cli/outcomes.rs"]
mod outcomes;
#[path = "cli/refresh_standards.rs"]
mod refresh_standards;
#[path = "cli/results.rs"]
mod results;
#[path = "cli/support.rs"]
mod support;
#[path = "cli/write_index.rs"]
mod write_index;
