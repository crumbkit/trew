//! The failure codes that trew's command line can end a run with. Every
//! one exits with 1; a command line that clap refuses exits with 2.

use crumbkit::Code;

/// There is no standards.toml.
pub const STANDARDS_MISSING: Code<'static> = Code::from_spelling("trew::standards::missing");
/// standards.toml, an adopted file, an index or a layout folder cannot be
/// read.
pub const STANDARDS_UNREADABLE: Code<'static> = Code::from_spelling("trew::standards::unreadable");
/// standards.toml is not TOML, holds an unknown key or breaks its schema,
/// such as a blank reason of an `[[opt_out]]`.
pub const STANDARDS_INVALID: Code<'static> = Code::from_spelling("trew::standards::invalid");
/// A rule id, group name, suite name or job name is given twice.
pub const STANDARDS_DUPLICATE_ID: Code<'static> =
    Code::from_spelling("trew::standards::duplicate_id");
/// An adopted file's or index's path leaves the repository.
pub const STANDARDS_ADOPTED_OUTSIDE: Code<'static> =
    Code::from_spelling("trew::standards::adopted_outside");
/// An adopted file does not exist.
pub const STANDARDS_ADOPTED_MISSING: Code<'static> =
    Code::from_spelling("trew::standards::adopted_missing");
/// An adopted file's schema is not `<standard>/adoption/v1`.
pub const STANDARDS_UNKNOWN_FORMAT: Code<'static> =
    Code::from_spelling("trew::standards::unknown_format");
/// An adopted map's index does not exist.
pub const STANDARDS_INDEX_MISSING: Code<'static> =
    Code::from_spelling("trew::standards::index_missing");
/// An adopted map's index is not TOML, is of version 1 or breaks its
/// schema.
pub const STANDARDS_INDEX_INVALID: Code<'static> =
    Code::from_spelling("trew::standards::index_invalid");
/// An index is of another standard than its adopted map.
pub const STANDARDS_INDEX_MISMATCH: Code<'static> =
    Code::from_spelling("trew::standards::index_mismatch");
/// An adopted file breaks its schema.
pub const STANDARDS_ADOPTED_INVALID: Code<'static> =
    Code::from_spelling("trew::standards::adopted_invalid");
/// A review names a rule that nothing declares, or an `[[opt_out]]` or
/// `[[not_applicable]]` entry a rule outside the adopted profiles.
pub const STANDARDS_UNKNOWN_RULE: Code<'static> =
    Code::from_spelling("trew::standards::unknown_rule");
/// An `[[opt_out]]` or `[[not_applicable]]` entry names a rule that a map
/// binds or that another entry names.
pub const STANDARDS_DECLARED_TWICE: Code<'static> =
    Code::from_spelling("trew::standards::declared_twice");
/// A suite names a group that no index titles and no `[[group]]` declares.
pub const STANDARDS_UNKNOWN_GROUP: Code<'static> =
    Code::from_spelling("trew::standards::unknown_group");
/// A layout folder does not exist.
pub const STANDARDS_LAYOUT_MISSING: Code<'static> =
    Code::from_spelling("trew::standards::layout_missing");
/// A results file cannot be read.
pub const RESULTS_UNREADABLE: Code<'static> = Code::from_spelling("trew::results::unreadable");
/// A results file is larger than 16 MiB.
pub const RESULTS_TOO_LARGE: Code<'static> = Code::from_spelling("trew::results::too_large");
/// A results file is not JSON or breaks its schema.
pub const RESULTS_INVALID: Code<'static> = Code::from_spelling("trew::results::invalid");
/// A results file names a rule or case that standards.toml does not declare.
pub const RESULTS_UNKNOWN_ID: Code<'static> = Code::from_spelling("trew::results::unknown_id");
/// A results file gives one rule or case twice.
pub const RESULTS_DUPLICATE_ID: Code<'static> = Code::from_spelling("trew::results::duplicate_id");
/// The `needs` document of `trew results from-jobs` cannot be read.
pub const JOBS_UNREADABLE: Code<'static> = Code::from_spelling("trew::jobs::unreadable");
/// The `needs` document is not JSON, not GitHub's `toJSON(needs)`, or
/// larger than 16 MiB.
pub const JOBS_INVALID: Code<'static> = Code::from_spelling("trew::jobs::invalid");
/// The `needs` document names one job twice.
pub const JOBS_DUPLICATE_JOB: Code<'static> = Code::from_spelling("trew::jobs::duplicate_job");
/// The `needs` document names a job that no `[[job]]` names.
pub const JOBS_UNKNOWN_JOB: Code<'static> = Code::from_spelling("trew::jobs::unknown_job");
/// A `[[job]]` names a job that the `needs` document does not.
pub const JOBS_MISSING_JOB: Code<'static> = Code::from_spelling("trew::jobs::missing_job");
/// A job's result is none of `success`, `failure`, `cancelled`,
/// `skipped` and `abandoned`.
pub const JOBS_UNKNOWN_RESULT: Code<'static> = Code::from_spelling("trew::jobs::unknown_result");
/// The job records of `trew ci cost` cannot be read.
pub const CI_UNREADABLE: Code<'static> = Code::from_spelling("trew::ci::unreadable");
/// A line of the job records is not a GitHub Actions job record.
pub const CI_INVALID: Code<'static> = Code::from_spelling("trew::ci::invalid");
/// The job records are larger than 64 MiB.
pub const CI_TOO_LARGE: Code<'static> = Code::from_spelling("trew::ci::too_large");
/// The report could not be written to `--out`.
pub const OUT_FAILED: Code<'static> = Code::from_spelling("trew::reports::out_failed");

/// Every code a run of trew's command line can end with.
pub const CODES: &[Code<'static>] = &[
    STANDARDS_MISSING,
    STANDARDS_UNREADABLE,
    STANDARDS_INVALID,
    STANDARDS_DUPLICATE_ID,
    STANDARDS_ADOPTED_OUTSIDE,
    STANDARDS_ADOPTED_MISSING,
    STANDARDS_UNKNOWN_FORMAT,
    STANDARDS_INDEX_MISSING,
    STANDARDS_INDEX_INVALID,
    STANDARDS_INDEX_MISMATCH,
    STANDARDS_ADOPTED_INVALID,
    STANDARDS_UNKNOWN_RULE,
    STANDARDS_DECLARED_TWICE,
    STANDARDS_UNKNOWN_GROUP,
    STANDARDS_LAYOUT_MISSING,
    RESULTS_UNREADABLE,
    RESULTS_TOO_LARGE,
    RESULTS_INVALID,
    RESULTS_UNKNOWN_ID,
    RESULTS_DUPLICATE_ID,
    JOBS_UNREADABLE,
    JOBS_INVALID,
    JOBS_DUPLICATE_JOB,
    JOBS_UNKNOWN_JOB,
    JOBS_MISSING_JOB,
    JOBS_UNKNOWN_RESULT,
    CI_UNREADABLE,
    CI_INVALID,
    CI_TOO_LARGE,
    OUT_FAILED,
];
