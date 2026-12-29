//! The convention tests of the `trew` command, which hold its command tree,
//! tool record, failure codes, recoveries and twins to crumbkit's
//! conventions with crumbkit-test (CLI-6).
//!
//! They live in an integration test because the checks that run examples,
//! recoveries and twins run the built binary, whose path cargo sets only
//! for integration tests. `SNAPSHOTS=overwrite cargo nextest run -p
//! trew-cli --test conventions` writes and rewrites the golden files.

#![cfg(test)]
#![cfg_attr(test, allow(clippy::disallowed_methods, reason = "BASE-5: test code"))]

use clap::CommandFactory as _;
use crumbkit_test::{
    Allow, Examples, Failing, PathBudgets, Recoveries, Rule, Suite, Twin, Twins, Unprovoked,
};
use trew_cli::codes::{
    CI_INVALID, CI_TOO_LARGE, CI_UNREADABLE, JOBS_DUPLICATE_JOB, JOBS_INVALID, JOBS_MISSING_JOB,
    JOBS_UNKNOWN_JOB, JOBS_UNKNOWN_RESULT, JOBS_UNREADABLE, OUT_FAILED, RESULTS_DUPLICATE_ID,
    RESULTS_INVALID, RESULTS_TOO_LARGE, RESULTS_UNKNOWN_ID, RESULTS_UNREADABLE,
    STANDARDS_ADOPTED_INVALID, STANDARDS_ADOPTED_MISSING, STANDARDS_ADOPTED_OUTSIDE,
    STANDARDS_DECLARED_TWICE, STANDARDS_DUPLICATE_ID, STANDARDS_INDEX_INVALID,
    STANDARDS_INDEX_MISMATCH, STANDARDS_INDEX_MISSING, STANDARDS_INVALID, STANDARDS_LAYOUT_MISSING,
    STANDARDS_MISSING, STANDARDS_UNKNOWN_FORMAT, STANDARDS_UNKNOWN_GROUP, STANDARDS_UNKNOWN_RULE,
    STANDARDS_UNREADABLE,
};
use trew_cli::{CODES, Cli, TOOL};

/// The directory that each run of an example, a twin or a recovery starts
/// in, a fresh copy of it each time. Its standards.toml declares two rules
/// and two jobs, `results.json` passes both rules and `needs.json` both
/// jobs; `results/` holds one results file for each refusal of a results
/// file, and `needs/` one needs document for each refusal of one.
const FIXTURE: &str = "tests/fixtures/example";

/// trew's built binary and the directory of its golden files.
const EXAMPLES: Examples<'_> = Examples::new(
    env!("CARGO_BIN_EXE_trew"),
    "tests/golden/conventions/examples",
)
.allow(ALLOW)
.fresh_dir(FIXTURE)
.env(&[("PATH", "/usr/bin:/bin")]);

/// `report` of a results file that is not JSON.
const NOT_JSON: Failing<'_> = Failing::new(
    RESULTS_INVALID,
    &["report", "--results", "results/not-json.json"],
);

/// `report` of a results file that names an undeclared rule.
const UNKNOWN_ID: Failing<'_> = Failing::new(
    RESULTS_UNKNOWN_ID,
    &["report", "--results", "results/unknown-id.json"],
);

/// `report` of a results file that gives one rule twice.
const DUPLICATE_ID: Failing<'_> = Failing::new(
    RESULTS_DUPLICATE_ID,
    &["report", "--results", "results/duplicate-id.json"],
);

/// `report` of a results file that does not exist.
const NO_FILE: Failing<'_> = Failing::new(
    RESULTS_UNREADABLE,
    &["report", "--results", "results/none.json"],
);

/// `report --out` into a folder that does not exist.
const NO_FOLDER: Failing<'_> =
    Failing::new(OUT_FAILED, &["report", "--out", "nowhere/compliance.json"]);

/// `results from-jobs` of a needs document that does not exist.
const NO_NEEDS: Failing<'_> = Failing::new(
    JOBS_UNREADABLE,
    &["results", "from-jobs", "--needs", "needs/none.json"],
);

