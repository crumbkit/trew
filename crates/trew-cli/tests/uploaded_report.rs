//! The report that CI's `needs-report` job uploads: trew's compliance.yml,
//! at the release ci.yml pins, writes it from GitHub's `needs` with the
//! released trew. The test requires each rule and case that a `[[job]]` of
//! trew's own standards.toml judges to hold its job's result, and every
//! rule and suite to match the report that the trew built here writes from
//! the same `needs`.
//!
//! The test needs the report and the `needs` document. CI's
//! `needs-report-check` job downloads the artifact and passes its path in
//! TREW_UPLOADED_REPORT and the job's `toJSON(needs)` in
//! TREW_UPLOADED_NEEDS. .config/nextest.toml leaves this test binary out of
//! a plain run.

#![cfg(test)]
#![expect(
    clippy::disallowed_methods,
    reason = "the test starts trew and reads the uploaded report"
)]

#[path = "cli/support.rs"]
#[expect(dead_code, reason = "the CLI tests use the rest of the helpers")]
mod support;

#[path = "cli/uploaded.rs"]
mod uploaded;

use std::path::PathBuf;

use serde_json::Value;

/// Returns the value of the environment variable `name`, which CI sets.
fn required(name: &str) -> String {
    std::env::var(name)
        .unwrap_or_else(|_| panic!("set {name}, as CI's needs-report-check job does"))
}

#[test]
fn the_uploaded_report_holds_each_jobs_result_and_matches_the_built_trews_report() {
    let report = support::json_file(&PathBuf::from(required("TREW_UPLOADED_REPORT")));
    let needs: Value = serde_json::from_str(&required("TREW_UPLOADED_NEEDS")).unwrap();
    let problems = uploaded::uploaded_problems(&report, &needs);
    assert!(problems.is_empty(), "{problems:#?}");
}
