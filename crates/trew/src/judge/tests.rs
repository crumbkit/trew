use jiff::civil::{Date, date};

use super::{Basis, REVIEW_WARN_DAYS, Verdict, judge};
use crate::{Code, Found, Group, Outcome, Reviewed, Rule, Standards, Supplied};

/// The day every test judges on.
const TODAY: Date = date(2026, 12, 3);

/// Returns standards with one local rule, reviewed on `on` if given, that
/// stays in date for 90 days.
fn standards(on: Option<Date>) -> Standards {
    let mut rule = Rule::new(
        "local",
        "docs",
        "The docs are reviewed.",
        "a person reads them",
    );
    rule.reviews = on
        .map(|on| Reviewed::new("a.person", on))
        .into_iter()
        .collect();
    Standards {
        repository: "acme/widgets".to_owned(),
        set: "acme/standards".to_owned(),
        adopted: Vec::new(),
        pinned: Vec::new(),
        rules: vec![rule],
        groups: vec![
            Group::new("scan", "scan", true),
            Group::new("local", "Local rules", false),
        ],
        unbound: Vec::new(),
        suites: Vec::new(),
        jobs: Vec::new(),
        set_commit: None,
        layout: None,
        warnings: Vec::new(),
    }
}

/// Returns results that give `local/docs` the outcome `outcome`.
fn result(outcome: Outcome) -> Supplied {
    Supplied {
        found: vec![Found::new("local", "docs", None, outcome)],
        large: Vec::new(),
    }
}

/// Returns the verdict of `local/docs`.
fn verdict(standards: &Standards, supplied: &Supplied) -> Verdict {
    judge(standards, supplied, TODAY).first().unwrap().verdict
}

#[test]
fn pass_is_within_and_its_failing_twin_is_over() {
    let standards = standards(None);
    assert_eq!(verdict(&standards, &result(Outcome::Pass)), Verdict::Within);
    let fail = Outcome::Fail {
        output: String::new(),
    };
    assert_eq!(verdict(&standards, &result(fail)), Verdict::Over);
}

#[test]
fn not_run_is_unreadable_with_its_code() {
    let standards = standards(None);
    let judged = judge(
        &standards,
        &result(Outcome::NotRun {
            code: Code::new("team::scans::timeout").unwrap(),
            message: "slow".to_owned(),
        }),
        TODAY,
    );
    let rule = judged.first().unwrap();
    assert_eq!(rule.verdict, Verdict::Unreadable);
    assert_eq!(rule.code().unwrap().as_str(), "team::scans::timeout");
}

#[test]
fn a_result_wins_over_a_stale_review() {
    let standards = standards(Some(date(2020, 1, 1)));
    assert_eq!(verdict(&standards, &result(Outcome::Pass)), Verdict::Within);
}

#[test]
fn a_rule_without_a_result_or_a_review_is_no_run() {
    assert_eq!(
        verdict(&standards(None), &Supplied::default()),
        Verdict::NoRun
    );
}

#[test]
fn a_review_past_its_maximum_age_is_stale_and_its_twin_on_the_last_day_is_within() {
    assert_eq!(
        verdict(&standards(Some(date(2026, 9, 3))), &Supplied::default()),
        Verdict::Stale
    );
    let judged = judge(
        &standards(Some(date(2026, 9, 4))),
        &Supplied::default(),
        TODAY,
    );
    let rule = judged.first().unwrap();
    assert_eq!(rule.verdict, Verdict::Within);
    assert!(matches!(
        rule.basis,
        Basis::Review {
            days_left: Some(0),
            ..
        }
    ));
}

#[test]
fn a_review_with_14_days_left_ends_soon_and_its_twin_with_15_does_not() {
    let soon = judge(
        &standards(Some(date(2026, 9, 18))),
        &Supplied::default(),
        TODAY,
    );
    let soon = soon.first().unwrap();
    assert!(matches!(
        soon.basis,
        Basis::Review {
            days_left: Some(REVIEW_WARN_DAYS),
            ..
        }
    ));
    assert!(soon.review_ends_soon());
    let later = judge(
        &standards(Some(date(2026, 9, 19))),
        &Supplied::default(),
        TODAY,
    );
    assert!(!later.first().unwrap().review_ends_soon());
}

#[test]
fn a_maximum_age_past_the_last_date_never_ends() {
    let mut standards = standards(Some(date(2026, 1, 1)));
    if let Some(rule) = standards.rules.first_mut() {
        rule.max_age_days = u32::MAX;
    }
    assert_eq!(verdict(&standards, &Supplied::default()), Verdict::Within);
}

