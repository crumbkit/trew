use jiff::civil::date;

use super::{RowsWriter, rows};
use crate::rule::Recorded;
use crate::writers::fixtures::{about, result, results, review};
use crate::{Outcome, Report, ReportWriter, ReviewState, State};

#[test]
fn failing_rows_come_first_then_unreadable_then_stale_then_current() {
    let rows = rows(&results(), date(2026, 12, 3));
    let order: Vec<(State, &str)> = rows
        .iter()
        .map(|row| (row.state, row.rule.as_str()))
        .collect();
    assert_eq!(
        order,
        [
            (State::Failing, "local/lints"),
            (State::NotReadable, "local/slow"),
            (State::NotReadable, "scan"),
            (State::Stale, "rust-standards/BASE-50"),
            (State::Stale, "local/unreviewed"),
            (State::Current, "local/builds"),
            (State::Current, "local/reviewed"),
        ]
    );
}

#[test]
fn a_failing_row_shows_how_the_command_ended_and_its_last_lines() {
    let rows = rows(&results(), date(2026, 12, 3));
    let row = rows.first().unwrap();
    assert_eq!(row.detail, "the command exited with 1");
    assert_eq!(row.lines, ["warning: x", "error: y"]);
    assert!(row.fails());
}

#[test]
fn a_passing_row_shows_no_output() {
    let rows = rows(&results(), date(2026, 12, 3));
    let row = rows.iter().find(|row| row.rule == "local/builds").unwrap();
    assert_eq!(row.detail, "");
    assert!(row.lines.is_empty());
    assert!(!row.fails() && !row.warns());
}

#[test]
fn a_stale_adopted_rule_prints_the_review_entry_to_add() {
    let rows = rows(&results(), date(2026, 12, 3));
    let row = rows
        .iter()
        .find(|row| row.rule == "rust-standards/BASE-50")
        .unwrap();
    assert_eq!(
        row.detail,
        "reviewed by a.person on 2026-06-01, more than 90 days ago"
    );
    assert_eq!(
        row.lines,
        [
            "After a review, add to standards.toml:",
            "[[review]]",
            "rule = \"rust-standards/BASE-50\"",
            "by = \"<your name>\"",
            "on = 2026-12-03",
        ]
    );
    assert!(row.warns() && !row.fails());
}

#[test]
fn a_stale_local_rule_prints_the_reviewed_line_to_set() {
    let mut stale = result("local", "docs", Outcome::Review(ReviewState::Stale));
    stale.review = Some(review(Recorded::Inline));
    let mut results = results();
    results.rules = vec![stale];
    results.refused.clear();
    let rows = rows(&results, date(2026, 12, 3));
    assert_eq!(
        rows.first().unwrap().lines,
        [
            "After a review, set in the [[rule]] with id = \"docs\":",
            "reviewed = { by = \"<your name>\", on = 2026-12-03 }",
        ]
    );
}

#[test]
fn a_refused_import_is_a_row_that_fails_the_run() {
    let rows = rows(&results(), date(2026, 12, 3));
    let row = rows.iter().find(|row| row.rule == "scan").unwrap();
    assert_eq!(
        row.detail,
        "trew::imports::failed: the import's command exited with 3"
    );
    assert!(row.fails());
}

#[test]
fn the_rows_writer_writes_the_rows_as_json() {
    let about = about();
    let results = results();
    let bytes = RowsWriter.write(&Report::new(&about, &results)).unwrap();
    let rows: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(rows[0]["state"], "failing");
    assert_eq!(rows[0]["rule"], "local/lints");
    assert_eq!(rows.as_array().unwrap().len(), 7);
}
