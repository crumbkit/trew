//! Fact evaluation engine with per-repo file and Cargo.lock caching.

use std::collections::{BTreeMap, HashMap};
use std::process::Command;

use serde::Serialize;

use crate::Error;
use crate::semver::{Version, is_exact_pin};
use crate::source::RepoSource;
use crate::spec::{Applies, Check, Fact, LocalWaiverFile, Spec};

/// Evaluation outcome of one fact for one repository.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Pass,
    Fail,
    Waived,
    NotApplicable,
}

/// The evaluated result of one fact on one repository.
#[derive(Debug, Clone, Serialize)]
pub struct FactResult {
    pub id: String,
    pub label: String,
    pub verdict: Verdict,
    pub observed: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// Evaluation report for one repository.
#[derive(Debug, Clone, Serialize)]
pub struct RepoReport {
    pub repo: String,
    pub passed: usize,
    pub failed: usize,
    pub waived: usize,
    pub not_applicable: usize,
    pub facts: Vec<FactResult>,
}

/// Matrix evaluation report across multiple repositories.
#[derive(Debug, Clone, Serialize)]
pub struct MatrixReport {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub standards: Option<String>,
    pub fact_ids: Vec<String>,
    pub fact_labels: Vec<String>,
    pub fact_descriptions: Vec<String>,
    pub repos: Vec<RepoReport>,
}

type LockPackages = BTreeMap<String, Vec<String>>;
type CachedLock = Result<Option<LockPackages>, String>;

struct RepoCache<'a> {
    source: &'a RepoSource,
    texts: HashMap<String, Option<String>>,
    tomls: HashMap<String, Result<Option<toml::Value>, String>>,
    cargo_lock: Option<CachedLock>,
    files: Option<Vec<String>>,
}

impl<'a> RepoCache<'a> {
    fn new(source: &'a RepoSource) -> Self {
        Self {
            source,
            texts: HashMap::new(),
            tomls: HashMap::new(),
            cargo_lock: None,
            files: None,
        }
    }

    fn read_text(&mut self, rel: &str) -> Result<Option<&str>, Error> {
        if !self.texts.contains_key(rel) {
            let text = self.source.read_to_string(rel)?;
            self.texts.insert(rel.to_owned(), text);
        }
        Ok(self.texts.get(rel).and_then(|v| v.as_deref()))
    }

    fn read_toml(&mut self, rel: &str) -> Result<Option<&toml::Value>, String> {
        if !self.tomls.contains_key(rel) {
            let parsed = match self.read_text(rel) {
                Ok(Some(text)) => toml::from_str::<toml::Value>(text)
                    .map(Some)
                    .map_err(|err| format!("{rel}: invalid TOML ({err})")),
                Ok(None) => Ok(None),
                Err(err) => Err(err.to_string()),
            };
            self.tomls.insert(rel.to_owned(), parsed);
        }
        match self.tomls.get(rel) {
            Some(Ok(val)) => Ok(val.as_ref()),
            Some(Err(err)) => Err(err.clone()),
            None => Ok(None),
        }
    }

    fn cargo_lock(&mut self) -> Result<Option<&BTreeMap<String, Vec<String>>>, String> {
        if self.cargo_lock.is_none() {
            let parsed = match self.read_text("Cargo.lock") {
                Ok(Some(text)) => Ok(Some(parse_cargo_lock(text))),
                Ok(None) => Ok(None),
                Err(err) => Err(err.to_string()),
            };
            self.cargo_lock = Some(parsed);
        }
        match self.cargo_lock.as_ref() {
            Some(Ok(map)) => Ok(map.as_ref()),
            Some(Err(err)) => Err(err.clone()),
            None => Ok(None),
        }
    }

    fn all_files(&mut self) -> Result<&[String], Error> {
        if self.files.is_none() {
            self.files = Some(self.source.list_files()?);
        }
        Ok(self.files.as_deref().unwrap_or(&[]))
    }
}