#[test]
fn a_group_rule_takes_its_text_from_the_results_file_and_follows_the_group_order() {
    let standards = standards(None);
    let supplied = Supplied {
        found: vec![Found::new(
            "scan",
            "secrets",
            Some("No secret is committed.".to_owned()),
            Outcome::Pass,
        )],
        large: Vec::new(),
    };
    let judged = judge(&standards, &supplied, TODAY);
    let names: Vec<String> = judged.iter().map(super::Judged::name).collect();
    assert_eq!(names, ["scan/secrets", "local/docs"]);
    let secrets = judged.first().unwrap();
    assert_eq!(secrets.text, "No secret is committed.");
    assert_eq!(secrets.check, None);
}

#[test]
fn each_verdict_writes_its_report_word() {
    let words: Vec<&str> = [
        Verdict::Over,
        Verdict::Unreadable,
        Verdict::Stale,
        Verdict::NoRun,
        Verdict::Within,
    ]
    .into_iter()
    .map(Verdict::word)
    .collect();
    assert_eq!(words, ["over", "unreadable", "stale", "no_run", "within"]);
}

#[test]
fn a_review_dated_after_today_is_flagged_and_its_twin_dated_today_is_not() {
    let future = judge(
        &standards(Some(date(2099, 1, 1))),
        &Supplied::default(),
        TODAY,
    );
    let rule = future.first().unwrap();
    assert_eq!(rule.verdict, Verdict::Within);
    assert!(rule.review_after_today());
    let today = judge(&standards(Some(TODAY)), &Supplied::default(), TODAY);
    assert!(!today.first().unwrap().review_after_today());
}

/// A new verdict goes at the end, so the order and the discriminants of
/// the verdicts a released trew had stay the same (cargo-semver-checks
/// reports a moved variant as a breaking change).
#[test]
fn the_verdicts_keep_their_released_order_and_new_ones_follow() {
    let order = [
        Verdict::Over,
        Verdict::Unreadable,
        Verdict::Stale,
        Verdict::NoRun,
        Verdict::Within,
        Verdict::OptedOut,
        Verdict::NotApplicable,
        Verdict::NotReported,
    ];
    assert!(order.is_sorted());
    assert_eq!(Verdict::Within as u8, 4);
}

/// Names every verdict with no wildcard arm, so adding a verdict fails to
/// compile here. When it does, also name the new verdict in trew-cli's
/// `row()` in crates/trew-cli/src/rows.rs, whose wildcard arm would
/// otherwise show it as stale.
#[test]
fn every_verdict_is_named_where_trew_cli_maps_verdicts_to_states() {
    for verdict in [
        Verdict::Over,
        Verdict::Unreadable,
        Verdict::Stale,
        Verdict::NotReported,
        Verdict::NoRun,
        Verdict::Within,
        Verdict::OptedOut,
        Verdict::NotApplicable,
    ] {
        let current = match verdict {
            Verdict::Over
            | Verdict::Unreadable
            | Verdict::Stale
            | Verdict::NotReported
            | Verdict::NoRun
            | Verdict::OptedOut
            | Verdict::NotApplicable => false,
            Verdict::Within => true,
        };
        assert_eq!(current, verdict == Verdict::Within);
    }
}

#[test]
fn an_adopted_rule_keeps_its_concern_group_and_a_supplied_twin_has_none() {
    let mut standards = standards(None);
    let mut adopted = Rule::new("example-standards", "BASE-58", "Pinned.", "review");
    adopted.concern = Some("language-version".to_owned());
    standards.rules.push(adopted);
    standards.groups.insert(
        0,
        Group::new("example-standards", "example-standards", false),
    );
    standards
        .groups
        .push(Group::new("language-version", "Language version", true));
    let supplied = Supplied {
        found: vec![Found::new(
            "language-version",
            "go-version",
            Some("Go is pinned.".to_owned()),
            Outcome::Pass,
        )],
        large: Vec::new(),
    };
    let concerns: Vec<(String, Option<String>)> = judge(&standards, &supplied, TODAY)
        .into_iter()
        .map(|judged| (judged.name(), judged.concern))
        .collect();
    assert_eq!(
        concerns,
        [
            (
                "example-standards/BASE-58".to_owned(),
                Some("language-version".to_owned())
            ),
            ("local/docs".to_owned(), None),
            ("language-version/go-version".to_owned(), None),
        ]
    );
}
