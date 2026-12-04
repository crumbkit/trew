//! The starter standards.toml that a refusal for a missing file prints.

/// A standards.toml to start from, which the refusal for a missing file
/// prints.
pub const STARTER: &str = r#"schema = "trew/standards/v1"
repository = "acme/widgets"        # the repository's name on the compliance page
set = "acme/standards"             # the standards set the page compares against

[[rule]]
id = "readme"
text = "The README says how to run the tests."
check = "scripts/check-readme"     # how the rule is checked; trew never runs it
"#;