/// Evaluates every fact in `spec` against a single repository.
pub fn evaluate_repo(spec: &Spec, source: &RepoSource) -> Result<RepoReport, Error> {
    let mut cache = RepoCache::new(source);
    let waivers = load_waivers(spec, &mut cache)?;

    let mut results = Vec::with_capacity(spec.facts.len());
    let mut passed = 0usize;
    let mut failed = 0usize;
    let mut waived = 0usize;
    let mut not_applicable = 0usize;

    for fact in &spec.facts {
        let mut res = if !matches_applies(&fact.applies, &mut cache) {
            FactResult {
                id: fact.id.clone(),
                label: fact.column_label().to_owned(),
                verdict: Verdict::NotApplicable,
                observed: "n/a".to_owned(),
                detail: None,
            }
        } else {
            evaluate_fact(spec, fact, &mut cache)
        };

        if res.verdict == Verdict::Fail
            && let Some(reason) = waivers.get(&fact.id)
        {
            res.verdict = Verdict::Waived;
            res.detail = Some(format!("waived: {reason}"));
        }

        match res.verdict {
            Verdict::Pass => passed += 1,
            Verdict::Fail => failed += 1,
            Verdict::Waived => waived += 1,
            Verdict::NotApplicable => not_applicable += 1,
        }
        results.push(res);
    }

    Ok(RepoReport {
        repo: source.name().to_owned(),
        passed,
        failed,
        waived,
        not_applicable,
        facts: results,
    })
}

/// Evaluates every fact in `spec` across all `sources`.
pub fn evaluate_matrix(spec: &Spec, sources: &[RepoSource]) -> Result<MatrixReport, Error> {
    let mut repos = Vec::with_capacity(sources.len());
    for source in sources {
        repos.push(evaluate_repo(spec, source)?);
    }
    Ok(MatrixReport {
        standards: spec.name.clone(),
        fact_ids: spec.facts.iter().map(|f| f.id.clone()).collect(),
        fact_labels: spec
            .facts
            .iter()
            .map(|f| f.column_label().to_owned())
            .collect(),
        fact_descriptions: spec
            .facts
            .iter()
            .map(|f| f.description.clone().unwrap_or_default())
            .collect(),
        repos,
    })
}

fn load_waivers(spec: &Spec, cache: &mut RepoCache<'_>) -> Result<HashMap<String, String>, Error> {
    let mut map = HashMap::new();
    for w in &spec.waivers {
        if w.repo == cache.source.name() || w.repo == "*" {
            map.insert(w.fact.clone(), w.reason.clone());
        }
    }
    if let Some(text) = cache.read_text(".trew-waivers.toml")? {
        let parsed: LocalWaiverFile = toml::from_str(text).map_err(|err| {
            Error::new(format!(
                "{}: invalid .trew-waivers.toml: {err}",
                cache.source.name()
            ))
        })?;
        for w in parsed.waivers {
            map.insert(w.fact, w.reason);
        }
    }
    Ok(map)
}

fn matches_applies(applies: &Applies, cache: &mut RepoCache<'_>) -> bool {
    let name = cache.source.name();
    if !applies.repos.is_empty() && !applies.repos.iter().any(|r| r == name) {
        return false;
    }
    if applies.exclude_repos.iter().any(|r| r == name) {
        return false;
    }
    if let Some(path) = &applies.file_exists
        && !cache.source.exists(path)
    {
        return false;
    }
    if let Some(pkg) = &applies.cargo_lock_has {
        match cache.cargo_lock() {
            Ok(Some(lock)) if lock.contains_key(pkg) => {}
            _ => return false,
        }
    }
    true
}

