//! The failure codes that trew's command line can end a run with.

use crumbkit::Code;

/// There is no standards.toml.
pub(super) const STANDARDS_MISSING: Code<'static> = Code::from_spelling("trew::standards::missing");
/// standards.toml, or an adopted file, cannot be read from disk.
pub(super) const STANDARDS_UNREADABLE: Code<'static> =
    Code::from_spelling("trew::standards::unreadable");
/// standards.toml is not TOML or breaks its schema.
pub(super) const STANDARDS_INVALID: Code<'static> = Code::from_spelling("trew::standards::invalid");
/// standards.toml has a `[layout]` table.
pub(super) const STANDARDS_LAYOUT: Code<'static> =
    Code::from_spelling("trew::standards::layout_unsupported");
/// A check names a kind this trew does not know.
pub(super) const STANDARDS_UNKNOWN_KIND: Code<'static> =
    Code::from_spelling("trew::standards::unknown_kind");
/// An import names a kind this trew does not know.
pub(super) const STANDARDS_UNKNOWN_SOURCE: Code<'static> =
    Code::from_spelling("trew::standards::unknown_source");
/// A rule id or import name is given twice.
pub(super) const STANDARDS_DUPLICATE_ID: Code<'static> =
    Code::from_spelling("trew::standards::duplicate_id");
/// An adopted file's path leaves the repository.
pub(super) const STANDARDS_ADOPTED_OUTSIDE: Code<'static> =
    Code::from_spelling("trew::standards::adopted_outside");
/// An adopted file does not exist.
pub(super) const STANDARDS_ADOPTED_MISSING: Code<'static> =
    Code::from_spelling("trew::standards::adopted_missing");
/// No format of this trew reads an adopted file's schema.
pub(super) const STANDARDS_UNKNOWN_FORMAT: Code<'static> =
    Code::from_spelling("trew::standards::unknown_format");
/// An adopted file's format refuses it.
pub(super) const STANDARDS_ADOPTED_INVALID: Code<'static> =
    Code::from_spelling("trew::standards::adopted_invalid");
/// The binary registers two formats with one schema.
pub(super) const DUPLICATE_FORMAT: Code<'static> =
    Code::from_spelling("trew::standards::duplicate_format");
/// The binary registers two rule sources of one kind.
pub(super) const DUPLICATE_SOURCE: Code<'static> =
    Code::from_spelling("trew::imports::duplicate_kind");
/// The binary registers two check kinds with one name.
pub(super) const DUPLICATE_CHECK: Code<'static> =
    Code::from_spelling("trew::checks::duplicate_kind");
/// The binary registers two writers with one name.
pub(super) const DUPLICATE_WRITER: Code<'static> =
    Code::from_spelling("trew::reports::duplicate_writer");
/// `--rule` names no rule.
pub(super) const UNKNOWN_RULE: Code<'static> = Code::from_spelling("trew::checks::unknown_rule");
/// `--format` names no writer.
pub(super) const UNKNOWN_FORMAT: Code<'static> =
    Code::from_spelling("trew::reports::unknown_format");
/// The writer could not make the output.
pub(super) const WRITE_FAILED: Code<'static> = Code::from_spelling("trew::reports::write_failed");
/// The output could not be written to `--out`.
pub(super) const OUT_FAILED: Code<'static> = Code::from_spelling("trew::reports::out_failed");

/// The codes of declarations that cannot be read, which exit with 2.
pub(super) const STANDARDS: &[Code<'static>] = &[
    STANDARDS_MISSING,
    STANDARDS_UNREADABLE,
    STANDARDS_INVALID,
    STANDARDS_LAYOUT,
    STANDARDS_UNKNOWN_KIND,
    STANDARDS_UNKNOWN_SOURCE,
    STANDARDS_DUPLICATE_ID,
    STANDARDS_ADOPTED_OUTSIDE,
    STANDARDS_ADOPTED_MISSING,
    STANDARDS_UNKNOWN_FORMAT,
    STANDARDS_ADOPTED_INVALID,
];

/// Every code a run of trew's command line can end with.
pub const CODES: &[Code<'static>] = &[
    STANDARDS_MISSING,
    STANDARDS_UNREADABLE,
    STANDARDS_INVALID,
    STANDARDS_LAYOUT,
    STANDARDS_UNKNOWN_KIND,
    STANDARDS_UNKNOWN_SOURCE,
    STANDARDS_DUPLICATE_ID,
    STANDARDS_ADOPTED_OUTSIDE,
    STANDARDS_ADOPTED_MISSING,
    STANDARDS_UNKNOWN_FORMAT,
    STANDARDS_ADOPTED_INVALID,
    DUPLICATE_FORMAT,
    DUPLICATE_SOURCE,
    DUPLICATE_CHECK,
    DUPLICATE_WRITER,
    UNKNOWN_RULE,
    UNKNOWN_FORMAT,
    WRITE_FAILED,
    OUT_FAILED,
];
