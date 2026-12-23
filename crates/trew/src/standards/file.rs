//! The serde types of standards.toml, and the parse that names the line of
//! the first thing it refuses. The types also describe the file's JSON
//! Schema, `schemas/trew-standards-v3.schema.json`.

use std::path::Path;

use schemars::JsonSchema;
use serde::Deserialize;
use toml::Spanned;

use super::{STANDARDS_SCHEMA, STANDARDS_SCHEMA_V1, STANDARDS_SCHEMA_V2, StandardsError};

/// standards.toml (`trew/standards/v3`): the standards one repository
/// declares. trew lints it and runs nothing it names. trew also reads
/// `trew/standards/v2`, which has no `[[job]]`, and `trew/standards/v1`,
/// which also has no `[[opt_out]]` and no `[[not_applicable]]`.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "trew/standards/v3")]
pub(crate) struct File {
    /// `trew/standards/v3`; `trew/standards/v2` for a file without
    /// `[[job]]`; or `trew/standards/v1` for a file that also has no
    /// `[[opt_out]]` and no `[[not_applicable]]`.
    #[schemars(
        with = "String",
        extend("enum" = ["trew/standards/v1", "trew/standards/v2", "trew/standards/v3"])
    )]
    pub(super) schema: Spanned<String>,
    /// The repository's name on the compliance page, an owner and a name
    /// in lowercase, such as `acme/widgets`.
    #[schemars(with = "String")]
    pub(super) repository: Spanned<String>,
    /// The standards set the compliance page compares against, such as
    /// `acme/standards`. The report writes it as `board.rules_from`.
    #[schemars(with = "String")]
    pub(super) set: Spanned<String>,
    /// Where the repository keeps its plans, ADRs and docs.
    #[serde(default)]
    #[schemars(with = "Option<LayoutEntry>")]
    pub(super) layout: Option<Spanned<LayoutEntry>>,
    /// Each adopted file, whose rules join the repository's.
    #[serde(default)]
    #[schemars(with = "Vec<Adopt>")]
    pub(super) adopt: Vec<Spanned<Adopt>>,
    /// Each rule the repository writes itself, in the group `local`.
    #[serde(default)]
    #[schemars(with = "Vec<RuleEntry>")]
    pub(super) rule: Vec<Spanned<RuleEntry>>,
    /// Each review of a declared rule.
    #[serde(default)]
    #[schemars(with = "Vec<ReviewEntry>")]
    pub(super) review: Vec<Spanned<ReviewEntry>>,
    /// Each group whose rules a results file supplies with their own text.
    #[serde(default)]
    #[schemars(with = "Vec<GroupEntry>")]
    pub(super) group: Vec<Spanned<GroupEntry>>,
    /// Each suite, whose cases a results file judges.
    #[serde(default)]
    #[schemars(with = "Vec<SuiteEntry>")]
    pub(super) suite: Vec<Spanned<SuiteEntry>>,
    /// Each rule of an adopted profile that the repository decided not to
    /// meet, with why. The report gives it the result `opted_out`.
    #[serde(default)]
    #[schemars(with = "Vec<DeclarationEntry>")]
    pub(super) opt_out: Vec<Spanned<DeclarationEntry>>,
    /// Each rule of an adopted profile that does not apply to the
    /// repository, where trew cannot tell by itself, with why. The report
    /// gives it the result `not_applicable`.
    #[serde(default)]
    #[schemars(with = "Vec<DeclarationEntry>")]
    pub(super) not_applicable: Vec<Spanned<DeclarationEntry>>,
    /// Each CI job whose result judges rules and suite cases, which
    /// `trew results from-jobs` turns into a results file.
    #[serde(default)]
    #[schemars(with = "Vec<JobEntry>")]
    pub(super) job: Vec<Spanned<JobEntry>>,
}

/// One `[[job]]` entry: a CI job and what its result judges.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct JobEntry {
    /// The job's id in its workflow, which is its key in GitHub's
    /// `needs`, such as `lane`: a letter or `_`, then letters, digits,
    /// `-` or `_`. Two entries cannot share it.
    #[schemars(regex(pattern = r"^[A-Za-z_][A-Za-z0-9_-]*$"))]
    pub(super) name: String,
    /// The full name of each rule and suite case the job's result judges,
    /// such as `local/lane`, `acme-standards/BASE-5` or `gates/lane`. Each
    /// is a declared rule that trew report does not judge itself, or a case
    /// of a `[[suite]]`. A rule that two entries list passes only when
    /// both jobs pass. An empty list suits a job that the workflow needs
    /// but whose result judges nothing.
    #[schemars(extend("uniqueItems" = true))]
    pub(super) judges: Vec<String>,
}

