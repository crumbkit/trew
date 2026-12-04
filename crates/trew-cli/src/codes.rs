//! The failure codes that trew's command line can end a run with. Every
//! one exits with 1; a command line that clap refuses exits with 2.

use crumbkit::Code;

/// There is no standards.toml.
pub const STANDARDS_MISSING: Code<'static> = Code::from_spelling("trew::standards::missing");
/// standards.toml, an adopted file, an index or a layout folder cannot be
/// read.
pub const STANDARDS_UNREADABLE: Code<'static> = Code::from_spelling("trew::standards::unreadable");
/// standards.toml is not TOML, holds an unknown key or breaks its schema.
pub const STANDARDS_INVALID: Code<'static> = Code::from_spelling("trew::standards::invalid");
/// A rule id or group name is given twice.
pub const STANDARDS_DUPLICATE_ID: Code<'static> =
    Code::from_spelling("trew::standards::duplicate_id");
/// An adopted file's or index's path leaves the repository.
pub const STANDARDS_ADOPTED_OUTSIDE: Code<'static> =
    Code::from_spelling("trew::standards::adopted_outside");
/// An adopted file does not exist.
pub const STANDARDS_ADOPTED_MISSING: Code<'static> =
    Code::from_spelling("trew::standards::adopted_missing");
/// trew reads no adoption map with an adopted file's schema, and the
/// `[[adopt]]` entry names no index.
pub const STANDARDS_UNKNOWN_FORMAT: Code<'static> =
    Code::from_spelling("trew::standards::unknown_format");
/// An adopted map's index does not exist.
pub const STANDARDS_INDEX_MISSING: Code<'static> =
    Code::from_spelling("trew::standards::index_missing");
/// An adopted map's index is not TOML or breaks its schema.
pub const STANDARDS_INDEX_INVALID: Code<'static> =
    Code::from_spelling("trew::standards::index_invalid");
/// An index is of another standard than its adopted map.
pub const STANDARDS_INDEX_MISMATCH: Code<'static> =
    Code::from_spelling("trew::standards::index_mismatch");
/// An index names a built-in standard, or a built-in standard's map names
/// an index.
pub const STANDARDS_INDEX_BUILT_IN: Code<'static> =
    Code::from_spelling("trew::standards::index_built_in");
/// An adopted file breaks its schema.
pub const STANDARDS_ADOPTED_INVALID: Code<'static> =
    Code::from_spelling("trew::standards::adopted_invalid");
/// A review names a rule that nothing declares.
pub const STANDARDS_UNKNOWN_RULE: Code<'static> =
    Code::from_spelling("trew::standards::unknown_rule");
/// A layout folder does not exist.
pub const STANDARDS_LAYOUT_MISSING: Code<'static> =
    Code::from_spelling("trew::standards::layout_missing");
/// A results file cannot be read.
pub const RESULTS_UNREADABLE: Code<'static> = Code::from_spelling("trew::results::unreadable");
/// A results file is larger than 16 MiB.
pub const RESULTS_TOO_LARGE: Code<'static> = Code::from_spelling("trew::results::too_large");
/// A results file is not JSON or breaks its schema.
pub const RESULTS_INVALID: Code<'static> = Code::from_spelling("trew::results::invalid");
/// A results file names a rule that standards.toml does not declare.
pub const RESULTS_UNKNOWN_ID: Code<'static> = Code::from_spelling("trew::results::unknown_id");
/// A results file gives one rule twice.
pub const RESULTS_DUPLICATE_ID: Code<'static> = Code::from_spelling("trew::results::duplicate_id");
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
    STANDARDS_INDEX_BUILT_IN,
    STANDARDS_ADOPTED_INVALID,
    STANDARDS_UNKNOWN_RULE,
    STANDARDS_LAYOUT_MISSING,
    RESULTS_UNREADABLE,
    RESULTS_TOO_LARGE,
    RESULTS_INVALID,
    RESULTS_UNKNOWN_ID,
    RESULTS_DUPLICATE_ID,
    OUT_FAILED,
];
