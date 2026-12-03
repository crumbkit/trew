//! The `review` check kind, which passes while the rule's review is in
//! date.

use jiff::civil::Date;

use crate::{Check, CheckContext, CheckKind, ExtensionError, Outcome, Review, ReviewState, Rule};

#[cfg(test)]
mod tests;

/// Passes while a person's review of the rule is in date: the newest
/// review is at most the rule's `max_age_days` old, 90 unless set. A rule
/// with no review reads as never reviewed, and one with an older review as
/// stale. Both are warnings, which never fail `trew check`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ReviewCheck;

impl CheckKind for ReviewCheck {
    fn name(&self) -> &str {
        "review"
    }

    fn validate(&self, params: &toml::Table) -> Result<(), String> {
        for (key, value) in params {
            match (key.as_str(), value) {
                ("items", toml::Value::Array(_)) => {}
                (other, _) => return Err(format!("a review check has no key `{other}`")),
            }
        }
        Ok(())
    }

    fn run(
        &self,
        _check: &Check,
        rule: &Rule,
        context: &CheckContext<'_>,
    ) -> Result<Outcome, ExtensionError> {
        Ok(Outcome::Review(state(&rule.review, context.today)))
    }
}

/// Returns the state of `review` on `today`.
fn state(review: &Review, today: Date) -> ReviewState {
    let Some(reviewed) = &review.reviewed else {
        return ReviewState::Never;
    };
    // A date that jiff cannot count to, which only a date near its range's
    // ends gives, reads as reviewed today.
    let days = reviewed
        .on
        .until((jiff::Unit::Day, today))
        .map_or(0, |span| span.get_days());
    if i64::from(days) > i64::from(review.max_age_days) {
        ReviewState::Stale
    } else {
        ReviewState::Current
    }
}
