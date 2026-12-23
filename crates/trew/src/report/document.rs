//! The report documents: `trew/compliance-report/v1`, which `trew report --out` writes,
//! and `rules/report/v3`, the subset of Board's rules report that
//! compliance-site 0.2 reads. `trew/compliance-report/v1` is `rules/report/v3` with
//! three more results, `not_reported`, `opted_out` and `not_applicable`,
//! each rule's `reason`, `link` and `declared_by`, and the list `standards`
//! of the adopted standards' versions (ADR 14). Its id is trew's own
//! because Board owns `rules/report/v3` (ADR 11).

use jiff::Timestamp;
use serde_json::{Map, Value, json};

use self::budget::Budget;
use self::suites::Counts;
use crate::{About, Basis, Judged, JudgedSuite, PinnedStandard, Standards};

mod budget;
mod suites;
#[cfg(test)]
mod tests;

/// The root of the rule set every report names, `imposed.root`.
pub(crate) const IMPOSED_ROOT: &str = "/rules";

/// The `$type` of the report `trew report --out` writes.
pub(crate) const TREW_COMPLIANCE_REPORT_V1: &str = "trew/compliance-report/v1";

/// The words a group counts its members by in `rules/report/v3`, in the
/// report's order. trew has no contains checker, so no rule's result is
/// `lacking` and its count is always 0.
const RESULTS_V3: [&str; 15] = [
    "within",
    "over",
    "behind",
    "zero",
    "not_zero",
    "no_run",
    "stale",
    "missing_measure",
    "matched",
    "unlinked",
    "missing",
    "lacking",
    "written",
    "unmeasured",
    "unreadable",
];

/// The words that `trew/compliance-report/v1` adds to [`RESULTS_V3`].
const RESULTS_ADDED: [&str; 3] = ["not_reported", "opted_out", "not_applicable"];

/// The two documents, which share every field but what `trew/compliance-report/v1`
/// adds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Format {
    /// `rules/report/v3`, which leaves out each rule no binding measures.
    RulesV3,
    /// `trew/compliance-report/v1`.
    TrewV1,
}

impl Format {
    /// Returns the document's `$type`.
    const fn type_id(self) -> &'static str {
        match self {
            Self::RulesV3 => "rules/report/v3",
            Self::TrewV1 => TREW_COMPLIANCE_REPORT_V1,
        }
    }

    /// Returns the words a group counts its members by.
    fn results(self) -> impl Iterator<Item = &'static str> {
        let added: &[&str] = match self {
            Self::RulesV3 => &[],
            Self::TrewV1 => &RESULTS_ADDED,
        };
        RESULTS_V3.into_iter().chain(added.iter().copied())
    }
}

/// Returns the `trew/compliance-report/v1` document that compliance-site 0.3 builds
/// its page from, as JSON text ending in a newline, for the rules `judged`
/// and the `suites` of `standards` and the facts `about` of the run.
///
/// It is the document [`rules_report_v3`] describes, with these changes.
/// `$type` is `trew/compliance-report/v1`. A rule that no binding measures has the
/// result `not_reported`, `opted_out` or `not_applicable`, a null
/// `requirement`, and is in its standard's group and its concern group.
/// Every rule has `reason`, `link` and `declared_by`: for an opted-out or
/// not-applicable rule, the reason, the link or null, and
/// `standards.toml` or `profile`; for any other rule, null. A group counts
/// the three results too. A member with one of the three results does not
/// change the group's state, so a group whose measured rules all pass stays
/// `passing` beside a `not_reported` member, and a group with only such
/// members and no suite is `not_reached`. `standards` lists each
/// [`PinnedStandard`] of `standards` with its `standard`, `source`,
/// `version` and `commit`, the last three null when trew cannot read them,
/// and is empty when the repository adopts no standard.
#[must_use]
pub fn trew_compliance_report_v1(
    about: &About,
    standards: &Standards,
    judged: &[Judged],
    suites: &[JudgedSuite],
) -> Vec<u8> {
    bytes(&document(Format::TrewV1, about, standards, judged, suites))
}

