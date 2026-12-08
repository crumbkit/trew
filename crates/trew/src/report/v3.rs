//! The `rules/report/v3` document: the subset of Board's rules report that
//! compliance-site's build reads, so the compliance page builds from
//! trew's output unchanged.

use jiff::Timestamp;
use serde_json::{Map, Value, json};

use self::budget::Budget;
use self::suites::Counts;
use crate::{About, Judged, JudgedSuite, Standards};

mod budget;
mod suites;
#[cfg(test)]
mod tests;

/// The root of the rule set every report names, `imposed.root`.
pub(crate) const IMPOSED_ROOT: &str = "/rules";

/// The words a group counts its members by, in the report's order.
const RESULTS: [&str; 14] = [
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
    "written",
    "unmeasured",
    "unreadable",
];

/// Returns the `rules/report/v3` subset that compliance-site reads, as
/// JSON text ending in a newline, for the rules `judged` and the `suites`
/// of `standards` and the facts `about` of the run.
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
pub fn rules_report_v3(
    about: &About,
    standards: &Standards,
    judged: &[Judged],
    suites: &[JudgedSuite],
) -> Vec<u8> {
    // Serializing a `Value` cannot fail: every key is a string.
    let mut bytes =
        serde_json::to_vec_pretty(&document(about, standards, judged, suites)).unwrap_or_default();
    bytes.push(b'\n');
    bytes
}

/// Returns the report's document.
fn document(
    about: &About,
    standards: &Standards,
    judged: &[Judged],
    suites: &[JudgedSuite],
) -> Value {
    json!({
        "$type": "rules/report/v3",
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
        "rules": judged.iter().map(rule).collect::<Vec<_>>(),
        "groups": groups(standards, judged, suites),
        "suites": suites.iter().map(|judged| suites::suite(about, judged)).collect::<Vec<_>>(),
        "drift": { "extra": [], "differs": [], "not_reached": [] },
        "refused": [],
    })
}

/// Returns `at` as the report writes times, in whole seconds of UTC.
fn time(at: Timestamp) -> String {
    format!("{at:.0}")
}

/// Returns the report's row of `result`.
fn rule(result: &Judged) -> Value {
    let code = result.code().map(|code| code.as_str().to_owned());
    let budget = Budget::of(result);
    json!({
        "id": format!("{IMPOSED_ROOT}/{}/{}", result.group, result.id),
        "source": "imposed",
        "groups": std::iter::once(&result.group)
            .chain(&result.concern)
            .map(|name| group_id(name))
            .collect::<Vec<_>>(),
        "requirement": result.text,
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
        "omitted": {
            "files": budget.files.omitted, "over": budget.over.omitted, "behind": 0, "pins": 0, "findings": 0,
            "over_level": 0, "too_deep": 0, "unreached": 0, "broken_links": 0,
        },
        "zero": Value::Null,
    })
}

/// Returns the path of the group `name`.
fn group_id(name: &str) -> String {
    format!("{IMPOSED_ROOT}/groups/{name}")
}

/// Returns each group's row, with its counts and the state they roll up
/// to.
fn groups(standards: &Standards, judged: &[Judged], suites: &[JudgedSuite]) -> Vec<Value> {
    standards
        .groups
        .iter()
        .map(|group| {
            let mut counts = Map::new();
            for word in RESULTS {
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
            let members: u64 = RESULTS.iter().map(|word| count(word)).sum();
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