/// `results from-jobs` of a needs document that is not JSON.
const NEEDS_NOT_JSON: Failing<'_> = Failing::new(
    JOBS_INVALID,
    &["results", "from-jobs", "--needs", "needs/not-json.json"],
);

/// `results from-jobs` of a needs document that names a job twice.
const DUPLICATE_JOB: Failing<'_> = Failing::new(
    JOBS_DUPLICATE_JOB,
    &[
        "results",
        "from-jobs",
        "--needs",
        "needs/duplicate-job.json",
    ],
);

/// `results from-jobs` of a needs document that names a job no
/// `[[job]]` names.
const UNKNOWN_JOB: Failing<'_> = Failing::new(
    JOBS_UNKNOWN_JOB,
    &["results", "from-jobs", "--needs", "needs/unknown-job.json"],
);

/// `results from-jobs` of a needs document without the job `docs`.
const MISSING_JOB: Failing<'_> = Failing::new(
    JOBS_MISSING_JOB,
    &["results", "from-jobs", "--needs", "needs/missing-job.json"],
);

/// `results from-jobs` of a needs document whose job has a result GitHub
/// does not give.
const UNKNOWN_RESULT: Failing<'_> = Failing::new(
    JOBS_UNKNOWN_RESULT,
    &[
        "results",
        "from-jobs",
        "--needs",
        "needs/unknown-result.json",
    ],
);

/// `ci cost` of job records that do not exist.
const NO_JOBS: Failing<'_> =
    Failing::new(CI_UNREADABLE, &["ci", "cost", "--jobs", "jobs/none.jsonl"]);

/// `ci cost` of a line that is not a job record.
const JOBS_NOT_JSON: Failing<'_> =
    Failing::new(CI_INVALID, &["ci", "cost", "--jobs", "jobs/not-json.jsonl"]);

/// `validate` in a folder without standards.toml.
const NO_STANDARDS: Failing<'_> =
    Failing::new(STANDARDS_MISSING, &["validate"]).dir("tests/fixtures/empty");

/// The command lines that start trew's recovery chains.
const STARTS: &[Failing<'_>] = &[
    NOT_JSON,
    UNKNOWN_ID,
    DUPLICATE_ID,
    NO_FILE,
    NO_FOLDER,
    NO_STANDARDS,
    NO_NEEDS,
    NEEDS_NOT_JSON,
    DUPLICATE_JOB,
    UNKNOWN_JOB,
    MISSING_JOB,
    UNKNOWN_RESULT,
    NO_JOBS,
    JOBS_NOT_JSON,
];

/// The words of `report` of the results file that passes both rules,
/// which each `--results` line above differs from in the file alone.
const PASSING: &[&str] = &["report", "--results", "results.json"];

/// The words of `results from-jobs` of the needs document that passes both
/// jobs, which each `--needs` line above differs from in the file alone.
const NEEDS_PASSING: &[&str] = &["results", "from-jobs", "--needs", "needs.json"];

/// The words of `ci cost` of the fixture's job records, which each
/// `--jobs` line above differs from in the file alone.
const JOBS_PASSING: &[&str] = &["ci", "cost", "--jobs", "jobs.jsonl"];

/// The lines that differ from a refused line by one word and succeed.
const PAIRS: &[Twin<'_>] = &[
    Twin::new(NO_JOBS, JOBS_PASSING),
    Twin::new(JOBS_NOT_JSON, JOBS_PASSING),
    Twin::new(NO_NEEDS, NEEDS_PASSING),
    Twin::new(NEEDS_NOT_JSON, NEEDS_PASSING),
    Twin::new(DUPLICATE_JOB, NEEDS_PASSING),
    Twin::new(UNKNOWN_JOB, NEEDS_PASSING),
    Twin::new(MISSING_JOB, NEEDS_PASSING),
    Twin::new(UNKNOWN_RESULT, NEEDS_PASSING),
    Twin::new(NOT_JSON, PASSING),
    Twin::new(UNKNOWN_ID, PASSING),
    Twin::new(DUPLICATE_ID, PASSING),
    Twin::new(NO_FILE, PASSING),
    Twin::new(NO_FOLDER, &["report", "--out", "compliance.json"]),
];