/// Returns the `rules/report/v3` subset that compliance-site 0.2 reads, as
/// JSON text ending in a newline, for the rules `judged` and the `suites`
/// of `standards` and the facts `about` of the run. It leaves out each rule
/// that no binding measures, because `rules/report/v3` has no result for
/// it; [`trew_compliance_report_v1`] writes them.
///
/// Each rule is `/rules/<group>/<id>`, from the imposed set; its `result` is
/// `within`, `over`, `unreadable`, `stale` or `no_run`. A rule with a word
/// limit has a budget checker whose `max` is the declared limit. Its `used`
/// and `max` are those of the file furthest over its limit, or else nearest
/// to it, or null and the declared limit when the rule is unreadable. Its
/// `files` and `over` list at most 20 files each, and `omitted` counts the
/// rest. No reason for a replaced limit is written. Any other rule has no
/// checker, so the page shows it in its written section. Each group is
/// `/rules/groups/<name>`. An adopted rule's `groups` names its standard,
/// then its concern group when trew's index names one, and a group counts
/// every rule whose `groups` names it.
///
/// Each suite is `/suites/<repository>-<name>`, with the repository's name
/// without its owner. Its run is this one: `finished` is `generated`, and
/// `commit` is the report's. A suite with no run has a null `run`, and the
/// code of its first case that did not run. A group counts every suite
/// whose `groups` names it. A failed suite makes the group `failing`, and
/// one with no run makes it `stale` unless something worse does.
///
/// `board.version` is `trew <version>`, which is not the number Board's own
/// schema asks for, `board.rules_from` is standards.toml's `set`, and
/// `board.rules_commit` is [`Standards::set_commit`]. Every other field is
/// empty, zero or null.
#[must_use]
#[deprecated(
    since = "0.5.0",
    note = "trew writes trew/compliance-report/v1, which trew_compliance_report_v1 returns; compliance-site 0.3 reads it"
)]
pub fn rules_report_v3(
    about: &About,
    standards: &Standards,
    judged: &[Judged],
    suites: &[JudgedSuite],
) -> Vec<u8> {
    let measured: Vec<Judged> = judged
        .iter()
        .filter(|rule| !rule.verdict.is_unbound())
        .cloned()
        .collect();
    bytes(&document(
        Format::RulesV3,
        about,
        standards,
        &measured,
        suites,
    ))
}

/// Returns `document` as pretty JSON text ending in a newline.
fn bytes(document: &Value) -> Vec<u8> {
    // Serializing a `Value` cannot fail: every key is a string.
    let mut bytes = serde_json::to_vec_pretty(document).unwrap_or_default();
    bytes.push(b'\n');
    bytes
}

/// Returns the report's document in `format`.
fn document(
    format: Format,
    about: &About,
    standards: &Standards,
    judged: &[Judged],
    suites: &[JudgedSuite],
) -> Value {
    let mut document = json!({
        "$type": format.type_id(),
        "generated": time(about.generated),
        "repository": {
            "name": about.repository,
            "commit": about.commit,
            "committed": about.committed.map(time),
            "uncommitted": about.uncommitted,
        },
        "board": {
            "version": about.program,
            "rules_from": about.set,
            "rules_commit": standards.set_commit,
        },
        "source_run": about.source_run.as_ref().map(|run| json!({
            "repository": run.repository,
            "run_id": run.run_id,
            "run_number": run.run_number,
            "commit": run.commit,
        })),
        "imposed": { "root": IMPOSED_ROOT },
        "rules": judged.iter().map(|judged| rule(format, judged)).collect::<Vec<_>>(),
        "groups": groups(format, standards, judged, suites),
        "suites": suites.iter().map(|judged| suites::suite(about, judged)).collect::<Vec<_>>(),
        "drift": { "extra": [], "differs": [], "not_reached": [] },
        "refused": [],
    });
    if format == Format::TrewV1
        && let Value::Object(fields) = &mut document
    {
        let pinned: Vec<Value> = standards.pinned.iter().map(pinned_standard).collect();
        fields.insert("standards".to_owned(), Value::Array(pinned));
    }
    document
}

/// Returns the report's entry of the adopted standard `pinned`.
fn pinned_standard(pinned: &PinnedStandard) -> Value {
    json!({
        "standard": pinned.standard,
        "source": pinned.source,
        "version": pinned.version,
        "commit": pinned.commit,
    })
}

