//! The handlers of `trew validate`, `trew list` and `trew report`, and the
//! documents they print.

use std::fmt;

use crumbkit::{Document, Listing, Prose};
use jiff::tz::TimeZone;
use schemars::JsonSchema;
use serde::Serialize;
use trew::__private::escaped;
use trew::{About, RESULTS_WARN_BYTES, SourceRun, Standards, StandardsWarning};

use super::{CliError, Environment, ListArgs, ReportArgs};
use crate::rows::{ReportRow, State, rows};

/// The document that `trew validate` prints.
pub(super) const TREW_VALIDATE: Document<Prose<Validated>> = Document::new(
    "trew",
    "validate",
    1,
    "How many rules and groups standards.toml declares, each layout file past 80% of max_words, and each group warning.",
);

/// The document that `trew list` prints.
pub(super) const TREW_LIST: Document<Listing<RuleLine>> = Document::new(
    "trew",
    "list",
    1,
    "One row per declared rule with how it is checked, and one per group whose rules a results file supplies.",
);

/// The document that `trew report` prints.
pub(super) const TREW_REPORT: Document<Listing<ReportRow>> = Document::new(
    "trew",
    "report",
    2,
    "One row per rule with what the results files and reviews say, failing rows first.",
);

/// One rule, or one group of supplied rules, as `trew list` prints it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema, crumbkit::Row)]
#[non_exhaustive]
pub struct RuleLine {
    /// The rule's full name, such as `local/readme`, or `<group>/*` for
    /// the rules a results file supplies.
    #[row(column, uncut)]
    pub rule: String,
    /// How the rule is checked, as standards.toml says.
    #[row(column)]
    pub check: String,
    /// What the rule requires.
    #[row(long)]
    pub text: String,
}

/// A layout file past 80% of `max_words`, as `trew validate` prints it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[non_exhaustive]
pub struct SizeLine {
    /// The file, from the repository's root.
    pub file: String,
    /// The words it holds.
    pub words: usize,
    /// The layout's `max_words`.
    pub max_words: u32,
}

/// A warning about a group, as `trew validate` prints it: an adopted map
/// that names no index, an adopted rule missing from its standard's index,
/// a concern group that two indexes, or an index and a `[[group]]`, title
/// differently, or indexes written from different commits of the standards
/// set.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[non_exhaustive]
pub struct GroupWarning {
    /// Why: `trew::standards::index_absent`, `trew::standards::index_v2`,
    /// `trew::standards::not_indexed`, `trew::standards::group_title` or
    /// `trew::standards::mixed_commits`.
    pub code: String,
    /// The file, from the repository's root.
    pub file: String,
    /// The line, from 1.
    pub line: Option<usize>,
    /// What trew did and what to do next.
    pub message: String,
}

impl From<&StandardsWarning> for GroupWarning {
    fn from(warning: &StandardsWarning) -> Self {
        Self {
            code: warning.code.as_str().to_owned(),
            file: warning.file.display().to_string(),
            line: warning.line,
            message: warning.message.clone(),
        }
    }
}

/// What `trew validate` read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[non_exhaustive]
pub struct Validated {
    /// How many rules standards.toml and its adopted files declare.
    pub rules: usize,
    /// How many reviews the rules hold.
    pub reviewed: usize,
    /// The groups, in order.
    pub groups: Vec<String>,
    /// The layout folders, in order.
    pub layout: Vec<String>,
    /// Each layout file past 80% of `max_words`. Size never fails a run.
    pub warnings: Vec<SizeLine>,
    /// Each warning about a group. None fails a run.
    pub group_warnings: Vec<GroupWarning>,
}