fn evaluate_fact(spec: &Spec, fact: &Fact, cache: &mut RepoCache<'_>) -> FactResult {
    let (verdict, observed, detail) = match &fact.check {
        Check::TomlKey {
            file,
            key,
            equals,
            in_values,
            exists,
            exact_version_pin,
            gte_version,
            array_contains,
        } => eval_toml_key(
            cache,
            file,
            key,
            equals.as_ref(),
            in_values,
            *exists,
            *exact_version_pin,
            gte_version.as_deref(),
            array_contains.as_deref(),
        ),
        Check::JsonKey {
            file,
            key,
            equals,
            in_values,
            exists,
        } => eval_json_key(cache, file, key, equals.as_ref(), in_values, *exists),
        Check::CargoLock {
            absent,
            present,
            package,
            min_version,
            max_duplicates,
        } => eval_cargo_lock(
            cache,
            absent,
            present,
            package.as_deref(),
            min_version.as_deref(),
            *max_duplicates,
        ),
        Check::BaselineToml {
            file,
            table,
            baseline,
            required,
        } => eval_baseline_toml(spec, cache, file, table, baseline.as_deref(), required),
        Check::File {
            path,
            exists,
            absent,
            max_words,
            max_lines,
            contains,
            not_contains,
        } => eval_file(
            cache,
            path,
            *exists,
            *absent,
            *max_words,
            *max_lines,
            contains,
            not_contains,
        ),
        Check::GlobCount { pattern, max } => eval_glob_count(cache, pattern, *max),
        Check::Cmd { program, args } => eval_cmd(cache, program, args),
    };

    FactResult {
        id: fact.id.clone(),
        label: fact.column_label().to_owned(),
        verdict,
        observed,
        detail,
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "internal helper unpacking struct variant fields directly"
)]
fn eval_toml_key(
    cache: &mut RepoCache<'_>,
    file: &str,
    key: &str,
    equals: Option<&toml::Value>,
    in_values: &[toml::Value],
    exists: Option<bool>,
    exact_version_pin: bool,
    gte_version: Option<&str>,
    array_contains: Option<&str>,
) -> (Verdict, String, Option<String>) {
    let doc = match cache.read_toml(file) {
        Ok(Some(doc)) => doc,
        Ok(None) => {
            if exists == Some(false) {
                return (Verdict::Pass, "absent".to_owned(), None);
            }
            return (
                Verdict::Fail,
                "missing file".to_owned(),
                Some(format!("{file} not found")),
            );
        }
        Err(err) => return (Verdict::Fail, "parse error".to_owned(), Some(err)),
    };

    let found = lookup_toml(doc, key);
    if let Some(want_exists) = exists {
        return match (want_exists, found) {
            (true, Some(v)) => (Verdict::Pass, format_toml_val(v), None),
            (false, None) => (Verdict::Pass, "absent".to_owned(), None),
            (true, None) => (
                Verdict::Fail,
                "missing".to_owned(),
                Some(format!("{file}: missing `{key}`")),
            ),
            (false, Some(v)) => (
                Verdict::Fail,
                format_toml_val(v),
                Some(format!("{file}: `{key}` should be absent")),
            ),
        };
    }

    let Some(val) = found else {
        return (
            Verdict::Fail,
            "missing".to_owned(),
            Some(format!("{file}: missing `{key}`")),
        );
    };
    let observed = format_toml_val(val);

    if let Some(expected) = equals
        && val != expected
    {
        return (
            Verdict::Fail,
            observed.clone(),
            Some(format!(
                "{file}: `{key}` is `{observed}`, expected {}",
                format_toml_val(expected)
            )),
        );
    }

    if !in_values.is_empty() && !in_values.iter().any(|allowed| allowed == val) {
        let choices: Vec<String> = in_values.iter().map(format_toml_val).collect();
        return (
            Verdict::Fail,
            observed,
            Some(format!(
                "{file}: `{key}` must be one of [{}]",
                choices.join(", ")
            )),
        );
    }

    if exact_version_pin {
        let ok = val.as_str().is_some_and(is_exact_pin);
        if !ok {
            return (
                Verdict::Fail,
                observed,
                Some(format!("{file}: `{key}` is not an exact X.Y.Z pin")),
            );
        }
    }

    if let Some(min_str) = gte_version {
        let Some(min_ver) = Version::parse(min_str) else {
            return (
                Verdict::Fail,
                observed,
                Some(format!("invalid min version `{min_str}`")),
            );
        };
        let actual = val.as_str().and_then(Version::parse);
        match actual {
            Some(v) if v >= min_ver => {}
            _ => {
                return (
                    Verdict::Fail,
                    observed,
                    Some(format!("{file}: `{key}` must be >= {min_str}")),
                );
            }
        }
    }

    if let Some(needle) = array_contains {
        let found_item = val.as_array().is_some_and(|arr| {
            arr.iter().any(|item| {
                item.as_str() == Some(needle)
                    || item
                        .as_table()
                        .and_then(|t| t.get("path").or_else(|| t.get("name")))
                        .and_then(toml::Value::as_str)
                        == Some(needle)
            })
        });
        if !found_item {
            return (
                Verdict::Fail,
                format!("missing {needle}"),
                Some(format!("{file}: `{key}` does not contain `{needle}`")),
            );
        }
        return (Verdict::Pass, needle.to_owned(), None);
    }

    (Verdict::Pass, observed, None)
}