/// Returns `at` as the report writes times, in whole seconds of UTC.
fn time(at: Timestamp) -> String {
    format!("{at:.0}")
}

/// Returns the report's row of `result` in `format`.
fn rule(format: Format, result: &Judged) -> Value {
    let code = result.code().map(|code| code.as_str().to_owned());
    let budget = Budget::of(result);
    let requirement = (!result.verdict.is_unbound()).then_some(&result.text);
    let mut row = json!({
        "id": format!("{IMPOSED_ROOT}/{}/{}", result.group, result.id),
        "source": "imposed",
        "groups": std::iter::once(&result.group)
            .chain(&result.concern)
            .map(|name| group_id(name))
            .collect::<Vec<_>>(),
        "requirement": requirement,
        "purpose": Value::Null,
        "kind": "standing",
        "show": "failing",
        "checker": budget.checker,
        "targets": [],
        "judged_by": Value::Null,
        "owed_by": Value::Null,
        "result": result.verdict.word(),
        "code": code,
        "used": budget.used,
        "max": budget.max,
        "files": budget.files.listed,
        "over": budget.over.listed,
        "behind": [],
        "pins": [],
        "findings": [],
        "over_level": [],
        "too_deep": [],
        "unreached": [],
        "broken_links": [],
        "missing": [],
        // trew has no contains checker, so no rule lists an expression its
        // files lack, and none is left out.
        "lacking": [],
        "omitted": {
            "files": budget.files.omitted, "over": budget.over.omitted, "behind": 0, "pins": 0, "findings": 0,
            "over_level": 0, "too_deep": 0, "unreached": 0, "broken_links": 0, "lacking": 0,
        },
        "zero": Value::Null,
    });
    if format == Format::TrewV1
        && let Value::Object(fields) = &mut row
    {
        let declaration = match &result.basis {
            Basis::Declared(declaration) => Some(declaration),
            Basis::Result(_) | Basis::Review { .. } | Basis::Unaccounted => None,
        };
        fields.insert(
            "reason".to_owned(),
            json!(declaration.map(|declared| &declared.reason)),
        );
        fields.insert(
            "link".to_owned(),
            json!(declaration.and_then(|declared| declared.link.as_ref())),
        );
        fields.insert(
            "declared_by".to_owned(),
            json!(declaration.map(|declared| declared.by.word())),
        );
    }
    row
}

/// Returns the path of the group `name`.
fn group_id(name: &str) -> String {
    format!("{IMPOSED_ROOT}/groups/{name}")
}

/// Returns each group's row in `format`, with its counts and the state
/// they roll up to.
fn groups(
    format: Format,
    standards: &Standards,
    judged: &[Judged],
    suites: &[JudgedSuite],
) -> Vec<Value> {
    standards
        .groups
        .iter()
        .map(|group| {
            let mut counts = Map::new();
            for word in format.results() {
                let count = judged
                    .iter()
                    .filter(|rule| {
                        (rule.group == group.name
                            || rule.concern.as_deref() == Some(group.name.as_str()))
                            && rule.verdict.word() == word
                    })
                    .count();
                counts.insert(word.to_owned(), json!(count));
            }
            let count = |word: &str| counts.get(word).and_then(Value::as_u64).unwrap_or(0);
            let suites = Counts::of(&group.name, suites);
            // A rule that no binding measures is listed and counted by its
            // result, but it neither makes a group stale nor passing: an
            // opted-out or not-applicable rule does not reach the
            // repository, and a not-reported one is listed, not counted
            // against the group.
            let members: u64 = format
                .results()
                .filter(|word| !RESULTS_ADDED.contains(word))
                .map(count)
                .sum();
            let state = if count("over") > 0 || suites.fail > 0 {
                "failing"
            } else if count("unreadable") > 0 {
                "unreadable"
            } else if count("stale") + count("no_run") > 0 || suites.no_run > 0 {
                "stale"
            } else if members > 0 || suites.pass > 0 {
                "passing"
            } else {
                "not_reached"
            };
            json!({
                "id": group_id(&group.name),
                "title": group.title,
                "state": state,
                "counts": counts,
                "suites": suites.value(),
            })
        })
        .collect()
}
