use jiff::civil::{Date, date};
use trew::{Basis, Judged, Outcome, Reviewed, Verdict};

use super::{ReportRow, State, rows};

/// The day every test prints on.
const TODAY: Date = date(2026, 12, 3);

/// Returns rows for one rule of each kind, from a results file and from
/// reviews.
fn sample() -> Vec<ReportRow> {
    let judged = [
        judged("within", Verdict::Within, Basis::Result(Outcome::Pass)),
        judged(
            "over",
            Verdict::Over,
            Basis::Result(Outcome::Fail {
                output: "error: one\nline 2\nline 3".to_owned(),
            }),
        ),
        judged(
            "unreadable",
            Verdict::Unreadable,
            Basis::Result(Outcome::NotRun {
                code: trew::Code::new("team::scans::timeout").unwrap(),
                message: "slow".to_owned(),
            }),
        ),
        judged(
            "stale",
            Verdict::Stale,
            review(Some(date(2026, 1, 1)), None),
        ),
        judged("never", Verdict::NoRun, review(None, None)),
        judged(
            "soon",
            Verdict::Within,
            review(Some(date(2026, 9, 20)), Some(12)),
        ),
        judged(
            "later",
            Verdict::Within,
            review(Some(date(2026, 11, 1)), Some(58)),
        ),
    ];
    rows(&judged, TODAY)
}

/// Returns the review basis of a review on `on`, if any, with `days_left`.
fn review(on: Option<Date>, days_left: Option<i64>) -> Basis {
    Basis::Review {
        reviewed: on.map(|on| Reviewed::new("a.person", on)),
        max_age_days: 90,
        days_left,
    }
}

/// Returns empty standards with the group `local`.
fn standards() -> trew::Standards {
    let dir = tempfile::tempdir().unwrap();
    #[expect(
        clippy::disallowed_methods,
        reason = "the test writes its fixture file"
    )]
    std::fs::write(
        dir.path().join("standards.toml"),
        "schema = \"trew/standards/v1\"\nrepository = \"acme/widgets\"\nset = \"acme/standards\"\n",
    )
    .unwrap();
    trew::read(dir.path()).unwrap()
}

/// Returns the rule `local/<id>` with `verdict` resting on `basis`.
fn judged(id: &str, verdict: Verdict, basis: Basis) -> Judged {
    let mut standards = standards();
    standards.rules = vec![trew::Rule::new(
        "local",
        id,
        format!("{id} holds."),
        "scripts/x",
    )];
    let supplied = trew::Supplied::default();
    let mut judged = trew::judge(&standards, &supplied, TODAY)
        .into_iter()
        .next()
        .unwrap();
    judged.verdict = verdict;
    judged.basis = basis;
    judged
}

#[test]
fn failing_rows_come_first_then_unreadable_then_stale_then_current() {
    let order: Vec<(State, String)> = sample()
        .into_iter()
        .map(|row| (row.state, row.rule))
        .collect();
    assert_eq!(
        order,
        [
            (State::Failing, "local/over".to_owned()),
            (State::NotReadable, "local/unreadable".to_owned()),
            (State::Stale, "local/stale".to_owned()),
            (State::Stale, "local/never".to_owned()),
            (State::Current, "local/within".to_owned()),
            (State::Current, "local/soon".to_owned()),
            (State::Current, "local/later".to_owned()),
        ]
    );
}

/// Returns the row of `local/<id>` from [`sample`].
fn row(id: &str) -> ReportRow {
    sample()
        .into_iter()
        .find(|row| row.rule == format!("local/{id}"))
        .unwrap()
}

#[test]
fn a_failing_row_shows_the_first_line_of_its_output_and_the_rest_as_lines() {
    let row = row("over");
    assert_eq!(row.detail, "error: one");
    assert_eq!(row.lines, ["line 2", "line 3"]);
    assert!(row.fails() && row.warns());
}

#[test]
fn an_unreadable_row_shows_its_code_and_message() {
    let row = row("unreadable");
    assert_eq!(row.detail, "team::scans::timeout: slow");
    assert!(row.fails());
}

#[test]
fn a_passing_row_shows_nothing_and_neither_fails_nor_warns() {
    let row = row("within");
    assert_eq!(row.detail, "");
    assert!(row.lines.is_empty());
    assert!(!row.fails() && !row.warns());
}

#[test]
fn a_stale_row_warns_and_prints_the_review_entry_to_add() {
    let row = row("stale");
    assert!(row.warns() && !row.fails());
    assert!(
        row.detail.starts_with("reviewed by a.person on 2026-01-01"),
        "{}",
        row.detail
    );
    assert_eq!(
        row.lines,
        [
            "After a review, add to standards.toml:",
            "[[review]]",
            "rule = \"local/stale\"",
            "by = \"<your name>\"",
            "on = 2026-12-03",
        ]
    );
}

#[test]
fn a_rule_never_reviewed_warns_and_says_so() {
    let row = row("never");
    assert!(row.warns());
    assert_eq!(row.detail, "never reviewed, and no results file names it");
}

#[test]
fn a_review_with_12_days_left_warns_and_its_twin_with_58_days_left_does_not() {
    let soon = row("soon");
    assert_eq!(soon.state, State::Current);
    assert_eq!(soon.days_left, Some(12));
    assert!(soon.warns());
    assert!(soon.detail.contains("12 days left"), "{}", soon.detail);
    let later = row("later");
    assert_eq!(later.days_left, Some(58));
    assert!(!later.warns());
    assert_eq!(later.detail, "");
}

#[test]
fn a_failure_shows_at_most_its_last_20_lines() {
    let output: Vec<String> = (0..30).map(|line| format!("line {line}")).collect();
    let judged = judged(
        "long",
        Verdict::Over,
        Basis::Result(Outcome::Fail {
            output: output.join("\n"),
        }),
    );
    let row = rows(&[judged], TODAY).into_iter().next().unwrap();
    assert_eq!(row.detail, "line 0");
    assert_eq!(row.lines.len(), 20);
    assert_eq!(row.lines.first().map(String::as_str), Some("line 10"));
}