fn eval_json_key(
    cache: &mut RepoCache<'_>,
    file: &str,
    key: &str,
    equals: Option<&serde_json::Value>,
    in_values: &[serde_json::Value],
    exists: Option<bool>,
) -> (Verdict, String, Option<String>) {
    let text = match cache.read_text(file) {
        Ok(Some(text)) => text,
        Ok(None) => {
            if exists == Some(false) {
                return (Verdict::Pass, "absent".to_owned(), None);
            }
            return (
                Verdict::Fail,
                "missing file".to_owned(),
                Some(format!("{file} not found")),
            );
        }
        Err(err) => {
            return (
                Verdict::Fail,
                "read error".to_owned(),
                Some(err.to_string()),
            );
        }
    };
    let doc: serde_json::Value = match serde_json::from_str(text) {
        Ok(v) => v,
        Err(err) => {
            return (
                Verdict::Fail,
                "parse error".to_owned(),
                Some(format!("{file}: invalid JSON ({err})")),
            );
        }
    };

    let mut cur = Some(&doc);
    for seg in key.split('.') {
        cur = cur.and_then(|v| v.get(seg));
    }

    if let Some(want_exists) = exists {
        return match (want_exists, cur) {
            (true, Some(v)) => (Verdict::Pass, v.to_string(), None),
            (false, None) => (Verdict::Pass, "absent".to_owned(), None),
            (true, None) => (
                Verdict::Fail,
                "missing".to_owned(),
                Some(format!("{file}: missing `{key}`")),
            ),
            (false, Some(v)) => (
                Verdict::Fail,
                v.to_string(),
                Some(format!("{file}: `{key}` should be absent")),
            ),
        };
    }

    let Some(val) = cur else {
        return (
            Verdict::Fail,
            "missing".to_owned(),
            Some(format!("{file}: missing `{key}`")),
        );
    };
    let observed = val.to_string();
    if let Some(expected) = equals
        && val != expected
    {
        return (
            Verdict::Fail,
            observed,
            Some(format!("{file}: `{key}` expected {expected}")),
        );
    }
    if !in_values.is_empty() && !in_values.iter().any(|allowed| allowed == val) {
        return (
            Verdict::Fail,
            observed,
            Some(format!("{file}: `{key}` not in allowed set")),
        );
    }
    (Verdict::Pass, observed, None)
}

