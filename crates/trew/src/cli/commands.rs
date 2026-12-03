//! The handlers of `trew check`, `trew list` and `trew validate`, and the
//! documents they print.

use std::fmt;

use crumbkit::{Document, Listing, Prose};
use jiff::tz::TimeZone;
use schemars::JsonSchema;
use serde::Serialize;

use super::{CheckArgs, CliError, Environment, ListArgs};
use crate::{About, CheckRow, Declarations, Registry, Report, RunOptions, SourceRun};

/// The document that `trew check` prints.
pub(super) const TREW_CHECK: Document<Listing<CheckRow>> = Document::new(
    "trew",
    "check",
    1,
    "One row per rule with what its checks found, failing rows first, and one row per import that supplied no rules.",
);

/// The document that `trew list` prints.
pub(super) const TREW_LIST: Document<Listing<RuleLine>> = Document::new(
    "trew",
    "list",
    1,
    "One row per rule and import with what its checks run.",
);

/// The document that `trew validate` prints.
pub(super) const TREW_VALIDATE: Document<Prose<Validated>> = Document::new(
    "trew",
    "validate",
    1,
    "How many rules, groups and imports standards.toml declares.",
);

/// One rule, or one import, as `trew list` prints it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema, crumbkit::Row)]
#[non_exhaustive]
pub struct RuleLine {
    /// The rule's full name, such as `local/readme`, or `<name>/*` for an
    /// import's rules.
    #[row(column, uncut)]
    pub rule: String,
    /// What the rule's checks run, or the import's kind.
    #[row(column)]
    pub check: String,
    /// What the rule requires.
    #[row(long)]
    pub text: String,
}

/// What `trew validate` read.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema)]
#[non_exhaustive]
pub struct Validated {
    /// How many rules standards.toml and its adopted files declare.
    pub rules: usize,
    /// How many imports it declares.
    pub imports: usize,
    /// The groups, in order.
    pub groups: Vec<String>,
}

impl fmt::Display for Validated {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "standards.toml declares {} rules and {} imports in the groups {}.",
            self.rules,
            self.imports,
            self.groups.join(", ")
        )
    }
}

/// Reads the declarations, refusing a registry that holds a duplicate.
fn declarations(registry: &Registry, environment: &Environment) -> Result<Declarations, CliError> {
    if let Some(duplicate) = registry.duplicates().first() {
        return Err(CliError::Duplicate(duplicate.clone()));
    }
    crate::read(&environment.dir, registry).map_err(CliError::Standards)
}

/// Runs `trew check`.
pub(super) fn check(
    registry: &Registry,
    args: &CheckArgs,
    environment: &Environment,
) -> Result<Listing<CheckRow>, CliError> {
    let declarations = declarations(registry, environment)?;
    if let Some(name) = &args.rule {
        let declared = declarations.rules.iter().any(|rule| rule.name() == *name)
            || declarations
                .imports
                .iter()
                .any(|import| name.starts_with(&format!("{}/", import.name)));
        if !declared {
            return Err(CliError::UnknownRule(name.clone()));
        }
    }
    let writer = registry
        .find_writer(&args.format)
        .ok_or_else(|| CliError::UnknownFormat {
            name: args.format.clone(),
            known: registry
                .writer_names()
                .into_iter()
                .map(str::to_owned)
                .collect(),
        })?;
    let today = environment.now.to_zoned_datetime(TimeZone::UTC).date();
    let mut options = RunOptions::new(&environment.dir, today);
    options.only = args.rule.as_deref();
    let results = crate::run(&declarations, registry, &options);
    let rows = crate::rows(&results, today);
    let mut listing = Listing::from_all(rows, None).described("rules");
    if let Some(out) = &args.out {
        let mut about = About::new(
            declarations.repository.clone(),
            declarations.set.clone(),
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
        let bytes = writer
            .write(&Report::new(&about, &results))
            .map_err(CliError::Writer)?;
        let path = environment.dir.join(out);
        crate::write_report(&path, &bytes).map_err(|error| CliError::Out {
            path: out.clone(),
            error,
        })?;
        listing = listing.note(format!("Wrote {} to {}.", args.format, out.display()));
    }
    Ok(listing)
}

/// Runs `trew list`.
pub(super) fn list(
    registry: &Registry,
    args: &ListArgs,
    environment: &Environment,
) -> Result<Listing<RuleLine>, CliError> {
    let declarations = declarations(registry, environment)?;
    let mut lines: Vec<RuleLine> = declarations
        .rules
        .iter()
        .map(|rule| RuleLine {
            rule: rule.name(),
            check: rule
                .checks
                .iter()
                .filter_map(|check| {
                    registry
                        .find_check(&check.kind)
                        .map(|kind| kind.describe(check))
                })
                .collect::<Vec<_>>()
                .join("; "),
            text: rule.text.clone(),
        })
        .collect();
    lines.extend(declarations.imports.iter().map(|import| RuleLine {
        rule: format!("{}/*", import.name),
        check: format!("import of kind {}", import.kind),
        text: format!("The rules that the import {} supplies.", import.name),
    }));
    Ok(args.page.first_of(lines).described("rules"))
}

/// Runs `trew validate`.
pub(super) fn validate(
    registry: &Registry,
    environment: &Environment,
) -> Result<Prose<Validated>, CliError> {
    let declarations = declarations(registry, environment)?;
    Ok(Prose::new(Validated {
        rules: declarations.rules.len(),
        imports: declarations.imports.len(),
        groups: declarations
            .groups
            .iter()
            .map(|group| group.name.clone())
            .collect(),
    }))
}
