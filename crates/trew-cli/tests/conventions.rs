//! The convention tests of the `trew` command, which hold its command tree,
//! tool record, failure codes, recoveries and twins to crumbkit's
//! conventions with crumbkit-test (CLI-6).
//!
//! They live in an integration test because the checks that run examples,
//! recoveries and twins run the built binary, whose path cargo sets only
//! for integration tests. `SNAPSHOTS=overwrite cargo nextest run -p
//! trew-cli --test conventions` writes and rewrites the golden files.

#![cfg(test)]

use clap::CommandFactory as _;
use crumbkit_test::{
    Allow, Examples, Failing, PathBudgets, Recoveries, Rule, Suite, Twin, Twins, Unprovoked,
};
use trew_cli::codes::{
    OUT_FAILED, RESULTS_DUPLICATE_ID, RESULTS_INVALID, RESULTS_TOO_LARGE, RESULTS_UNKNOWN_ID,
    RESULTS_UNREADABLE, STANDARDS_ADOPTED_INVALID, STANDARDS_ADOPTED_MISSING,
    STANDARDS_ADOPTED_OUTSIDE, STANDARDS_DECLARED_TWICE, STANDARDS_DUPLICATE_ID,
    STANDARDS_INDEX_INVALID, STANDARDS_INDEX_MISMATCH, STANDARDS_INDEX_MISSING, STANDARDS_INVALID,
    STANDARDS_LAYOUT_MISSING, STANDARDS_MISSING, STANDARDS_UNKNOWN_FORMAT, STANDARDS_UNKNOWN_GROUP,
    STANDARDS_UNKNOWN_RULE, STANDARDS_UNREADABLE,
};
use trew_cli::{CODES, Cli, TOOL};

/// The directory that each run of an example, a twin or a recovery starts
/// in, a fresh copy of it each time. Its standards.toml declares two rules,
/// and `results.json` passes both; `results/` holds one results file for
/// each refusal of a results file.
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
];

/// The words of `report` of the results file that passes both rules,
/// which each `--results` line above differs from in the file alone.
const PASSING: &[&str] = &["report", "--results", "results.json"];

/// The lines that differ from a refused line by one word and succeed.
const PAIRS: &[Twin<'_>] = &[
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
];

/// The reason that a missing standards.toml has no twin.
const NO_STANDARDS_FILE: &str = "It comes from a directory that holds no standards.toml, which no word of the command line changes; every other run of this suite starts in a directory that holds one.";

/// The reason that `trew report --json` prints each row whole.
const REPORT_WHOLE: &str = "A rule with a word limit gives it as the field `limit`, which is no column of the text and is absent from any other row, so `--json` alone must print every field for a script to read the limit.";

/// trew's opt-outs from crumbkit's conventions, which every check reads.
const ALLOW: &[Allow] = &[
    Allow::untwinned(NO_STANDARDS, NO_STANDARDS_FILE),
    Allow::new(Rule::RowsWhole, "report", REPORT_WHOLE),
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
    .verbs(&["usage", "export"])
    .goldens("tests/golden/conventions")
    .examples(EXAMPLES)
    .recoveries(RECOVERIES)
    .twins(TWINS)
    .path_budgets(PATH_BUDGETS);

crumbkit_test::conventions!(SUITE);