fn eval_cargo_lock(
    cache: &mut RepoCache<'_>,
    absent: &[String],
    present: &[String],
    package: Option<&str>,
    min_version: Option<&str>,
    max_duplicates: Option<usize>,
) -> (Verdict, String, Option<String>) {
    let lock = match cache.cargo_lock() {
        Ok(Some(lock)) => lock,
        Ok(None) => {
            return (
                Verdict::Fail,
                "no Cargo.lock".to_owned(),
                Some("Cargo.lock not found".to_owned()),
            );
        }
        Err(err) => return (Verdict::Fail, "read error".to_owned(), Some(err)),
    };

    let mut violations = Vec::new();
    for forbidden in absent {
        if let Some(versions) = lock.get(forbidden) {
            violations.push(format!("{forbidden} {}", versions.join("/")));
        }
    }
    if !violations.is_empty() {
        let joined = violations.join(", ");
        return (
            Verdict::Fail,
            joined.clone(),
            Some(format!("forbidden crate(s) in Cargo.lock: {joined}")),
        );
    }

    for req in present {
        if !lock.contains_key(req) {
            violations.push(req.clone());
        }
    }
    if !violations.is_empty() {
        let joined = violations.join(", ");
        return (
            Verdict::Fail,
            format!("missing {joined}"),
            Some(format!(
                "required crate(s) absent from Cargo.lock: {joined}"
            )),
        );
    }

    if let Some(pkg) = package {
        let Some(versions) = lock.get(pkg) else {
            return (
                Verdict::Fail,
                "absent".to_owned(),
                Some(format!("{pkg} not in Cargo.lock")),
            );
        };
        let observed = versions.join("/");
        if let Some(max_dup) = max_duplicates
            && versions.len() > max_dup
        {
            return (
                Verdict::Fail,
                observed.clone(),
                Some(format!(
                    "{pkg} appears {} times in Cargo.lock (max {max_dup}): {observed}",
                    versions.len()
                )),
            );
        }
        if let Some(min_str) = min_version {
            let Some(min_ver) = Version::parse(min_str) else {
                return (
                    Verdict::Fail,
                    observed,
                    Some(format!("invalid min_version `{min_str}`")),
                );
            };
            let below: Vec<&String> = versions
                .iter()
                .filter(|v| Version::parse(v).is_none_or(|parsed| parsed < min_ver))
                .collect();
            if !below.is_empty() {
                return (
                    Verdict::Fail,
                    observed.clone(),
                    Some(format!("{pkg} {observed} (must be >= {min_str})")),
                );
            }
        }
        return (Verdict::Pass, observed, None);
    }

    let summary = if !present.is_empty() {
        present
            .iter()
            .filter_map(|p| lock.get(p).map(|vs| format!("{p} {}", vs.join("/"))))
            .collect::<Vec<_>>()
            .join(", ")
    } else {
        "clean".to_owned()
    };
    (Verdict::Pass, summary, None)
}

fn eval_baseline_toml(
    spec: &Spec,
    cache: &mut RepoCache<'_>,
    file: &str,
    table_path: &str,
    baseline_name: Option<&str>,
    inline_required: &BTreeMap<String, toml::Value>,
) -> (Verdict, String, Option<String>) {
    let mut required = BTreeMap::new();
    if let Some(name) = baseline_name {
        let Some(base) = spec.baselines.get(name) else {
            return (
                Verdict::Fail,
                "bad spec".to_owned(),
                Some(format!("unknown baseline `{name}`")),
            );
        };
        required.extend(base.clone());
    }
    required.extend(inline_required.clone());

    let doc = match cache.read_toml(file) {
        Ok(Some(doc)) => doc,
        Ok(None) => {
            return (
                Verdict::Fail,
                "missing file".to_owned(),
                Some(format!("{file} not found")),
            );
        }
        Err(err) => return (Verdict::Fail, "parse error".to_owned(), Some(err)),
    };

    let Some(target) = lookup_toml(doc, table_path).and_then(toml::Value::as_table) else {
        return (
            Verdict::Fail,
            "missing table".to_owned(),
            Some(format!("{file}: missing table [{table_path}]")),
        );
    };

    let mut missing = Vec::new();
    let mut mismatched = Vec::new();
    for (k, expected) in &required {
        match target.get(k) {
            None => missing.push(k.as_str()),
            Some(actual) if !baseline_value_matches(actual, expected) => {
                mismatched.push(format!("{k}={}", format_toml_val(actual)));
            }
            Some(_) => {}
        }
    }

    if missing.is_empty() && mismatched.is_empty() {
        return (
            Verdict::Pass,
            format!("{}/{}", required.len(), required.len()),
            None,
        );
    }

    let mut notes = Vec::new();
    if !missing.is_empty() {
        notes.push(format!("missing: {}", missing.join(", ")));
    }
    if !mismatched.is_empty() {
        notes.push(format!("drifted: {}", mismatched.join(", ")));
    }
    let matched = required
        .len()
        .saturating_sub(missing.len() + mismatched.len());
    (
        Verdict::Fail,
        format!("{matched}/{}", required.len()),
        Some(format!("{file} [{table_path}]: {}", notes.join("; "))),
    )
}