/// The reason that a refusal of standards.toml has no start or twin here.
const STANDARDS_FILE: &str = "It comes from the standards.toml in the directory trew runs in, which no word of the command line changes; tests/cli/commands.rs and the library's tests provoke it beside a twin whose standards.toml is admitted.";

/// The reason that a refusal of a `[[suite]]` has no start or twin here.
const SUITE_ENTRY: &str = "It comes from a [[suite]] of the standards.toml in the directory trew runs in, which no word of the command line changes; tests/cli/suites.rs provokes it beside a twin whose suite is admitted.";

/// The reason that a refusal of a committed index has no start or twin
/// here.
const INDEX_FILE: &str = "It comes from the index that the standards.toml in the directory trew runs in names, which no word of the command line changes; tests/cli/indexed_standard.rs provokes it beside a twin whose index is admitted.";

/// The reason that an oversized results file has no start here.
const TOO_LARGE: &str = "It needs a results file over 16 MiB, which the fixture does not carry; tests/cli/results.rs writes one beside a twin past 8 MiB that is admitted.";

/// The reason that oversized job records have no start here.
const JOBS_TOO_LARGE: &str = "It needs job records over 64 MiB, which the fixture does not carry; tests/cli/ci_cost.rs writes a file one byte past the limit.";

/// The reason that `--exclude` and `--check` take no commas.
const JOB_NAMES: &str = "GitHub job names hold commas, such as test (ubuntu, stable), so each --exclude or --check names one whole check.";

/// The codes that no start of this suite provokes.
const UNPROVOKED: &[Unprovoked<'_>] = &[
    Unprovoked::new(STANDARDS_UNREADABLE, STANDARDS_FILE),
    Unprovoked::new(STANDARDS_INVALID, STANDARDS_FILE),
    Unprovoked::new(STANDARDS_DUPLICATE_ID, STANDARDS_FILE),
    Unprovoked::new(STANDARDS_ADOPTED_OUTSIDE, STANDARDS_FILE),
    Unprovoked::new(STANDARDS_ADOPTED_MISSING, STANDARDS_FILE),
    Unprovoked::new(STANDARDS_UNKNOWN_FORMAT, STANDARDS_FILE),
    Unprovoked::new(STANDARDS_INDEX_MISSING, INDEX_FILE),
    Unprovoked::new(STANDARDS_INDEX_INVALID, INDEX_FILE),
    Unprovoked::new(STANDARDS_INDEX_MISMATCH, INDEX_FILE),
    Unprovoked::new(STANDARDS_ADOPTED_INVALID, STANDARDS_FILE),
    Unprovoked::new(STANDARDS_UNKNOWN_RULE, STANDARDS_FILE),
    Unprovoked::new(STANDARDS_DECLARED_TWICE, STANDARDS_FILE),
    Unprovoked::new(STANDARDS_UNKNOWN_GROUP, SUITE_ENTRY),
    Unprovoked::new(STANDARDS_LAYOUT_MISSING, STANDARDS_FILE),
    Unprovoked::new(RESULTS_TOO_LARGE, TOO_LARGE),
    Unprovoked::new(CI_TOO_LARGE, JOBS_TOO_LARGE),
];

/// The reason that a missing standards.toml has no twin.
const NO_STANDARDS_FILE: &str = "It comes from a directory that holds no standards.toml, which no word of the command line changes; every other run of this suite starts in a directory that holds one.";

/// The reason that `trew report --json` prints each row whole.
const REPORT_WHOLE: &str = "A rule with a word limit gives it as the field `limit`, which is no column of the text and is absent from any other row, so `--json` alone must print every field for a script to read the limit.";

/// The reason that the `self` listings have no example golden: the
/// summary of `self usage`, `self figures list` and `self runs list` names
/// the first day it reads, a week or a day before today.
const DATED: &str = "The summary names the day the window starts, which moves each day, so no golden output can pin it; tests/cli/usage.rs runs each self command against a log it wrote.";