/// Prints the counts, the layout folders and each warning. A path shows its
/// control and invisible characters escaped, and the JSON document holds it
/// as it is.
impl fmt::Display for Validated {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "standards.toml declares {} rules, {} of them reviewed, in the groups {}.",
            self.rules,
            self.reviewed,
            self.groups.join(", ")
        )?;
        if !self.layout.is_empty() {
            let folders: Vec<_> = self.layout.iter().map(|folder| escaped(folder)).collect();
            write!(f, "\nThe layout folders exist: {}.", folders.join(", "))?;
        }
        for warning in &self.warnings {
            let state = if warning.words > usize::try_from(warning.max_words).unwrap_or(usize::MAX)
            {
                "over"
            } else {
                "past 80% of"
            };
            write!(
                f,
                "\nwarning: {} holds {} words, {state} max_words {}; make it a folder of the same name with an index.md.",
                escaped(&warning.file),
                warning.words,
                warning.max_words
            )?;
        }
        for warning in &self.group_warnings {
            let (file, message) = (escaped(&warning.file), escaped(&warning.message));
            match warning.line {
                Some(line) => write!(f, "\nwarning: {file}:{line}: {message}.")?,
                None => write!(f, "\nwarning: {file}: {message}.")?,
            }
        }
        Ok(())
    }
}

/// Reads standards.toml in the run's directory.
fn standards(environment: &Environment) -> Result<Standards, CliError> {
    trew::read(&environment.dir).map_err(CliError::reading(&environment.dir))
}

/// Runs `trew validate`.
pub(super) fn validate(environment: &Environment) -> Result<Prose<Validated>, CliError> {
    let standards = standards(environment)?;
    let (layout, warnings) = match &standards.layout {
        Some(layout) => {
            let warnings =
                trew::size_warnings(&environment.dir, layout).map_err(CliError::Standards)?;
            (
                layout
                    .folders()
                    .iter()
                    .map(|folder| folder.display().to_string())
                    .collect(),
                warnings
                    .into_iter()
                    .map(|warning| SizeLine {
                        file: warning.file.display().to_string(),
                        words: warning.words,
                        max_words: warning.max_words,
                    })
                    .collect(),
            )
        }
        None => (Vec::new(), Vec::new()),
    };
    Ok(Prose::new(Validated {
        rules: standards.rules.len(),
        reviewed: standards
            .rules
            .iter()
            .filter(|rule| !rule.reviews.is_empty())
            .count(),
        groups: standards
            .groups
            .iter()
            .map(|group| group.name.clone())
            .collect(),
        layout,
        warnings,
        group_warnings: standards.warnings.iter().map(GroupWarning::from).collect(),
    }))
}

/// Runs `trew list`. The `json` document holds each text as it is, and the
/// text output shows its control and invisible characters escaped.
pub(super) fn list(
    args: &ListArgs,
    environment: &Environment,
    json: bool,
) -> Result<Listing<RuleLine>, CliError> {
    let standards = standards(environment)?;
    let mut lines: Vec<RuleLine> = standards
        .rules
        .iter()
        .map(|rule| RuleLine {
            rule: rule.name(),
            check: rule.check.clone(),
            text: rule.text.clone(),
        })
        .collect();
    lines.extend(
        standards
            .groups
            .iter()
            .filter(|group| group.supplied)
            .map(|group| RuleLine {
                rule: format!("{}/*", group.name),
                check: "supplied by a results file".to_owned(),
                text: format!("The rules a results file supplies for {}.", group.title),
            }),
    );
    if !json {
        for line in &mut lines {
            line.check = escaped(&line.check).into_owned();
            line.text = escaped(&line.text).into_owned();
        }
    }
    Ok(args.page.first_of(lines).described("rules"))
}