/// Allows an array in `expected` to act as a set of accepted values (e.g.,
/// `["warn", "deny"]` accepts either `"warn"`, `"deny"`, or `{ level = "warn" }`).
fn baseline_value_matches(actual: &toml::Value, expected: &toml::Value) -> bool {
    if actual == expected {
        return true;
    }
    let actual_level = actual
        .as_table()
        .and_then(|t| t.get("level"))
        .unwrap_or(actual);
    if actual_level == expected {
        return true;
    }
    if let Some(allowed) = expected.as_array() {
        return allowed
            .iter()
            .any(|cand| cand == actual || cand == actual_level);
    }
    false
}

#[expect(
    clippy::too_many_arguments,
    reason = "internal helper unpacking struct variant fields directly"
)]
fn eval_file(
    cache: &mut RepoCache<'_>,
    path: &str,
    exists: Option<bool>,
    absent: Option<bool>,
    max_words: Option<usize>,
    max_lines: Option<usize>,
    contains: &[String],
    not_contains: &[String],
) -> (Verdict, String, Option<String>) {
    let text = match cache.read_text(path) {
        Ok(text) => text.map(str::to_owned),
        Err(err) => {
            return (
                Verdict::Fail,
                "read error".to_owned(),
                Some(err.to_string()),
            );
        }
    };

    if absent == Some(true) || exists == Some(false) {
        return match text {
            None => (Verdict::Pass, "absent".to_owned(), None),
            Some(_) => (
                Verdict::Fail,
                "present".to_owned(),
                Some(format!("{path} still exists")),
            ),
        };
    }

    let Some(content) = text else {
        if exists == Some(true)
            || absent == Some(false)
            || !contains.is_empty()
            || max_words.is_some()
            || max_lines.is_some()
        {
            return (
                Verdict::Fail,
                "missing".to_owned(),
                Some(format!("{path} not found")),
            );
        }
        return (Verdict::Pass, "absent".to_owned(), None);
    };

    if let Some(limit) = max_words {
        let words = content.split_whitespace().count();
        if words > limit {
            return (
                Verdict::Fail,
                format!("{words}w"),
                Some(format!("{path}: {words} words exceeds limit {limit}")),
            );
        }
        if contains.is_empty() && not_contains.is_empty() && max_lines.is_none() {
            return (Verdict::Pass, format!("{words}w"), None);
        }
    }

    if let Some(limit) = max_lines {
        let lines = content.lines().count();
        if lines > limit {
            return (
                Verdict::Fail,
                format!("{lines}L"),
                Some(format!("{path}: {lines} lines exceeds limit {limit}")),
            );
        }
        if contains.is_empty() && not_contains.is_empty() {
            return (Verdict::Pass, format!("{lines}L"), None);
        }
    }

    for needle in contains {
        if !content.contains(needle.as_str()) {
            return (
                Verdict::Fail,
                "missing text".to_owned(),
                Some(format!("{path}: missing `{needle}`")),
            );
        }
    }

    for forbidden in not_contains {
        if content.contains(forbidden.as_str()) {
            return (
                Verdict::Fail,
                format!("has `{forbidden}`"),
                Some(format!("{path}: contains forbidden `{forbidden}`")),
            );
        }
    }

    (Verdict::Pass, "ok".to_owned(), None)
}

fn eval_glob_count(
    cache: &mut RepoCache<'_>,
    pattern: &str,
    max: usize,
) -> (Verdict, String, Option<String>) {
    let files = match cache.all_files() {
        Ok(files) => files,
        Err(err) => {
            return (
                Verdict::Fail,
                "walk error".to_owned(),
                Some(err.to_string()),
            );
        }
    };
    let count = files.iter().filter(|f| glob_match(pattern, f)).count();
    let observed = count.to_string();
    if count > max {
        (
            Verdict::Fail,
            observed,
            Some(format!("{count} file(s) match `{pattern}` (max {max})")),
        )
    } else {
        (Verdict::Pass, observed, None)
    }
}

