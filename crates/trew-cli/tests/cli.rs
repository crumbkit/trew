//! `trew` through its binary, against fixture repositories that each test
//! writes into a temporary directory.

#![cfg(test)]
#![cfg_attr(test, allow(clippy::disallowed_methods, reason = "BASE-5: test code"))]

#[path = "cli/ci_cost.rs"]
mod ci_cost;
#[path = "cli/ci_minutes.rs"]
mod ci_minutes;
#[path = "cli/ci_results.rs"]
mod ci_results;
#[path = "cli/commands.rs"]
mod commands;
#[path = "cli/compliance_scripts.rs"]
mod compliance_scripts;
#[path = "cli/compliance_workflow.rs"]
mod compliance_workflow;
#[path = "cli/declarations.rs"]
mod declarations;
#[path = "cli/dependabot.rs"]
mod dependabot;
#[path = "cli/from_jobs.rs"]
mod from_jobs;
#[path = "cli/gate.rs"]
mod gate;
#[path = "cli/guide.rs"]
mod guide;
#[path = "cli/indexed_standard.rs"]
mod indexed_standard;
#[path = "cli/layout.rs"]
mod layout;
#[path = "cli/limit_field.rs"]
mod limit_field;
#[path = "cli/limits.rs"]
mod limits;
#[path = "cli/no_built_in.rs"]
mod no_built_in;
#[path = "cli/out.rs"]
mod out;
#[path = "cli/outcomes.rs"]
mod outcomes;
#[path = "cli/paths.rs"]
mod paths;
#[path = "cli/pinned_standards.rs"]
mod pinned_standards;
#[path = "cli/pins.rs"]
mod pins;
#[path = "cli/report_page.rs"]
mod report_page;
#[path = "cli/results.rs"]
mod results;
#[path = "cli/secrets.rs"]
mod secrets;
#[path = "cli/skill.rs"]
mod skill;
#[path = "cli/suites.rs"]
mod suites;
#[path = "cli/support.rs"]
mod support;
#[path = "cli/uploaded.rs"]
mod uploaded;
#[path = "cli/usage.rs"]
mod usage;
#[path = "cli/write_index.rs"]
mod write_index;