/// trew's opt-outs from crumbkit's conventions, which every check reads.
const ALLOW: &[Allow] = &[
    Allow::untwinned(NO_STANDARDS, NO_STANDARDS_FILE),
    Allow::new(Rule::RowsWhole, "report", REPORT_WHOLE),
    Allow::option(Rule::RepeatsAndCommas, "ci cost", "--exclude", JOB_NAMES),
    Allow::option(Rule::RepeatsAndCommas, "ci minutes", "--check", JOB_NAMES),
    Allow::example("self usage", &[], DATED),
    Allow::example("self usage", &["--since", "1d"], DATED),
    Allow::example("self figures list", &[], DATED),
    Allow::example("self runs list", &[], DATED),
];

/// The settings of trew's recovery check.
const RECOVERIES: Recoveries<'_> = Recoveries::new(EXAMPLES, CODES)
    .starts(STARTS)
    .unprovoked(UNPROVOKED);

/// The settings of trew's twin check.
const TWINS: Twins<'_> = Twins::new(EXAMPLES, CODES)
    .pairs(PAIRS)
    .unprovoked(UNPROVOKED);

/// The budgets of the paths through trew's help, which are crumbkit's
/// defaults.
const PATH_BUDGETS: PathBudgets<'_> = PathBudgets::new("tests/golden/conventions/examples");

/// Everything the checks read, which `conventions!` expands to one test for
/// each check.
const SUITE: Suite<'_> = Suite::new(|| (Cli::command(), TOOL))
    .allow(ALLOW)
    // `self usage` and `self runs export` are crumbkit-usage's commands,
    // mounted at the paths crumbkit fixes for them.
    // `from-jobs` names the source of the results file it writes, and
    // `cost` and `minutes` the measures that `ci cost` and `ci minutes`
    // print.
    .verbs(&["usage", "export", "from-jobs", "cost", "minutes"])
    .goldens("tests/golden/conventions")
    .examples(EXAMPLES)
    .recoveries(RECOVERIES)
    .twins(TWINS)
    .path_budgets(PATH_BUDGETS);

crumbkit_test::conventions!(SUITE);

/// `conventions!` checks the process starts of trew-cli's own source, which
/// starts no child. trew's one child, git, starts in the trew package's
/// git.rs, so this test checks that package's source too (KIT-9).
#[test]
fn the_trew_package_starts_each_child_through_crumbkit_process() {
    crumbkit_test::check_process_starts(concat!(env!("CARGO_MANIFEST_DIR"), "/../trew"));
}

/// The short month names that crumbkit-usage prints in a day such as
/// `16 Dec`.
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Whether `text` holds a day of the month followed by a short month name,
/// such as `16 Dec.`.
fn names_a_day(text: &str) -> bool {
    let words: Vec<&str> = text.split_whitespace().collect();
    words.windows(2).any(|pair| {
        let day = pair[0]
            .parse::<u8>()
            .is_ok_and(|day| (1..=31).contains(&day));
        let month = pair[1].trim_end_matches(|c: char| c.is_ascii_punctuation());
        day && MONTHS.contains(&month)
    })
}

#[test]
fn names_a_day_finds_a_day_and_month_and_nothing_else() {
    assert!(names_a_day("0 runs since 16 Dec."));
    assert!(names_a_day("since 1 Jan"));
    assert!(!names_a_day("0 runs since today."));
    assert!(!names_a_day("Showing 25 of 37 commands."));
    assert!(!names_a_day("32 December"));
}

/// The example check compares each example's output with its golden file
/// byte for byte on every run, so a golden that names a day, such as the
/// first day of `self usage`'s 7-day window, fails once that day moves.
#[test]
fn no_example_golden_names_a_calendar_day() {
    let dir = std::path::Path::new("tests/golden/conventions/examples");
    let mut dated = Vec::new();
    for entry in std::fs::read_dir(dir).expect("the example goldens are readable") {
        let path = entry.expect("an entry of the example goldens").path();
        let text = std::fs::read_to_string(&path).expect("an example golden is text");
        if names_a_day(&text) {
            dated.push(path.display().to_string());
        }
    }
    dated.sort();
    assert!(
        dated.is_empty(),
        "these example goldens name a day: {dated:?}"
    );
}