fn eval_cmd(
    cache: &RepoCache<'_>,
    program: &str,
    args: &[String],
) -> (Verdict, String, Option<String>) {
    let Some(root) = cache.source.fs_root() else {
        return (
            Verdict::NotApplicable,
            "git-ref".to_owned(),
            Some("cmd checks require a working-tree repo".to_owned()),
        );
    };
    match Command::new(program).args(args).current_dir(root).output() {
        Ok(out) if out.status.success() => (Verdict::Pass, "exit 0".to_owned(), None),
        Ok(out) => {
            let code = out.status.code().unwrap_or(-1);
            let msg = String::from_utf8_lossy(&out.stderr);
            let detail = if msg.trim().is_empty() {
                format!("{program} exited with {code}")
            } else {
                format!("{program} exited with {code}: {}", msg.trim())
            };
            (Verdict::Fail, format!("exit {code}"), Some(detail))
        }
        Err(err) => (
            Verdict::Fail,
            "exec error".to_owned(),
            Some(format!("failed to run {program}: {err}")),
        ),
    }
}

fn lookup_toml<'a>(doc: &'a toml::Value, dotted: &str) -> Option<&'a toml::Value> {
    let mut cur = doc;
    for seg in dotted.split('.') {
        cur = cur.get(seg)?;
    }
    Some(cur)
}

fn format_toml_val(val: &toml::Value) -> String {
    match val {
        toml::Value::String(s) => s.clone(),
        toml::Value::Integer(n) => n.to_string(),
        toml::Value::Float(f) => f.to_string(),
        toml::Value::Boolean(b) => b.to_string(),
        toml::Value::Datetime(d) => d.to_string(),
        toml::Value::Array(arr) => format!("[{} items]", arr.len()),
        toml::Value::Table(t) => format!("{{{}}}", t.len()),
    }
}

/// Fast line-oriented parser for Cargo.lock `[[package]]` entries.
fn parse_cargo_lock(text: &str) -> BTreeMap<String, Vec<String>> {
    let mut packages: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut cur_name: Option<String> = None;
    let mut cur_version: Option<String> = None;

    let flush = |name: &mut Option<String>,
                 version: &mut Option<String>,
                 map: &mut BTreeMap<String, Vec<String>>| {
        if let (Some(n), Some(v)) = (name.take(), version.take()) {
            let entry = map.entry(n).or_default();
            if !entry.contains(&v) {
                entry.push(v);
            }
        }
    };

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed == "[[package]]" {
            flush(&mut cur_name, &mut cur_version, &mut packages);
        } else if let Some(rest) = trimmed.strip_prefix("name = \"")
            && let Some(val) = rest.strip_suffix('"')
        {
            cur_name = Some(val.to_owned());
        } else if let Some(rest) = trimmed.strip_prefix("version = \"")
            && let Some(val) = rest.strip_suffix('"')
        {
            cur_version = Some(val.to_owned());
        }
    }
    flush(&mut cur_name, &mut cur_version, &mut packages);
    packages
}

/// Simple glob matching supporting `*` (within segment) and `**` (any segments).
pub(crate) fn glob_match(pattern: &str, path: &str) -> bool {
    let pat_segs: Vec<&str> = pattern.split('/').collect();
    let path_segs: Vec<&str> = path.split('/').collect();
    match_segments(&pat_segs, &path_segs)
}

fn match_segments(pat: &[&str], path: &[&str]) -> bool {
    match (pat.first(), path.first()) {
        (None, None) => true,
        (Some(&"**"), _) => {
            match_segments(&pat[1..], path) || (!path.is_empty() && match_segments(pat, &path[1..]))
        }
        (Some(p), Some(s)) => wildcard_match(p, s) && match_segments(&pat[1..], &path[1..]),
        _ => false,
    }
}

fn wildcard_match(pat: &str, text: &str) -> bool {
    let p: Vec<char> = pat.chars().collect();
    let t: Vec<char> = text.chars().collect();
    let (mut pi, mut ti) = (0usize, 0usize);
    let (mut star_p, mut star_t) = (None, 0usize);
    while ti < t.len() {
        if pi < p.len() && p[pi] == t[ti] {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == '*' {
            star_p = Some(pi);
            pi += 1;
            star_t = ti;
        } else if let Some(sp) = star_p {
            pi = sp + 1;
            star_t += 1;
            ti = star_t;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == '*' {
        pi += 1;
    }
    pi == p.len()
}
