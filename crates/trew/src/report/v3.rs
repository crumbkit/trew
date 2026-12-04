//! The `rules/report/v3` document: the subset of Board's rules report that
//! compliance-site's build reads, so the compliance page builds from
//! trew's output unchanged.

use jiff::Timestamp;
use serde_json::{Map, Value, json};

use crate::{About, Judged, Standards};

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
/// JSON text ending in a newline, for the rules `judged` of `standards`
/// and the facts `about` of the run.
///
/// Each rule is `/rules/<group>/<id>`, from the imposed set, with no
/// checker, so the page shows it in its written section; its `result` is
/// `within`, `over`, `unreadable`, `stale` or `no_run`. Each group is
/// `/rules/groups/<name>`. An adopted rule's `groups` names its standard,
/// then its concern group when trew's index names one, and a group counts
/// every rule whose `groups` names it. `board.version` is `trew <version>`, which is
/// not the number Board's own schema asks for, and `board.rules_from` is
/// standards.toml's `set`. Every other field is empty, zero or null.
#[must_use]
pub fn rules_report_v3(about: &About, standards: &Standards, judged: &[Judged]) -> Vec<u8> {
    // Serializing a `Value` cannot fail: every key is a string.
    let mut bytes =
        serde_json::to_vec_pretty(&document(about, standards, judged)).unwrap_or_default();
    bytes.push(b'\n');
    bytes
}

/// Returns the report's document.
fn document(about: &About, standards: &Standards, judged: &[Judged]) -> Value {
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
            "rules_commit": Value::Null,
        },
        "source_run": about.source_run.as_ref().map(|run| json!({
            "repository": run.repository,
            "run_id": run.run_id,
            "run_number": run.run_number,
            "commit": run.commit,
        })),
        "imposed": { "root": IMPOSED_ROOT },
        "rules": judged.iter().map(rule).collect::<Vec<_>>(),
        "groups": groups(standards, judged),
        "suites": [],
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
        "checker": Value::Null,
        "targets": [],
        "judged_by": Value::Null,
        "owed_by": Value::Null,
        "result": result.verdict.word(),
        "code": code,
        "used": Value::Null,
        "max": Value::Null,
        "files": [],
        "over": [],
        "behind": [],
        "pins": [],
        "findings": [],
        "over_level": [],
        "too_deep": [],
        "unreached": [],
        "broken_links": [],
        "missing": [],
        "omitted": {
            "files": 0, "over": 0, "behind": 0, "pins": 0, "findings": 0,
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
fn groups(standards: &Standards, judged: &[Judged]) -> Vec<Value> {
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
            let members: u64 = RESULTS.iter().map(|word| count(word)).sum();
            let state = if count("over") > 0 {
                "failing"
            } else if count("unreadable") > 0 {
                "unreadable"
            } else if count("stale") + count("no_run") > 0 {
                "stale"
            } else if members > 0 {
                "passing"
            } else {
                "not_reached"
            };
            json!({
                "id": group_id(&group.name),
                "title": group.title,
                "state": state,
                "counts": counts,
                "suites": { "pass": 0, "fail": 0, "no_run": 0 },
            })
        })
        .collect()
}