/// One `[[opt_out]]` or `[[not_applicable]]` entry.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct DeclarationEntry {
    /// The full name of a rule of a profile that an adopted map adopts,
    /// such as `acme-standards/BASE-50`. A rule a map binds cannot also be
    /// declared, and a rule is declared once.
    pub(super) rule: String,
    /// Why, from 1 to 1,000 characters. The compliance page shows it.
    #[schemars(length(min = 1, max = 1000))]
    pub(super) reason: String,
    /// A decision or an issue that records it, as an https address.
    #[serde(default)]
    #[schemars(regex(pattern = r"^https://\S+$"))]
    pub(super) link: Option<String>,
}

/// The `[layout]` table: where plans, ADRs and docs live, and the size at
/// which a file becomes a folder with an `index.md`.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct LayoutEntry {
    /// The folder of plans, from the repository's root, such as
    /// `docs/plans`.
    #[serde(default)]
    pub(super) plans: Option<String>,
    /// The folder of architecture decision records, such as `docs/adr`.
    #[serde(default)]
    pub(super) adrs: Option<String>,
    /// The folder of docs, such as `docs`.
    #[serde(default)]
    pub(super) docs: Option<String>,
    /// The words a Markdown file in these folders holds before it becomes
    /// a folder of the same name with an `index.md`. `trew validate` warns
    /// past 80% of it and never fails on size.
    #[serde(default)]
    #[schemars(range(min = 1))]
    pub(super) max_words: Option<u32>,
}

/// One `[[adopt]]` entry.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct Adopt {
    /// The adopted file, from the repository's root, such as
    /// `acme-standards.toml`. It must stay inside the repository.
    pub(super) file: String,
    /// The index of the file's standard, from the repository's root, such
    /// as `standards/acme-standards.toml`: each rule id with its concern
    /// group, each group's title, each version pin and each word limit, as
    /// `scripts/write-index` writes it. It must stay inside the
    /// repository. A map without one is read under its standard only, with
    /// no concern group, no pin and no limit, and trew warns.
    #[serde(default)]
    pub(super) index: Option<String>,
}

/// One `[[rule]]` entry.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct RuleEntry {
    /// The rule's id: a letter or digit, then letters, digits, `.`, `_` or
    /// `-`. Its full name is `local/<id>`.
    #[schemars(with = "String")]
    pub(super) id: Spanned<String>,
    /// What the rule requires.
    pub(super) text: String,
    /// How the rule is checked, as text. trew never runs it.
    pub(super) check: String,
    /// The most days a review stays in date, from 1 to 3650, 90 unless
    /// set.
    #[serde(default)]
    #[schemars(range(min = 1, max = 3650))]
    pub(super) max_age_days: Option<u32>,
    /// The newest review of the rule.
    #[serde(default)]
    #[schemars(with = "Option<ReviewedEntry>")]
    pub(super) reviewed: Option<Spanned<ReviewedEntry>>,
}

/// A rule's `reviewed = { by, on }`.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ReviewedEntry {
    /// Who reviewed the rule.
    pub(super) by: String,
    /// The day of the review, a TOML local date such as `2026-11-30`.
    #[schemars(with = "String", extend("format" = "date"))]
    pub(super) on: toml::value::Datetime,
}

/// One `[[review]]` entry.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct ReviewEntry {
    /// The full name of a declared rule, such as `acme-standards/BASE-50`
    /// or `local/readme`.
    pub(super) rule: String,
    /// Who reviewed the rule.
    pub(super) by: String,
    /// The day of the review, a TOML local date such as `2026-11-30`.
    #[schemars(with = "String", extend("format" = "date"))]
    pub(super) on: toml::value::Datetime,
    /// The most days the review stays in date, from 1 to 3650, which
    /// replaces the rule's own when this is its newest review.
    #[serde(default)]
    #[schemars(range(min = 1, max = 3650))]
    pub(super) max_age_days: Option<u32>,
}

/// One `[[group]]` entry.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct GroupEntry {
    /// The group's name, which each of its rules' names starts with, such
    /// as `scan` for `scan/secrets`. It cannot be `local`, `groups` or the
    /// group of an adopted file.
    #[schemars(with = "String")]
    pub(super) name: Spanned<String>,
    /// The group's title on the compliance page, its name unless set. A
    /// group named with a concern group that an adopted standard's index
    /// titles, such as `language-version`, takes the index's title, and
    /// trew warns when this differs.
    #[serde(default)]
    pub(super) title: Option<String>,
    /// Each version pin of a rule of the group, which `trew report`
    /// judges, such as the rule `rust-version` of `language-version`. A
    /// pin's file is relative to the repository's root. A rule with
    /// several pins passes only when all of them hold.
    #[serde(default)]
    pub(super) pin: Vec<crate::pin::PinEntry>,
    /// Each word limit of a rule of the group, which `trew report` judges,
    /// such as the rule `runbook-words` of `size`. It covers the files of
    /// its name in every folder of the repository.
    #[serde(default)]
    pub(super) limit: Vec<crate::limit::LimitEntry>,
}

