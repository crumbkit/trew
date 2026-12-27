use jiff::civil::{Date, date};
use trew::{Basis, Judged, Outcome, Reviewed, Verdict};

use super::{LINE_CHARS, ReportRow, ReportSummary, State, rows, wrapped};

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
    rows(&judged, TODAY, false, false)
}

/// Returns the review basis of a review on `on`, if any, with `days_left`.
fn review(on: Option<Date>, days_left: Option<i64>) -> Basis {
    Basis::Review {
        reviewed: on.map(|on| Reviewed::new("a.person", on)),
        max_age_days: 90,
        days_left,
        after_today: false,
    }
}

/// Returns empty standards with the group `local`.
fn standards() -> trew::Standards {
    let dir = tempfile::tempdir().unwrap();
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
fn failing_rows_come_first_then_unreadable_then_stale_then_current_with_warnings_first() {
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
            (State::Current, "local/soon".to_owned()),
            (State::Current, "local/within".to_owned()),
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
    assert!(row.fails() && !row.warns());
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
fn a_stale_row_is_named_by_its_state_and_prints_the_review_entry_to_add() {
    let row = row("stale");
    assert_eq!(row.state, State::Stale);
    assert!(!row.warns() && !row.fails());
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
fn a_rule_never_reviewed_is_stale_and_says_so() {
    let row = row("never");
    assert_eq!(row.state, State::Stale);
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
    let row = rows(&[judged], TODAY, false, false)
        .into_iter()
        .next()
        .unwrap();
    assert_eq!(row.detail, "line 0");
    assert_eq!(row.lines.len(), 20);
    assert_eq!(row.lines.first().map(String::as_str), Some("line 10"));
}

#[test]
fn a_huge_first_line_of_output_is_cut_and_its_short_twin_is_kept_whole() {
    let long = "x".repeat(super::LINE_CHARS + 50);
    let judged = judged(
        "huge",
        Verdict::Over,
        Basis::Result(Outcome::Fail {
            output: format!("{long}\n{long}"),
        }),
    );
    let row = rows(&[judged], TODAY, false, false)
        .into_iter()
        .next()
        .unwrap();
    let kept = "x".repeat(super::LINE_CHARS);
    assert_eq!(row.detail, format!("{kept}… (50 more characters)"));
    assert_eq!(row.lines, [format!("{kept}… (50 more characters)")]);
    let short = "x".repeat(super::LINE_CHARS);
    let twin = judged_fail("short", &short);
    assert_eq!(twin.detail, short);
}

/// Returns the row of a failing rule `local/<id>` whose output is `output`.
fn judged_fail(id: &str, output: &str) -> ReportRow {
    let judged = judged(
        id,
        Verdict::Over,
        Basis::Result(Outcome::Fail {
            output: output.to_owned(),
        }),
    );
    rows(&[judged], TODAY, false, false)
        .into_iter()
        .next()
        .unwrap()
}

#[test]
fn a_review_dated_after_today_warns_and_its_twin_dated_today_does_not() {
    let mut basis = review(Some(date(2099, 1, 1)), Some(26_000));
    if let Basis::Review { after_today, .. } = &mut basis {
        *after_today = true;
    }
    let future = rows(
        &[judged("future", Verdict::Within, basis)],
        TODAY,
        false,
        false,
    )
    .into_iter()
    .next()
    .unwrap();
    assert_eq!(future.state, State::Current);
    assert!(future.warns());
    assert!(
        future.detail.contains("a date after today"),
        "{}",
        future.detail
    );
    assert!(future.lines.is_empty());
    let today = rows(
        &[judged(
            "today",
            Verdict::Within,
            review(Some(TODAY), Some(90)),
        )],
        TODAY,
        false,
        false,
    )
    .into_iter()
    .next()
    .unwrap();
    assert!(!today.warns());
}

#[test]
fn a_current_row_with_detail_but_days_to_spare_does_not_warn_and_its_twin_ending_soon_without_detail_does()
 {
    let mut later = row("later");
    later.detail = "a note from elsewhere".to_owned();
    assert!(!later.warns());
    let mut soon = row("soon");
    soon.detail.clear();
    assert!(soon.warns());
}

#[test]
fn a_gated_run_stops_on_a_failing_or_unreadable_row_alone_and_its_twin_never_stops() {
    let sample = [
        judged(
            "over",
            Verdict::Over,
            Basis::Result(Outcome::Fail {
                output: String::new(),
            }),
        ),
        judged("within", Verdict::Within, Basis::Result(Outcome::Pass)),
        judged("stale", Verdict::Stale, review(None, None)),
    ];
    let stops = |gated| -> Vec<bool> {
        rows(&sample, TODAY, gated, false)
            .iter()
            .map(ReportRow::stops)
            .collect()
    };
    assert_eq!(stops(true), [true, false, false]);
    assert_eq!(stops(false), [false, false, false]);
}

#[test]
fn a_long_reason_is_wrapped_between_words_and_never_cut() {
    let reason = "word ".repeat(100);
    let lines = wrapped(reason.trim());
    assert!(lines.len() > 1);
    assert!(lines.iter().all(|line| line.chars().count() <= LINE_CHARS));
    assert_eq!(lines.join(" "), reason.trim());
    let long = "x".repeat(LINE_CHARS + 1);
    assert_eq!(wrapped(&long), [long.as_str()]);
}

#[test]
fn only_rows_that_are_not_current_or_that_warn_need_attention() {
    let attention: Vec<String> = sample()
        .into_iter()
        .filter(ReportRow::needs_attention)
        .map(|row| row.rule)
        .collect();
    assert_eq!(
        attention,
        [
            "local/over",
            "local/unreadable",
            "local/stale",
            "local/never",
            "local/soon"
        ]
    );
    let mut declared = row("within");
    for state in [State::OptedOut, State::NotApplicable] {
        declared.state = state;
        assert!(!declared.needs_attention());
    }
}

#[test]
fn the_summary_counts_every_row_by_state_and_prints_only_the_states_that_hold_one() {
    let summary = ReportSummary::of(&sample());
    assert_eq!(
        summary.to_string(),
        "7 rules: 3 current, 1 failing, 1 not readable, 2 stale"
    );
    assert_eq!(summary.not_reported, 0);
    let mut one = row("within");
    assert_eq!(
        ReportSummary::of(std::slice::from_ref(&one)).to_string(),
        "1 rule: 1 current"
    );
    one.state = State::NotApplicable;
    assert_eq!(
        ReportSummary::of(&[one]).to_string(),
        "1 rule: 1 not applicable"
    );
    assert_eq!(ReportSummary::of(&[]).to_string(), "0 rules");
}
