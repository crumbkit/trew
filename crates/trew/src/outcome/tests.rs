use super::{Outcome, ReviewState, State};
use crate::Code;

/// Returns a not-run outcome.
fn not_run() -> Outcome {
    Outcome::NotRun {
        code: Code::trew("checks", "timeout"),
        message: "it timed out".to_owned(),
    }
}

/// Returns a failed outcome.
fn fail() -> Outcome {
    Outcome::Fail {
        output: "no".to_owned(),
    }
}

#[test]
fn each_outcome_maps_to_its_report_result_and_state() {
    let rows = [
        (Outcome::Pass, "within", State::Current),
        (
            Outcome::Review(ReviewState::Current),
            "within",
            State::Current,
        ),
        (fail(), "over", State::Failing),
        (not_run(), "unreadable", State::NotReadable),
        (Outcome::Review(ReviewState::Stale), "stale", State::Stale),
        (Outcome::Review(ReviewState::Never), "no_run", State::Stale),
    ];
    for (outcome, result, state) in rows {
        assert_eq!(outcome.report_result(), result, "{outcome:?}");
        assert_eq!(outcome.state(), state, "{outcome:?}");
    }
}

#[test]
fn a_rule_takes_the_worst_of_its_checks() {
    let worst = Outcome::Pass
        .worse(Outcome::Review(ReviewState::Stale))
        .worse(not_run())
        .worse(Outcome::Review(ReviewState::Never));
    assert_eq!(worst, not_run());
    assert_eq!(not_run().worse(fail()), fail());
    assert_eq!(
        Outcome::Pass.worse(Outcome::Review(ReviewState::Current)),
        Outcome::Pass
    );
}

#[test]
fn only_a_failed_or_unrun_check_fails_the_run() {
    assert!(State::Failing.fails());
    assert!(State::NotReadable.fails());
    assert!(!State::Stale.fails());
    assert!(!State::Current.fails());
}
