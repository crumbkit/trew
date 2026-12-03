//! Results that the writers' tests share: one rule for each outcome and a
//! refused import.

use jiff::civil::date;

use crate::rule::Recorded;
use crate::{
    About, Code, Group, Outcome, Refusal, Results, Review, ReviewState, Reviewed, RuleResult,
};

/// Returns a rule of `group` named `id` that found `outcome`.
pub(super) fn result(group: &str, id: &str, outcome: Outcome) -> RuleResult {
    RuleResult {
        group: group.to_owned(),
        id: id.to_owned(),
        text: format!("{id} holds."),
        outcome,
        checks: vec!["true".to_owned()],
        review: None,
    }
}

/// Returns a review recorded `recorded`, last on 1 June 2026.
pub(super) fn review(recorded: Recorded) -> Review {
    Review {
        reviewed: Some(Reviewed::new("a.person", date(2026, 6, 1))),
        max_age_days: 90,
        recorded,
    }
}

/// Returns results with one rule for each outcome, in the groups
/// `rust-standards`, `scan` and `local`, and a refused import `scan`.
pub(super) fn results() -> Results {
    let mut stale = result(
        "rust-standards",
        "BASE-50",
        Outcome::Review(ReviewState::Stale),
    );
    stale.review = Some(review(Recorded::Entry));
    Results {
        rules: vec![
            stale,
            result("local", "builds", Outcome::Pass),
            result(
                "local",
                "lints",
                Outcome::Fail {
                    output: "the command exited with 1\nwarning: x\nerror: y".to_owned(),
                },
            ),
            result(
                "local",
                "slow",
                Outcome::NotRun {
                    code: Code::trew("checks", "timeout"),
                    message: "it ran too long".to_owned(),
                },
            ),
            result("local", "unreviewed", Outcome::Review(ReviewState::Never)),
            result("local", "reviewed", Outcome::Review(ReviewState::Current)),
        ],
        refused: vec![Refusal {
            import: "scan".to_owned(),
            code: Code::trew("imports", "failed"),
            message: "the import's command exited with 3".to_owned(),
        }],
        groups: vec![
            Group::new("rust-standards", "rust-standards"),
            Group::new("scan", "scan"),
            Group::new("local", "Local rules"),
        ],
    }
}

/// Returns facts about a run on 3 December 2026 at a commit.
pub(super) fn about() -> About {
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
