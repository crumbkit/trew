//! A run that the report's tests share: one rule for each verdict, in an
//! adopted group, a supplied group and `local`.

use jiff::civil::date;

use crate::{About, Code, Found, Outcome, Reviewed, Rule, Standards, Supplied};

/// Returns a local rule `id`.
fn local(id: &str) -> Rule {
    Rule::new("local", id, format!("{id} holds."), format!("scripts/{id}"))
}

/// Returns a result for the rule `group/id` that found `outcome`.
fn found(group: &str, id: &str, text: Option<&str>, outcome: Outcome) -> Found {
    Found::new(group, id, text.map(str::to_owned), outcome)
}

/// Returns standards with one rule for each verdict, in the groups
/// `example-standards`, `scan` and `local`.
pub(crate) fn standards() -> Standards {
    let mut stale = Rule::new("example-standards", "BASE-50", "BASE-50 holds.", "review");
    stale.reviews = vec![Reviewed::new("a.person", date(2026, 6, 1))];
    let mut reviewed = local("reviewed");
    reviewed.reviews = vec![Reviewed::new("a.person", date(2026, 11, 1))];
    Standards {
        repository: "acme/widgets".to_owned(),
        set: "acme/standards".to_owned(),
        adopted: Vec::new(),
        pinned: Vec::new(),
        rules: vec![
            stale,
            local("builds"),
            local("lints"),
            local("slow"),
            local("unreviewed"),
            reviewed,
        ],
        groups: vec![
            crate::Group::new("example-standards", "example-standards", false),
            crate::Group::new("scan", "Secret scan", true),
            crate::Group::new("local", "Local rules", false),
        ],
        unbound: Vec::new(),
        suites: Vec::new(),
        jobs: Vec::new(),
        set_commit: None,
        layout: None,
        warnings: Vec::new(),
    }
}

/// Returns the results files' findings for [`standards`].
pub(crate) fn supplied() -> Supplied {
    Supplied {
        found: vec![
            found("local", "builds", None, Outcome::Pass),
            found(
                "local",
                "lints",
                None,
                Outcome::Fail {
                    output: "warning: x\nerror: y".to_owned(),
                },
            ),
            found(
                "local",
                "slow",
                None,
                Outcome::NotRun {
                    code: Code::new("team::benches::timeout").unwrap(),
                    message: "it ran too long".to_owned(),
                },
            ),
            found(
                "scan",
                "secrets",
                Some("No secret is committed."),
                Outcome::Pass,
            ),
        ],
        large: Vec::new(),
    }
}

/// Returns facts about a run on 3 December 2026 at a commit.
pub(crate) fn about() -> About {
    let mut about = About::new(
        "acme/widgets",
        "acme/standards",
        "2026-12-03T10:00:00Z".parse().unwrap(),
        "trew 0.1.0",
    );
    about.commit = Some("0123456789abcdef0123456789abcdef01234567".to_owned());
    about.committed = Some("2026-12-02T09:00:00Z".parse().unwrap());
    about
}