/// Runs `trew report`. The notes, which only the text output prints, show
/// each path with its control and invisible characters escaped, and so do
/// the rows unless the output is `json`.
pub(super) fn report(
    args: &ReportArgs,
    environment: &Environment,
    json: bool,
) -> Result<Listing<ReportRow>, CliError> {
    let standards = standards(environment)?;
    let mut supplied = trew::read_results(&environment.dir, &args.results, &standards)
        .map_err(CliError::Results)?;
    supplied
        .found
        .extend(trew::judge_pins(&environment.dir, &standards));
    supplied
        .found
        .extend(trew::judge_limits(&environment.dir, &standards));
    supplied
        .found
        .extend(trew::judge_dependabot(&environment.dir, &standards));
    supplied
        .found
        .extend(trew::judge_secrets(&environment.dir, &standards));
    let today = environment.now.to_zoned_datetime(TimeZone::UTC).date();
    let judged = trew::judge(&standards, &supplied, today);
    let mut notes: Vec<String> = supplied
        .large
        .iter()
        .map(|large| {
            format!(
                "warning: {} holds {} bytes, past the {RESULTS_WARN_BYTES} at which trew warns; write one results file per group.",
                escaped(&large.file.display().to_string()),
                large.bytes
            )
        })
        .collect();
    notes.extend(
        standards
            .warnings
            .iter()
            .map(|warning| format!("warning: {}.", escaped(&warning.to_string()))),
    );
    if let Some(out) = &args.out {
        let mut about = About::new(
            standards.repository.clone(),
            standards.set.clone(),
            environment.now,
            concat!("trew ", env!("CARGO_PKG_VERSION")),
        )
        .read_git(&environment.dir);
        about.source_run = SourceRun::from_values(
            environment.var("GITHUB_REPOSITORY"),
            environment.var("GITHUB_RUN_ID"),
            environment.var("GITHUB_RUN_NUMBER"),
            environment.var("GITHUB_SHA"),
        );
        let suites = trew::judge_suites(&standards, &supplied);
        let bytes = trew::trew_compliance_report_v1(&about, &standards, &judged, &suites);
        trew::write_report(&environment.dir.join(out), &bytes).map_err(|error| CliError::Out {
            path: out.clone(),
            error,
        })?;
        notes.push(format!(
            "Wrote trew/compliance-report/v1 to {}.",
            escaped(&out.display().to_string())
        ));
    }
    let rows = rows(&judged, today, args.gate, json);
    if let Some(note) = states_note(&rows, args.gate) {
        notes.push(note);
    }
    if rows.iter().any(|row| row.state == State::NotReported) {
        notes.push(NOT_REPORTED_HINT.to_owned());
    }
    let listing = Listing::from_all(rows, None).described("rules");
    Ok(if notes.is_empty() {
        listing
    } else {
        listing.note(notes.join(" "))
    })
}

/// What the note says once when some rule is `not_reported`, in place of
/// lines under each such row.
const NOT_REPORTED_HINT: &str = "Bind each not_reported rule in its adoption map, or name it in [[opt_out]] or [[not_applicable]] in standards.toml with a reason.";

/// Returns the note that counts the rows that are not current by their
/// state, such as `1 rule is failing and 2 are stale.`, or `None` when every
/// row is current. Unless the run is `gated`, it also says that the exit code
/// does not follow them.
fn states_note(rows: &[ReportRow], gated: bool) -> Option<String> {
    let counts: Vec<(usize, &str)> = [
        (State::Failing, "failing"),
        (State::NotReadable, "not_readable"),
        (State::Stale, "stale"),
        (State::NotReported, "not_reported"),
    ]
    .into_iter()
    .map(|(state, word)| (rows.iter().filter(|row| row.state == state).count(), word))
    .filter(|(count, _)| *count > 0)
    .collect();
    let mut parts = Vec::new();
    for (index, (count, word)) in counts.iter().enumerate() {
        let verb = match (index, count) {
            (0, 1) => "rule is",
            (0, _) => "rules are",
            (_, 1) => "is",
            _ => "are",
        };
        parts.push(format!("{count} {verb} {word}"));
    }
    let list = match parts.split_last() {
        None => return None,
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
    };
    Some(if gated {
        format!("{list}.")
    } else {
        format!(
            "{list}. trew report exits with 0 whatever state the rules are in; pass --gate to exit with 1 when a rule is failing or not_readable."
        )
    })
}
