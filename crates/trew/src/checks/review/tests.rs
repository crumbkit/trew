use jiff::civil::{Date, date};

use super::ReviewCheck;
use crate::{Check, CheckContext, CheckKind, Outcome, ReviewState, Reviewed, Rule};

/// Returns the outcome of a rule reviewed on `on`, if ever, with a maximum
/// age of `max_age_days`, checked on 3 December 2026.
fn state(on: Option<Date>, max_age_days: u32) -> Outcome {
    let mut rule = Rule::new("local", "x", "x").check(Check::review());
    rule.review.reviewed = on.map(|on| Reviewed::new("a.person", on));
    rule.review.max_age_days = max_age_days;
    let dir = tempfile::tempdir().unwrap();
    let context = CheckContext::new(dir.path(), date(2026, 12, 3));
    ReviewCheck.run(&Check::review(), &rule, &context).unwrap()
}

#[test]
fn a_review_within_its_maximum_age_is_current() {
    assert_eq!(
        state(Some(date(2026, 9, 4)), 90),
        Outcome::Review(ReviewState::Current)
    );
}

#[test]
fn a_review_older_than_its_maximum_age_is_stale() {
    assert_eq!(
        state(Some(date(2026, 9, 3)), 90),
        Outcome::Review(ReviewState::Stale)
    );
}

#[test]
fn a_rule_can_set_its_own_maximum_age() {
    assert_eq!(
        state(Some(date(2026, 11, 30)), 2),
        Outcome::Review(ReviewState::Stale)
    );
    assert_eq!(
        state(Some(date(2026, 12, 1)), 2),
        Outcome::Review(ReviewState::Current)
    );
}

#[test]
fn a_rule_with_no_review_was_never_reviewed() {
    assert_eq!(state(None, 90), Outcome::Review(ReviewState::Never));
}