/// One `[[suite]]` entry: cases that a results file judges, such as the
/// jobs of a workflow, which the report shows as one result.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct SuiteEntry {
    /// The suite's name, which each of its cases' names starts with, such
    /// as `gates` for `gates/lane`: a letter or digit, then letters,
    /// digits, `.`, `_` or `-`. It cannot be `local`, `groups`, or the name
    /// of another suite, a group or an adopted standard.
    pub(super) name: String,
    /// The groups that count the suite, such as `testing`: each is a
    /// concern group that an adopted standard's index titles, or a
    /// `[[group]]`.
    #[schemars(length(min = 1))]
    pub(super) groups: Vec<String>,
    /// The id of each case, such as `lane`, a word like the name. The suite
    /// passes only when a results file passes every case.
    #[schemars(length(min = 1), extend("uniqueItems" = true))]
    pub(super) cases: Vec<String>,
}

/// Parses `text`, the standards.toml at `name`.
pub(super) fn parse(text: &str, name: &Path) -> Result<File, StandardsError> {
    let file: File = toml::from_str(text).map_err(|error| {
        let line = error.span().map(|span| line_of(text, span.start));
        StandardsError::new("invalid", name, line, error.message().to_owned())
    })?;
    let schema = file.schema.get_ref();
    if ![STANDARDS_SCHEMA, STANDARDS_SCHEMA_V2, STANDARDS_SCHEMA_V1].contains(&schema.as_str()) {
        return Err(StandardsError::new(
            "invalid",
            name,
            Some(line_of(text, file.schema.span().start)),
            format!(
                "`schema` is {schema:?}, and trew reads {STANDARDS_SCHEMA}, {STANDARDS_SCHEMA_V2} and {STANDARDS_SCHEMA_V1}"
            ),
        ));
    }
    if schema != STANDARDS_SCHEMA
        && let Some(entry) = file.job.first()
    {
        return Err(StandardsError::new(
            "invalid",
            name,
            Some(line_of(text, entry.span().start)),
            format!("`[[job]]` needs `schema = \"{STANDARDS_SCHEMA}\"`; {schema} has no job"),
        ));
    }
    if schema == STANDARDS_SCHEMA_V1
        && let Some((table, entry)) = file
            .opt_out
            .first()
            .map(|entry| ("opt_out", entry))
            .or_else(|| {
                file.not_applicable
                    .first()
                    .map(|entry| ("not_applicable", entry))
            })
    {
        return Err(StandardsError::new(
            "invalid",
            name,
            Some(line_of(text, entry.span().start)),
            format!(
                "`[[{table}]]` needs `schema = \"{STANDARDS_SCHEMA_V2}\"` or `\"{STANDARDS_SCHEMA}\"`; {STANDARDS_SCHEMA_V1} has no {table}"
            ),
        ));
    }
    for (key, value) in [("repository", &file.repository), ("set", &file.set)] {
        if !is_identity(value.get_ref()) {
            return Err(StandardsError::new(
                "invalid",
                name,
                Some(line_of(text, value.span().start)),
                format!(
                    "`{key}` is {:?}, and it must be an owner and a name in lowercase, such as acme/widgets",
                    value.get_ref()
                ),
            ));
        }
    }
    Ok(file)
}

/// Returns the line, from 1, of the byte at `offset` in `text`.
pub(super) fn line_of(text: &str, offset: usize) -> usize {
    text.get(..offset)
        .unwrap_or(text)
        .bytes()
        .filter(|byte| *byte == b'\n')
        .count()
        + 1
}

/// Returns the date of `datetime`, a TOML local date such as `2026-11-30`.
pub(super) fn date_of(datetime: &toml::value::Datetime) -> Option<jiff::civil::Date> {
    let date = datetime.date?;
    if datetime.time.is_some() || datetime.offset.is_some() {
        return None;
    }
    jiff::civil::Date::new(
        i16::try_from(date.year).ok()?,
        i8::try_from(date.month).ok()?,
        i8::try_from(date.day).ok()?,
    )
    .ok()
}

/// Returns true when `text` is an owner and a name in lowercase, such as
/// `acme/widgets`, the form the compliance page reads.
fn is_identity(text: &str) -> bool {
    let Some((owner, name)) = text.split_once('/') else {
        return false;
    };
    !owner.is_empty()
        && !name.is_empty()
        && owner
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        && name.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || b"._-".contains(&byte)
        })
}
